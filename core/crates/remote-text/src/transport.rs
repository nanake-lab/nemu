use crate::{
    Attempt, Profile,
    observe::{Observer, Shared},
    receipt::Progress,
};
use core_types::generated::RemoteAttemptStatus::{
    REMOTE_ATTEMPT_CANCELLED as CANCELLED, REMOTE_ATTEMPT_COMPLETED as COMPLETED,
    REMOTE_ATTEMPT_CONTENT_REFUSED as REFUSED, REMOTE_ATTEMPT_NOT_SENT as NOT_SENT,
    REMOTE_ATTEMPT_SERVICE_FAULT as FAULT, REMOTE_ATTEMPT_TRUNCATED as TRUNCATED,
};
use serde::Deserialize;
use serde_json::{Value, value::RawValue};
use std::{
    env,
    io::Read,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    time::Duration,
};
use ureq::{Agent, config::AutoHeaderValue, unversioned::resolver::DefaultResolver};

/// One-way signal. Create a fresh handle for each independently cancellable attempt.
#[derive(Clone, Default)]
pub struct Cancellation(Arc<AtomicBool>);
impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release)
    }
    fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub fn send(profile: &Profile, body: Arc<[u8]>, cancel: &Cancellation) -> Attempt {
    let bound = profile.input_bound(&body);
    let mut result = dispatch(profile, body, cancel);
    crate::meter::check(&mut result, bound);
    result.end_ns = crate::receipt::now();
    tracing::info!(status=?result.status,reason=result.reason,sent_bytes=result.sent.as_ref().map(|x|x.bytes.len()),
        received_bytes=result.response.as_ref().map(|x|x.bytes.len()),
        duration_ns=result.send_ns.map(|t|result.end_ns.saturating_sub(t) as u64),"remote text attempt");
    result
}

fn dispatch(profile: &Profile, body: Arc<[u8]>, cancel: &Cancellation) -> Attempt {
    let progress = Arc::new(Mutex::new(Progress {
        meter_version: profile.meter_version.clone(),
        ..Default::default()
    }));
    if crate::meter::disabled(profile.meter_version()) {
        return progress.lock().unwrap().finish(NOT_SENT, "meter_disabled");
    }
    if !profile.production_send_enabled && !profile.loopback {
        return progress.lock().unwrap().finish(NOT_SENT, "meter_unproven");
    }
    if cancel.cancelled() {
        return cancelled(&progress);
    }
    let config = Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent(AutoHeaderValue::None)
        .accept(AutoHeaderValue::None)
        .accept_encoding(AutoHeaderValue::None)
        .timeout_resolve(Some(profile.connect))
        .timeout_connect(Some(profile.connect))
        .timeout_per_read(Some(profile.idle))
        .build();
    let agent = Agent::with_parts(
        config,
        Observer {
            progress: progress.clone(),
            body_len: body.len(),
        },
        DefaultResolver::default(),
    );
    let (sender, receiver) = mpsc::sync_channel(1);
    let worker_agent = agent.clone();
    let worker_progress = progress.clone();
    let worker_cancel = cancel.clone();
    let profile = profile.clone();
    let worker = std::thread::Builder::new()
        .name("remote-text".into())
        .spawn(move || {
            let result = exchange(
                &profile,
                &body,
                worker_agent,
                &worker_cancel,
                &worker_progress,
            );
            let _ = sender.send(result);
        });
    if worker.is_err() {
        return progress
            .lock()
            .unwrap()
            .finish(NOT_SENT, "worker_unavailable");
    }
    loop {
        // Check cancellation even while DNS, TLS, or response parsing is blocked.
        let result = receiver.recv_timeout(Duration::from_millis(10));
        if cancel.cancelled() {
            agent.shutdown();
            return cancelled(&progress);
        }
        match result {
            Ok(result) => return result,
            Err(RecvTimeoutError::Disconnected) => return io_failure(&progress),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}
fn cancelled(progress: &Shared) -> Attempt {
    let p = progress.lock().unwrap();
    let reason = if p.send.is_some() {
        "cancelled_after_send"
    } else {
        "cancelled_before_send"
    };
    p.finish(CANCELLED, reason)
}
fn io_failure(progress: &Shared) -> Attempt {
    let p = progress.lock().unwrap();
    p.finish(
        FAULT,
        if p.send.is_some() || p.uncertain_write {
            "sent_unknown"
        } else {
            "connection_failed"
        },
    )
}

// Deserializing a named field twice is rejected, including ambiguous model/stream selectors.
#[derive(Deserialize)]
struct Request {
    model: String,
    stream: bool,
    max_tokens: Option<u64>,
    #[serde(flatten)]
    rest: serde_json::Map<String, Value>,
}
fn validate(body: &[u8], profile: &Profile) -> Result<(), &'static str> {
    let req: Request = serde_json::from_slice(body).map_err(|_| "invalid_request")?;
    if ["tools", "tool_choice", "functions"]
        .iter()
        .any(|k| req.rest.contains_key(*k))
    {
        return Err("tools_forbidden");
    }
    if req.model != profile.model {
        return Err("model_mismatch");
    }
    if req.stream {
        return Err("stream_unsupported");
    }
    // The hosted D5 decision needs an explicit output reserve before writing any bytes.
    if !profile.loopback {
        let max_tokens = req.max_tokens.ok_or("missing_output_reserve")?;
        if !profile.fits(body, max_tokens) {
            return Err("capacity_exceeded");
        }
    }
    Ok(())
}
fn contains(bytes: &[u8], key: &[u8]) -> bool {
    bytes.windows(key.len()).any(|w| w == key)
}

fn exchange(
    profile: &Profile,
    body: &[u8],
    agent: Agent,
    cancel: &Cancellation,
    p: &Shared,
) -> Attempt {
    if let Err(reason) = validate(body, profile) {
        return p.lock().unwrap().finish(NOT_SENT, reason);
    }
    let Ok(key) = env::var(&profile.key_env) else {
        return p.lock().unwrap().finish(NOT_SENT, "key_unavailable");
    };
    if !key.is_empty() && contains(body, key.as_bytes()) {
        return p.lock().unwrap().finish(NOT_SENT, "key_in_body");
    }
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return p.lock().unwrap().finish(NOT_SENT, "key_invalid");
    }
    if cancel.cancelled() {
        return cancelled(p);
    }
    let mut authorization =
        ureq::http::HeaderValue::from_str(&format!("Bearer {key}")).expect("validated ASCII");
    authorization.set_sensitive(true);
    if crate::meter::disabled(profile.meter_version()) {
        return p.lock().unwrap().finish(NOT_SENT, "meter_disabled");
    }
    let response = agent
        .post(profile.endpoint.clone())
        .header("Content-Type", "application/json")
        .header("Authorization", authorization)
        .send(body);
    let Ok(mut response) = response else {
        return io_failure(p);
    };
    let status = response.status();
    p.lock().unwrap().http = Some(status.as_u16());
    let mut reader = response.body_mut().as_reader();
    // Bounded chunks allow cancellation and secret checks between reads.
    let mut chunk = [0; 8192];
    loop {
        if cancel.cancelled() {
            return cancelled(p);
        }
        let count = match reader.read(&mut chunk) {
            Ok(n) => n,
            Err(_) => return io_failure(p),
        };
        let mut state = p.lock().unwrap();
        let raw = state.response.get_or_insert_with(Default::default);
        if count == 0 {
            raw.complete = true;
            break;
        }
        let check_start = raw.bytes.len().saturating_sub(key.len() - 1);
        // Scan even the last, over-limit read before handing out its bounded prefix.
        let window = [&raw.bytes[check_start..], &chunk[..count]].concat();
        if contains(&window, key.as_bytes()) {
            state.response = None;
            return state.finish(FAULT, "key_in_response");
        }
        let retained = count.min(profile.max_response_bytes - raw.bytes.len());
        raw.append(&chunk[..retained]);
        if retained < count {
            agent.shutdown();
            return state.finish(FAULT, "response_too_large");
        }
    }
    let mut result = p.lock().unwrap().finish(FAULT, "invalid_response");
    let raw = &result.response.as_ref().expect("completed body").bytes;
    let parsed = serde_json::from_slice::<Reply>(raw);
    if !status.is_success() {
        result.reason = "http_status";
    }
    if parsed.is_err() {
        // A malformed choice does not invalidate an independently reported input count.
        if let Ok(envelope) = serde_json::from_slice::<UsageEnvelope>(raw) {
            result.usage = envelope.usage.map(|u| u.get().as_bytes().to_vec());
        }
    }
    if let Ok(reply) = parsed {
        result.model = reply.model;
        result.system_fingerprint = reply.system_fingerprint;
        result.finish_reason = reply
            .choices
            .and_then(|choices| choices.into_iter().next())
            .and_then(|c| c.finish_reason);
        result.usage = reply.usage.map(|u| u.get().as_bytes().to_vec());
        // JSON escapes may decode into a secret even when the wire spelling differs.
        if [
            &result.model,
            &result.system_fingerprint,
            &result.finish_reason,
        ]
        .into_iter()
        .flatten()
        .any(|s| s.contains(&key))
        {
            let mut state = p.lock().unwrap();
            state.response = None;
            return state.finish(FAULT, "key_in_response");
        }
        // DeepSeek Chat Completions: https://api-docs.deepseek.com/guides/safety/
        if status.as_u16() == 400
            && reply
                .error
                .as_ref()
                .and_then(|e| e.get("message"))
                .and_then(Value::as_str)
                == Some("Content Exists Risk")
        {
            (result.status, result.reason) = (REFUSED, "content_exists_risk");
        } else if status.is_success() && reply.error.is_some() {
            result.reason = "provider_error";
        } else if status.is_success() {
            (result.status, result.reason) = match result.finish_reason.as_deref() {
                Some("stop") => (COMPLETED, "stop"),
                Some("length") => (TRUNCATED, "length"),
                Some("content_filter") => (REFUSED, "content_filter"),
                Some(_) => (FAULT, "provider_finish"),
                None => (FAULT, "invalid_response"),
            }
        }
    }
    result
}
#[derive(Deserialize)]
struct Reply {
    error: Option<Value>,
    model: Option<String>,
    system_fingerprint: Option<String>,
    choices: Option<Vec<Choice>>,
    usage: Option<Box<RawValue>>,
}
#[derive(Deserialize)]
struct UsageEnvelope {
    usage: Option<Box<RawValue>>,
}
#[derive(Deserialize)]
struct Choice {
    finish_reason: Option<String>,
}
