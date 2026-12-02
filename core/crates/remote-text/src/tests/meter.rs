use super::*;

fn reply(version: &'static str, prompt: Option<usize>) -> Attempt {
    run_with(
        BODY,
        2000,
        |doc| doc["meter"]["version"] = json!(version),
        move |mut socket| {
            let mut response = json!({"choices":[{"finish_reason":"stop"}]});
            if let Some(tokens) = prompt {
                response["usage"] = json!({"prompt_tokens":tokens});
            }
            let bytes = serde_json::to_vec(&response).unwrap();
            headers(&mut socket, 200, bytes.len());
            socket.write_all(&bytes).unwrap();
        },
    )
}

fn assert_disabled(version: &str) {
    let socket = listener();
    socket.set_nonblocking(true).unwrap();
    let profile = configured_profile(endpoint(&socket), 2000, |doc| {
        doc["meter"]["version"] = json!(version)
    });
    let attempt = send(&profile, BODY.into(), &Cancellation::default());
    assert_eq!(attempt.meter_version.as_ref(), version);
    assert_eq!(attempt.status, REMOTE_ATTEMPT_NOT_SENT);
    assert_eq!(attempt.reason, "meter_disabled");
    assert!(attempt.sent.is_none());
    assert_eq!(
        socket.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn exact_input_bound_succeeds_and_one_extra_disables_version_without_losing_receipt() {
    let version = "loopback-bound";
    let bound = BODY.len() + 4;
    let exact = reply(version, Some(bound));
    assert_eq!(exact.meter_check, MeterCheck::WithinBound);
    assert_eq!(exact.status, REMOTE_ATTEMPT_COMPLETED);
    let over = reply(version, Some(bound + 1));
    assert_eq!(over.meter_check, MeterCheck::Violation);
    assert_eq!(over.meter_version.as_ref(), version);
    assert_eq!(over.status, REMOTE_ATTEMPT_SERVICE_FAULT);
    assert_eq!(over.reason, "meter_violation");
    assert_eq!(over.finish_reason.as_deref(), Some("stop"));
    assert!(over.response.unwrap().complete && over.sent.unwrap().complete);
    assert_eq!(
        serde_json::from_slice::<Value>(&over.usage.unwrap()).unwrap()["prompt_tokens"],
        bound + 1
    );
    assert_disabled(version);
}

#[test]
fn restored_violation_survives_profile_reload_and_new_version_can_send_without_usage() {
    let old = "loopback-restored";
    restore_meter_violations([old]);
    restore_meter_violations(Vec::<String>::new());
    assert_disabled(old);
    let new = reply("loopback-replacement", None);
    assert_eq!(new.meter_check, MeterCheck::Unchecked);
    assert!(new.usage.is_none());
    assert_eq!(new.status, REMOTE_ATTEMPT_COMPLETED);
    assert_disabled(old);
}

#[test]
fn legacy_profile_cannot_enable_hosted_sends() {
    let mut doc: Value = serde_json::from_slice(PROFILE).unwrap();
    doc["meter"]["version"] = json!(METER_VERSION);
    for field in [
        "server_overhead_basis",
        "server_overhead_tokens",
        "calibration",
    ] {
        doc["meter"].as_object_mut().unwrap().remove(field);
    }
    for enabled in [false, true] {
        doc["production_send_enabled"] = json!(enabled);
        let bytes = serde_json::to_vec(&doc).unwrap();
        assert_eq!(Profile::parse(&bytes, digest(&bytes)).is_ok(), !enabled);
    }
}

#[test]
fn measured_hosted_profile_reaches_preflight_without_network() {
    let mut doc: Value = serde_json::from_slice(PROFILE).unwrap();
    doc["production_send_enabled"] = json!(true);
    let bytes = serde_json::to_vec(&doc).unwrap();
    let profile = Profile::parse(&bytes, digest(&bytes)).unwrap();
    let result = send(&profile, BODY.into(), &Cancellation::default());
    assert_eq!(result.reason, "missing_output_reserve");
    let mut request: Value = serde_json::from_slice(BODY).unwrap();
    request["max_tokens"] = json!(profile.capacity());
    let result = send(
        &profile,
        serde_json::to_vec(&request).unwrap().into(),
        &Cancellation::default(),
    );
    assert_eq!(result.reason, "capacity_exceeded");
    assert!(result.sent.is_none());
}

#[test]
fn usage_on_malformed_completion_still_disables_version() {
    let version = "loopback-invalid-choice";
    let attempt = run_with(
        BODY,
        2000,
        |d| d["meter"]["version"] = json!(version),
        |mut s| {
            let bytes = br#"{"choices":false,"usage":{"prompt_tokens":10000}}"#;
            headers(&mut s, 200, bytes.len());
            s.write_all(bytes).unwrap();
        },
    );
    assert_eq!(attempt.meter_check, MeterCheck::Violation);
    assert!(attempt.response.unwrap().complete);
    assert_disabled(version);
}
