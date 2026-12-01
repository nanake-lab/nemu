use core_types::{
    WireMessage,
    contract::Limits,
    generated::{
        ClockCheckpoint, ClockCoverage, ClockCoverageKind, ClockElapsedRange,
        ClockRecoveryEvidence, ClockRecoveryMethod,
    },
    scalar::{DecimalU64, unhex},
};
use serde_json::Value;

const WEEK: u64 = 604_800_000_000_000;
const LIMITS: Limits = Limits {
    max_bytes: 1 << 20,
    max_items: 4096,
    max_depth: 32,
};

fn vectors() -> Vec<Value> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/golden/legal.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn decode<T: WireMessage>(row: &Value) -> T {
    T::from_canonical(
        &unhex(row["expected"]["canonical"].as_str().unwrap()).unwrap(),
        LIMITS,
    )
    .unwrap()
}

fn named<'a>(all: &'a [Value], name: &'a str) -> impl Iterator<Item = &'a Value> {
    all.iter().filter(move |r| r["request"]["name"] == name)
}

#[test]
fn sys23_week_with_shutdown_or_continuous_idle_has_separate_elapsed_and_lifecycle_evidence() {
    let all = vectors();
    for (method, kind, confirmed_run) in [
        (
            ClockRecoveryMethod::CLOCK_MAPPED,
            ClockCoverageKind::CLOCK_STOPPED,
            0,
        ),
        (
            ClockRecoveryMethod::CLOCK_SAME_EPOCH,
            ClockCoverageKind::CLOCK_RUNNING,
            WEEK,
        ),
    ] {
        let proof = named(&all, "ClockRecoveryEvidence")
            .map(decode::<ClockRecoveryEvidence>)
            .find(|p| p.method == method)
            .unwrap();
        let checkpoint: ClockCheckpoint = decode(
            named(&all, "ClockCheckpoint")
                .find(|r| {
                    r["expected"]["digest"] == core_types::scalar::hex(&proof.checkpoint.digest.0)
                })
                .unwrap(),
        );
        let cover = named(&all, "ClockCoverage")
            .map(decode::<ClockCoverage>)
            .find(|c| c.branch_id == checkpoint.branch_id && c.kind == kind)
            .unwrap();
        let independent = ClockElapsedRange {
            schema_version: 1,
            lower_ns: DecimalU64(WEEK),
            upper_ns: DecimalU64(WEEK),
            nominal_ns: Some(DecimalU64(WEEK)),
        };
        let check = |c: &ClockCheckpoint, p: &ClockRecoveryEvidence| {
            p.check_recovery_binding(c, &checkpoint.evidence_h, LIMITS, |candidate| {
                if candidate.proof == proof.proof
                    && candidate.mapping == proof.mapping
                    && candidate.end == proof.end
                {
                    Ok(independent.clone())
                } else {
                    Err("unrecognized fixture evidence".into())
                }
            })
        };
        assert_eq!(
            check(&checkpoint, &proof).unwrap(),
            checkpoint.process_anchor_ns.0 + WEEK
        );
        assert_eq!(cover.effective_h, checkpoint.evidence_h);
        assert_eq!(cover.end_ns.0 - cover.start_ns.0, WEEK);
        let run_length = match cover.kind {
            ClockCoverageKind::CLOCK_RUNNING => {
                assert!(cover.instance_id.is_some());
                cover.end_ns.0 - cover.start_ns.0
            }
            ClockCoverageKind::CLOCK_STOPPED => 0,
            ClockCoverageKind::CLOCK_UNKNOWN_COVERAGE => panic!("fixture lacks coverage"),
        };
        assert_eq!(run_length, confirmed_run);
        let mut other = checkpoint.clone();
        other.branch_id.push('x');
        assert!(check(&other, &proof).is_err());
        let mut stale = proof.clone();
        stale.effective_h = stale.proof.clone();
        assert!(check(&checkpoint, &stale).is_err());
        let mut substituted = proof.clone();
        substituted.end.observer_id.push('x');
        assert!(check(&checkpoint, &substituted).is_err());
        assert!(
            proof
                .check_recovery_binding(&checkpoint, &checkpoint.evidence_h, LIMITS, |_| Err(
                    "source unavailable or incompatible".into()
                ))
                .is_err()
        );
    }
}

#[test]
fn nominal_takes_precedence_and_interval_only_phi_uses_exact_lower_midpoint() {
    let mut e = ClockElapsedRange {
        schema_version: 1,
        lower_ns: DecimalU64(u64::MAX - 3),
        upper_ns: DecimalU64(u64::MAX),
        nominal_ns: None,
    };
    assert_eq!(e.phi_delta_ns().unwrap(), u64::MAX - 2);
    e.nominal_ns = Some(DecimalU64(u64::MAX));
    assert_eq!(e.phi_delta_ns().unwrap(), u64::MAX);
    e.nominal_ns = Some(DecimalU64(0));
    assert!(e.phi_delta_ns().is_err());
}

#[test]
fn both_segment_encodings_refer_to_the_same_bounded_gap_at_one_prefix() {
    use core_types::generated::{ClockGapBound, ClockSegmentDuration};

    let all = vectors();
    let gap = named(&all, "ClockGapBound")
        .map(decode::<ClockGapBound>)
        .find(|g| g.branch_id == "test-branch-0" && g.lower_ns.is_some() && g.upper_ns.is_some())
        .unwrap();
    let segments: Vec<_> = named(&all, "ClockSegmentDuration")
        .map(decode::<ClockSegmentDuration>)
        .filter(|s| s.branch_id == gap.branch_id)
        .collect();
    assert_eq!(segments.len(), 2);
    assert_ne!(segments[0].segment, segments[1].segment);
    for s in &segments {
        assert_eq!(s.effective_h, gap.effective_h);
        assert_eq!(s.terms.len(), 1);
        assert_eq!(s.terms[0].gap_id, gap.gap_id);
    }
    let (lo, hi) = (gap.lower_ns.unwrap().0, gap.upper_ns.unwrap().0);
    assert_eq!((lo, hi), (1, 4));
    for u in lo..=hi {
        let ns: Vec<_> = segments
            .iter()
            .map(|s| {
                i128::from(s.constant_ns.0) + i128::from(s.terms[0].coefficient.0) * i128::from(u)
            })
            .collect();
        assert_eq!(ns, [i128::from(u), 5 - i128::from(u)]);
    }
}
