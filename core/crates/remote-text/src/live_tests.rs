//! Manual measurements on the official endpoint. Only numeric evidence and receipt metadata leave these tests.
use super::*;
use core_types::generated::RemoteAttemptStatus::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn official_profile() -> Profile {
    let bytes = include_bytes!("../../../../profiles/remote/deepseek.json");
    let p = Profile::parse(bytes, Sha256::digest(bytes).into()).unwrap();
    assert_eq!(
        p.endpoint.to_string(),
        "https://api.deepseek.com/chat/completions"
    );
    assert_eq!(p.requested_model(), "deepseek-flash");
    assert_eq!(p.key_env, "DEEPSEEK_API_KEY");
    p
}

#[test]
#[ignore = "30 authorized synthetic requests to the official endpoint"]
fn calibrate_hosted_overhead() {
    let mut profile = official_profile();
    // Only this ignored test may send the fixed calibration corpus before production activation.
    profile.production_send_enabled = true;
    for users in [1, 2, 4] {
        for system in [false, true] {
            let mut messages = Vec::new();
            if system {
                messages.push(json!({"role":"system","content":"A"}));
            }
            messages.extend((0..users).map(|_| json!({"role":"user","content":"A"})));
            let bytes = serde_json::to_vec(
                &json!({"model":profile.requested_model(),"messages":messages,
                "stream":false,"thinking":{"type":"disabled"},"max_tokens":1}),
            )
            .unwrap();
            // Fixed 1017 template merges adjacent users with one double-newline token between each pair.
            // BOS, User, Assistant, </think>; one content token per user; optional System and content.
            let reference = 2 * users + 3 + 2 * i64::from(system);
            for repeat in 1..=5 {
                let r = send(&profile, bytes.as_slice().into(), &Cancellation::default());
                let prompt = r
                    .usage
                    .as_deref()
                    .and_then(|u| serde_json::from_slice::<Value>(u).ok())
                    .and_then(|u| u["prompt_tokens"].as_i64());
                println!(
                    "METER_ROW {}",
                    json!({"users":users,"system":system,"repeat":repeat,"reference":reference,
                    "prompt":prompt,"overhead":prompt.map(|v|v-reference),"http":r.http_status,"reason":r.reason,
                    "model":r.model,"finish":r.finish_reason,"request_bytes":bytes.len()})
                );
                assert!(
                    matches!(
                        r.status,
                        REMOTE_ATTEMPT_COMPLETED | REMOTE_ATTEMPT_TRUNCATED
                    ) && prompt.is_some(),
                    "calibration stopped: {:?}",
                    r
                );
            }
        }
    }
}

#[test]
#[ignore = "one synthetic two-character request to the official endpoint"]
fn production_two_character_smoke() {
    let profile = official_profile();
    assert!(profile.production_send_enabled);
    let body = serde_json::to_vec(&json!({
        "model":profile.requested_model(),"stream":false,"thinking":{"type":"disabled"},
        "max_tokens":8,"messages":[{"role":"user","content":"只回复两个汉字：你好"}]
    }))
    .unwrap();
    assert!(profile.fits(&body, 8));
    let r = send(&profile, body.as_slice().into(), &Cancellation::default());
    let response = r
        .response
        .as_ref()
        .and_then(|raw| serde_json::from_slice::<Value>(&raw.bytes).ok());
    let chars = response
        .as_ref()
        .and_then(|v| v["choices"][0]["message"]["content"].as_str())
        .map(|s| s.chars().count());
    let usage = r
        .usage
        .as_deref()
        .and_then(|u| serde_json::from_slice::<Value>(u).ok());
    let elapsed = |end: Option<u128>, start: Option<u128>| {
        end.zip(start).map(|(b, a)| u64::try_from(b - a).unwrap())
    };
    println!(
        "SMOKE_ROW {}",
        json!({
            "outcome":format!("{:?}",r.status),"reason":r.reason,"model":r.model,"finish_reason":r.finish_reason,
            "usage":usage,"http":r.http_status,"meter_version":r.meter_version.as_ref(),"meter_check":format!("{:?}",r.meter_check),
            "request_bytes":body.len(),"input_bound":u64::try_from(profile.input_bound(&body)).unwrap(),"output_chars":chars,
            "send_to_first_ns":elapsed(r.first_byte_ns,r.send_ns),"first_to_end_ns":elapsed(Some(r.end_ns),r.first_byte_ns),
            "send_to_end_ns":elapsed(Some(r.end_ns),r.send_ns)
        })
    );
    assert_eq!(r.status, REMOTE_ATTEMPT_COMPLETED);
    assert_eq!(r.meter_check, MeterCheck::WithinBound);
    assert_eq!(chars, Some(2));
    assert!(usage.unwrap()["prompt_tokens"].as_u64().unwrap() <= body.len() as u64);
}
