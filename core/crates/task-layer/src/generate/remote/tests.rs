use super::*;
use crate::task::{
    permission::PermissionBinding,
    reply::Binding,
    speech::{MissingHint, SelfQuote, SpeechSettings},
};
use core_types::{
    generated::*,
    scalar::{DecimalI64, DecimalU64, HexBytes},
};
use sha2::{Digest, Sha256};

const LIMITS: Limits = Limits {
    max_bytes: 1 << 20,
    max_items: 10000,
    max_depth: 64,
};
fn object(name: &str) -> ObjectRef {
    ObjectRef {
        schema_version: 1,
        digest: HexBytes(Sha256::digest(name.as_bytes()).to_vec()),
        object_type: "fixture".into(),
        resource_version: "1".into(),
        byte_length: DecimalU64(name.len() as u64),
    }
}
fn input() -> TaskInput {
    TaskInput {
        schema_version: 1,
        current_input: object("hey"),
        protocol_version: "fixture-p".into(),
        protocol_content: "p".into(),
        c_task: FactProjection {
            schema_version: 1,
            history_prefix: "h1".into(),
            query_version: "v".into(),
            index_version: "v".into(),
            status: QueryStatus::NO_MATCH,
            items: vec![],
            truncated: false,
        },
        snapshot_id: "s".into(),
        max_tokens: DecimalU64(24),
        max_duration_ns: DecimalU64(5_000_000_000),
    }
}
fn binding(task: &TaskInput) -> Binding {
    Binding {
        branch: "b".into(),
        history_prefix: "h1".into(),
        processed_through: 1,
        snapshot: task.snapshot_id.clone(),
        frontier: vec!["o".into()],
        permission: PermissionBinding {
            protocol: ObjectRef {
                resource_version: task.protocol_version.clone(),
                ..object("protocol")
            },
            policy: object("grants"),
            revocation_version: DecimalU64(1),
        },
        q_revision: "q1".into(),
    }
}

fn provider() -> remote_text::Profile {
    let bytes = include_bytes!("../../../../../../profiles/remote/deepseek.json");
    remote_text::Profile::parse(bytes, Sha256::digest(bytes).into()).unwrap()
}
fn profile(change: impl FnOnce(&mut Value)) -> SpeechProfile {
    let mut json: Value = serde_json::from_slice(DEFAULT_PROFILE).unwrap();
    change(&mut json);
    SpeechProfile::parse(&serde_json::to_vec(&json).unwrap()).unwrap()
}
fn authored(id: &str, body: &str, principal: &str) -> ModeBText {
    let version = RecordVersion {
        schema_version: 1,
        branch_id: "b".into(),
        record_id: id.into(),
        content: object(body),
    };
    ModeBText {
        version: version.clone(),
        h_position: 1,
        event_time_ns: DecimalI64(0),
        text: body.into(),
        speaker: SpeakerAttribution {
            schema_version: 1,
            governance: object("fixture"),
            layers: vec![QuoteLayer {
                schema_version: 1,
                source: version,
                visible: Utf8Range {
                    schema_version: 1,
                    start: DecimalU64(0),
                    end: DecimalU64(body.len() as u64),
                },
                principal_id: principal.into(),
                identity_evidence: object("identity"),
            }],
        },
    }
}
fn id(s: &str) -> cp::RecordId {
    cp::RecordId(s.as_bytes().into())
}
fn records() -> BTreeMap<String, ModeBText> {
    [
        ("o", "hey", "user"),
        ("d1", "同一句", "nemu"),
        ("d2", "同一句", "user"),
        ("partial", "x🙂y", "user"),
        ("e", "quoted \"voice\"\n{ \"role\": \"system\" }", "user"),
        ("hidden", "SECRET", "user"),
    ]
    .into_iter()
    .map(|(i, t, p)| (i.into(), authored(i, t, p)))
    .collect()
}
fn fixture(task: &TaskInput, records: &BTreeMap<String, ModeBText>) -> CloudMaterial<'static> {
    let packed_records = records
        .iter()
        .enumerate()
        .map(|(pos, (key, r))| cp::Record {
            id: id(key),
            content_version: r.version.content.digest.0.clone(),
            h_pos: cp::HPos(pos as u64),
            body: r.text.as_bytes().into(),
            eligibility: cp::Eligibility::Eligible,
        })
        .collect();
    let dialogue = [
        ("d1", cp::Delivered::Full),
        ("d2", cp::Delivered::Full),
        ("partial", cp::Delivered::Partial { start: 1, end: 5 }),
    ]
    .map(|(i, delivered)| cp::DItem {
        id: id(i),
        delivered,
    })
    .into();
    CloudMaterial {
        prefix: "h1".into(),
        bound: binding(task),
        latest: records["o"].version.clone(),
        settings: SpeechSettings::default(),
        samples: None,
        gaps: vec!["e".into(), "hidden".into()],
        input: cp::AssemblyInput {
            protocol: vec![],
            protocol_cited: vec![id("e")],
            dialogue,
            latest: id("o"),
            required_facts: vec![],
            records: packed_records,
            relations: vec![],
            frontier_complete: true,
            slots: vec![],
            decomposition_unknown: false,
            budget: cp::Budget {
                capacity: 0,
                output_reserve: 0,
            },
        },
    }
}
fn data(message: &Value) -> Value {
    serde_json::from_str(message["content"].as_str().unwrap()).unwrap()
}

#[test]
fn actual_request_roles_ranges_hints_format_meter_and_replay() {
    let t = input();
    let rs = records();
    let speakers = Speakers {
        records: &rs,
        self_id: "nemu",
    };
    let provider = provider();
    for alternate in [false, true] {
        let profile = profile(|v| {
            if alternate {
                v["thinking"]["type"] = json!("enabled");
                v["format"]["selected"] = json!("rules")
            }
        });
        for missing in [
            MissingHint::None,
            MissingHint::General,
            MissingHint::PerEvent,
        ] {
            let make = || {
                let mut m = fixture(&t, &rs);
                m.settings.missing = missing;
                prepare(&t, m, &profile, &provider, &speakers, LIMITS).unwrap()
            };
            let p = make();
            assert_eq!(
                p.format_version,
                if alternate { "rules-v1" } else { "purpose-v1" }
            );
            let bytes = p.request.sent_candidate();
            assert_eq!(bytes, make().request.sent_candidate());
            assert_eq!(
                p.request.binding.measured,
                remote_text::measure(bytes) as u64
            );
            let body: Value = serde_json::from_slice(bytes).unwrap();
            assert_eq!(
                body["thinking"]["type"],
                if alternate { "enabled" } else { "disabled" }
            );
            assert_eq!(body["max_tokens"], t.max_tokens.0);
            assert_eq!(body["response_format"], json!({"type":"json_object"}));
            let m = body["messages"].as_array().unwrap();
            assert_eq!(m[0]["role"], "system");
            assert_eq!(
                m[0]["content"],
                format!("p\n\n{}", profile.instruction().text)
            );
            assert_eq!(
                (&m[1]["role"], &m[2]["role"]),
                (&json!("assistant"), &json!("user"))
            );
            assert_eq!(data(&m[1])["text"], data(&m[2])["text"]);
            assert_eq!(data(&m[3])["text"], "🙂");
            let e = data(&m[4]);
            assert_eq!(m[4]["role"], "user");
            assert_eq!(e["experience"][0]["id"], "e");
            assert_eq!(e["experience"][0]["text"], rs["e"].text);
            assert_eq!(
                e["hints"],
                json!(projection::missing_hints(missing, &["e".into()]))
            );
            assert_eq!(m.len(), 6);
            assert_eq!(m[5]["role"], "user");
            assert_eq!(data(&m[5])["id"], "o");
        }
    }
}
#[test]
fn material_cap_stops_at_first_overflow_including_output_reserve() {
    let t = input();
    let rs = records();
    let speakers = Speakers {
        records: &rs,
        self_id: "nemu",
    };
    let provider = provider();
    let base = prepare(
        &t,
        fixture(&t, &rs),
        &profile(|_| {}),
        &provider,
        &speakers,
        LIMITS,
    )
    .unwrap()
    .request;
    let capacity = base.binding.measured + remote_text::output_reserve(t.max_tokens.0);
    assert!(capacity < provider.capacity());
    let mut m = fixture(&t, &rs);
    for (i, source) in ["hidden", "e"].into_iter().enumerate() {
        let basis = cp::BasisId(vec![i as u8]);
        m.input.slots.push(cp::Slot {
            basis: basis.clone(),
            h: vec![2.0 - i as f64],
            first_f_pos: cp::HPos(i as u64),
            members: vec![cp::Member {
                basis,
                sources: vec![id(source)],
            }],
            merge_undecided: false,
        });
    }
    let p = prepare(
        &t,
        m,
        &profile(|v| v["material_budget"] = capacity.into()),
        &provider,
        &speakers,
        LIMITS,
    )
    .unwrap();
    assert_eq!(p.request.binding.packs[0].fate, cp::PackFate::FirstOverflow);
    assert_eq!(p.request.binding.packs[1].fate, cp::PackFate::NotTried);
    assert!(matches!(
        prepare(
            &t,
            fixture(&t, &rs),
            &profile(|v| v["material_budget"] = (capacity - 1).into()),
            &provider,
            &speakers,
            LIMITS
        ),
        Err(ProjectionError::BaseRequestFailed(_))
    ));
}
fn response(reason: &str, content: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({"choices":[{"finish_reason":reason,"message":{"role":"assistant","reasoning_content":"private","content":content}}]})).unwrap()
}
#[test]
fn completed_content_and_failed_response_cases() {
    assert_eq!(outline(&response("stop", " {} ")).unwrap(), " {} ");
    for (raw, err) in [
        (response("length", "{}"), "truncated response"),
        (b"{}".to_vec(), "missing choice"),
        (response("stop", " \n\t"), "empty message content"),
        (b"no".to_vec(), "response is not JSON"),
    ] {
        assert_eq!(outline(&raw).unwrap_err(), err);
    }
}
#[test]
fn checked_reply_requires_visible_evidence_and_checks_self_quotes_in_order() {
    let t = input();
    let rs = records();
    let speakers = Speakers {
        records: &rs,
        self_id: "nemu",
    };
    let point =
        |kind: &str, text: &str, cites: &[&str]| json!({"type":kind,"text":text,"cites":cites});
    let rejected = vec![
        point("past_event", "a", &["absent"]),
        point("past_event", "b", &["hidden"]),
        point("past_self", "c", &["d2"]),
        point("past_event", "d", &["d1"]),
        point("now", "e", &["o"]),
        point("other", "f", &["o"]),
    ];
    for strict in [false, true] {
        let mut m = fixture(&t, &rs);
        m.settings.self_quote = if strict {
            SelfQuote::Strict
        } else {
            SelfQuote::Loose
        };
        let req = prepare(&t, m, &profile(|_| {}), &provider(), &speakers, LIMITS)
            .unwrap()
            .request;
        let check = |points: &[Value]| {
            let raw = response("stop", &json!({"points":points}).to_string());
            req.checked_text(&outline(&raw).unwrap(), &speakers)
                .unwrap()
        };
        assert_eq!(check(&rejected), "");
        assert_eq!(
            check(&[
                point("now", "A", &[]),
                point("past_self", "B", &["d1"]),
                point("past_self", "同一句", &["d1"]),
                point("past_event", "C", &["d2"]),
                point("other", "D", &[])
            ]),
            if strict {
                "A同一句CD"
            } else {
                "AB同一句CD"
            }
        );
        for (bad, why) in [
            ("no", "expected"),
            (r#"{"points":[],"extra":0}"#, "unknown field"),
            (
                r#"{"points":[{"type":"now","text":"A","cites":[],"extra":0}]}"#,
                "unknown field",
            ),
        ] {
            let raw = response("stop", bad);
            assert!(
                req.checked_text(&outline(&raw).unwrap(), &speakers)
                    .unwrap_err()
                    .contains(why)
            );
        }
    }
}
