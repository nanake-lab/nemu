use super::*;
use core_types::generated::RemoteAttemptStatus::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

const PROFILE: &[u8] = include_bytes!("../../../../profiles/remote/deepseek.json");
const BODY:&[u8]=br#"{ "model":"deepseek-flash", "stream":false, "thinking":{"type":"disabled"}, "messages":[{"role":"user","content":"\u597d"}] }"#;
const REPLY:&[u8]=br#"{"model":"returned","system_fingerprint":"r1","usage":{ "prompt_tokens" : 7 },"choices":[{"finish_reason":"stop"}]}"#;
fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
fn profile(endpoint: String, idle_ms: u64) -> Profile {
    configured_profile(endpoint, idle_ms, |_| {})
}
fn configured_profile(
    endpoint: String,
    idle_ms: u64,
    configure: impl FnOnce(&mut Value),
) -> Profile {
    let mut doc: Value = serde_json::from_slice(PROFILE).unwrap();
    doc["endpoint"] = json!(endpoint);
    // Cargo supplies this known non-secret value in each test process.
    doc["key_env"] = json!("CARGO_PKG_NAME");
    doc["timeouts"]["idle_ms"] = json!(idle_ms);
    configure(&mut doc);
    let bytes = serde_json::to_vec(&doc).unwrap();
    Profile::parse(&bytes, digest(&bytes)).unwrap()
}
fn listener() -> TcpListener {
    TcpListener::bind(("127.0.0.1", 0)).unwrap()
}
fn endpoint(l: &TcpListener) -> String {
    format!("http://{}/chat/completions", l.local_addr().unwrap())
}
fn request(socket: &TcpStream) -> Vec<u8> {
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut input = BufReader::new(socket);
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        assert!(input.read_line(&mut line).unwrap() > 0);
        if line == "\r\n" {
            break;
        }
        headers.push(line.trim().to_ascii_lowercase());
    }
    assert!(
        headers
            .iter()
            .any(|h| h == "content-type: application/json")
    );
    assert!(
        headers
            .iter()
            .any(|h| h == "authorization: bearer remote-text")
    );
    assert!(headers.iter().skip(1).all(|h| {
        [
            "content-type:",
            "authorization:",
            "content-length:",
            "host:",
        ]
        .iter()
        .any(|prefix| h.starts_with(prefix))
    }));
    let len = headers
        .iter()
        .find_map(|h| h.strip_prefix("content-length: "))
        .unwrap()
        .parse()
        .unwrap();
    let mut body = vec![0; len];
    input.read_exact(&mut body).unwrap();
    body
}
fn headers(s: &mut TcpStream, status: u16, len: usize) {
    write!(s, "HTTP/1.1 {status} Test\r\nContent-Length: {len}\r\n\r\n").unwrap();
}
fn run(idle_ms: u64, server: impl FnOnce(TcpStream) + Send + 'static) -> Attempt {
    run_with(BODY, idle_ms, |_| {}, server)
}
fn run_with(
    body: &'static [u8],
    idle_ms: u64,
    configure: impl FnOnce(&mut Value),
    server: impl FnOnce(TcpStream) + Send + 'static,
) -> Attempt {
    let l = listener();
    let p = configured_profile(endpoint(&l), idle_ms, configure);
    let thread = thread::spawn(move || {
        let socket = l.accept().unwrap().0;
        assert_eq!(request(&socket), body);
        server(socket);
    });
    let attempt = send(&p, body.into(), &Cancellation::default());
    // A preflight regression must fail here, without waiting for accept().
    assert!(attempt.sent.is_some(), "{attempt:?}");
    thread.join().unwrap();
    attempt
}

#[test]
fn exact_payload_hash_metadata_usage_and_monotonic_times() {
    let result = run(2000, |mut s| {
        headers(&mut s, 200, REPLY.len());
        s.write_all(REPLY).unwrap();
    });
    assert_eq!(result.status, REMOTE_ATTEMPT_COMPLETED);
    assert!(result.send_wall.is_some());
    assert!(
        result.send_ns.unwrap() <= result.first_byte_ns.unwrap()
            && result.first_byte_ns.unwrap() <= result.end_ns
    );
    assert_eq!(result.model.as_deref(), Some("returned"));
    assert_eq!(result.system_fingerprint.as_deref(), Some("r1"));
    assert_eq!(
        result.usage.as_deref(),
        Some(br#"{ "prompt_tokens" : 7 }"#.as_slice())
    );
    for (raw, expected) in [
        (result.response.unwrap(), REPLY),
        (result.sent.unwrap(), BODY),
    ] {
        assert!(raw.complete);
        assert_eq!(*raw.bytes, expected);
        assert_eq!(raw.sha256, digest(expected));
    }
}
#[test]
fn provider_finish_and_http_errors_preserve_raw_response() {
    for (code, raw, status) in [
        (
            200,
            r#"{"choices":[{"finish_reason":"length"}]}"#,
            REMOTE_ATTEMPT_TRUNCATED,
        ),
        (
            200,
            r#"{"choices":[{"index":0,"message":{"role":"assistant","content":""},"finish_reason":"content_filter"}]}"#,
            REMOTE_ATTEMPT_CONTENT_REFUSED,
        ),
        (
            400,
            r#"{"error":{"message":"Content Exists Risk"}}"#,
            REMOTE_ATTEMPT_CONTENT_REFUSED,
        ),
        (
            401,
            r#"{"error":{"message":"denied"}}"#,
            REMOTE_ATTEMPT_SERVICE_FAULT,
        ),
        (503, "backend unavailable", REMOTE_ATTEMPT_SERVICE_FAULT),
    ] {
        let r = run(2000, move |mut s| {
            headers(&mut s, code, raw.len());
            s.write_all(raw.as_bytes()).unwrap();
        });
        assert_eq!(r.status, status);
        assert_eq!(r.http_status, Some(code));
        assert_eq!(r.response.unwrap().bytes.as_slice(), raw.as_bytes());
    }
}
#[test]
fn reset_after_complete_request_is_sent_unknown() {
    let r = run(2000, |s| {
        socket2::SockRef::from(&s)
            .set_linger(Some(Duration::ZERO))
            .unwrap()
    });
    assert_eq!(r.reason, "sent_unknown");
    assert_eq!(r.status, REMOTE_ATTEMPT_SERVICE_FAULT);
    let sent = r.sent.unwrap();
    assert!(sent.complete);
    assert_eq!(sent.sha256, digest(BODY));
    assert_eq!(*sent.bytes, BODY);
    assert!(r.response.is_none() && r.first_byte_ns.is_none());
}
#[test]
fn keepalives_extend_idle_budget_and_remain_in_raw_body() {
    let r = run(300, |mut s| {
        headers(&mut s, 200, REPLY.len() + 5);
        for _ in 0..5 {
            s.write_all(b"\n").unwrap();
            thread::sleep(Duration::from_millis(85));
        }
        s.write_all(REPLY).unwrap();
    });
    assert_eq!(r.status, REMOTE_ATTEMPT_COMPLETED);
    assert_eq!(
        *r.response.unwrap().bytes,
        [b"\n\n\n\n\n".as_slice(), REPLY].concat()
    );
}
#[test]
fn idle_timeout_keeps_only_received_prefix() {
    let r = run(100, |mut s| {
        headers(&mut s, 200, 1000);
        s.write_all(b"prefix").unwrap();
        thread::sleep(Duration::from_millis(400));
    });
    assert_eq!(r.reason, "sent_unknown");
    assert_eq!(r.http_status, Some(200));
    let raw = r.response.unwrap();
    assert!(!raw.complete);
    assert_eq!(*raw.bytes, b"prefix");
    assert_eq!(raw.sha256, digest(b"prefix"));
}
#[test]
fn cancel_while_waiting_returns_before_one_second_and_discards_late_success() {
    let l = listener();
    let p = profile(endpoint(&l), 5000);
    let (sent, seen) = mpsc::channel();
    let (release, late) = mpsc::channel();
    let server = thread::spawn(move || {
        let mut s = l.accept().unwrap().0;
        assert_eq!(request(&s), BODY);
        sent.send(()).unwrap();
        late.recv_timeout(Duration::from_secs(3)).unwrap();
        let _ = s.write_all(
            &[
                format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", REPLY.len()).as_bytes(),
                REPLY,
            ]
            .concat(),
        );
    });
    let cancel = Cancellation::default();
    let handle = cancel.clone();
    let client = thread::spawn(move || send(&p, BODY.into(), &handle));
    seen.recv_timeout(Duration::from_secs(3)).unwrap();
    let start = Instant::now();
    cancel.cancel();
    let r = client.join().unwrap();
    let elapsed = start.elapsed();
    eprintln!("cancel_to_return_us={}", elapsed.as_micros());
    assert!(elapsed < Duration::from_secs(1));
    release.send(()).unwrap();
    server.join().unwrap();
    assert_eq!(r.reason, "cancelled_after_send");
    assert_eq!(r.status, REMOTE_ATTEMPT_CANCELLED);
    assert!(r.response.is_none() && r.model.is_none());
}
#[test]
fn invalid_bodies_key_and_pre_cancel_never_connect() {
    let l = listener();
    l.set_nonblocking(true).unwrap();
    let p = profile(endpoint(&l), 2000);
    for (k, v, reason) in [
        ("tools", json!(null), "tools_forbidden"),
        ("tool_choice", json!("none"), "tools_forbidden"),
        ("functions", json!([]), "tools_forbidden"),
        ("model", json!("other"), "model_mismatch"),
        ("stream", json!(true), "stream_unsupported"),
        ("text", json!("remote-text"), "key_in_body"),
    ] {
        let mut body: Value = serde_json::from_slice(BODY).unwrap();
        body[k] = v;
        let r = send(
            &p,
            serde_json::to_vec(&body).unwrap().into(),
            &Cancellation::default(),
        );
        assert_eq!(r.status, REMOTE_ATTEMPT_NOT_SENT);
        assert_eq!(r.reason, reason);
        assert!(r.sent.is_none() && r.send_ns.is_none());
    }
    for body in [b"[]".as_slice(), b"\xff"] {
        let r = send(&p, body.into(), &Cancellation::default());
        assert_eq!(r.reason, "invalid_request");
    }
    let c = Cancellation::default();
    c.cancel();
    assert_eq!(send(&p, BODY.into(), &c).reason, "cancelled_before_send");
    assert_eq!(
        l.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}
#[test]
fn response_key_across_reads_redacts_even_on_http_error() {
    let r = run(2000, |mut s| {
        headers(&mut s, 400, 11);
        s.write_all(b"remote-").unwrap();
        thread::sleep(Duration::from_millis(25));
        s.write_all(b"text").unwrap();
    });
    assert_eq!(r.reason, "key_in_response");
    assert!(r.response.is_none() && r.usage.is_none());
    assert!(!format!("{r:?}").contains("remote-text"));
}
#[test]
fn digest_protocol_production_gate_and_meter_boundaries() {
    assert!(Profile::parse(PROFILE, [0; 32]).is_err());
    let p = Profile::parse(PROFILE, digest(PROFILE)).unwrap();
    let mut closed = p.clone();
    closed.production_send_enabled = false;
    let r = send(&closed, Arc::from(BODY), &Cancellation::default());
    assert_eq!(r.reason, "meter_unproven");
    assert!(r.sent.is_none() && r.http_status.is_none());
    assert_eq!(measure("竹".as_bytes()), 3);
    let n = p.capacity();
    assert!(p.fits(b"ab", n - 6));
    assert!(!p.fits(b"ab", n - 5));
    assert!(!p.fits(b"", u64::MAX));
    for endpoint in [
        "http://example.org",
        "http://127.0.0.1.example.org",
        "http://127.0.0.1@elsewhere.test",
    ] {
        let mut d: Value = serde_json::from_slice(PROFILE).unwrap();
        d["endpoint"] = json!(endpoint);
        let bytes = serde_json::to_vec(&d).unwrap();
        assert!(Profile::parse(&bytes, digest(&bytes)).is_err());
    }
}

#[test]
fn short_http_entity_is_unknown_even_if_prefix_looks_like_complete_json() {
    let r = run(2000, |mut s| {
        headers(&mut s, 200, REPLY.len() + 1);
        s.write_all(REPLY).unwrap();
    });
    assert_eq!(r.reason, "sent_unknown");
    assert!(r.model.is_none());
    let prefix = r.response.unwrap();
    assert!(!prefix.complete);
    assert_eq!(prefix.bytes.as_slice(), REPLY);
}

#[test]
fn redirect_cannot_forward_a_loopback_request() {
    let destination = listener();
    destination.set_nonblocking(true).unwrap();
    let location = endpoint(&destination);
    let r = run(2000, move |mut s| {
        write!(
            s,
            "HTTP/1.1 307 Temporary Redirect\r\nLocation: {location}\r\nContent-Length: 0\r\n\r\n"
        )
        .unwrap();
    });
    assert_eq!(r.http_status, Some(307));
    assert_eq!(r.reason, "http_status");
    assert_eq!(
        destination.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn caller_can_enable_or_omit_thinking_on_a_compatible_provider() {
    for body in [
        br#"{"model":"deepseek-flash","stream":false,"thinking":{"type":"enabled"}}"#.as_slice(),
        br#"{"model":"deepseek-flash","stream":false}"#,
    ] {
        let r = run_with(
            body,
            2000,
            |doc| doc["provider"] = json!("compatible"),
            |mut s| {
                headers(&mut s, 200, REPLY.len());
                s.write_all(REPLY).unwrap();
            },
        );
        assert_eq!(r.status, REMOTE_ATTEMPT_COMPLETED);
        assert_eq!(r.sent.unwrap().bytes.as_slice(), body);
    }
}

#[test]
fn response_limit_accepts_exact_fit_and_closes_unfinished_chunked_response_on_overflow() {
    for overflow in [false, true] {
        let r = run_with(
            BODY,
            2000,
            |doc| doc["max_response_bytes"] = json!(REPLY.len()),
            move |mut s| {
                write!(
                    s,
                    "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n",
                    REPLY.len()
                )
                .unwrap();
                s.write_all(REPLY).unwrap();
                if overflow {
                    s.write_all(b"\r\n1\r\nx\r\n").unwrap();
                    // No terminal chunk: the client must close without waiting for EOF or idle timeout.
                    s.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                    assert_eq!(s.read(&mut [0]).unwrap(), 0);
                } else {
                    s.write_all(b"\r\n0\r\n\r\n").unwrap();
                }
            },
        );
        let raw = r.response.unwrap();
        assert_eq!(raw.bytes.as_slice(), REPLY);
        assert_eq!(raw.sha256, digest(REPLY));
        assert_eq!(raw.complete, !overflow);
        if overflow {
            assert_eq!(r.status, REMOTE_ATTEMPT_SERVICE_FAULT);
            assert_eq!(r.reason, "response_too_large");
            assert!(r.model.is_none() && r.finish_reason.is_none() && r.usage.is_none());
        } else {
            assert_eq!(r.status, REMOTE_ATTEMPT_COMPLETED);
        }
    }
}

mod meter;
