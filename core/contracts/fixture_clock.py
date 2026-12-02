"""Synthetic clock contracts. The week is fixture data, never a recovery limit."""

from __future__ import annotations

from copy import deepcopy
from typing import Any

from fixture_law_state import ref

WEEK = 604800 * 10**9
V = {"schema_version": 1}


def sample_clock(name: str, seed: int) -> dict[str, Any]:
    from fixture_j import reference

    branch = f"test-branch-{seed}"
    h = ref("fixture.history", 2)
    source = ref("fixture.clock-source", 30 + seed)
    reading = dict(
        V,
        scale=1,
        source=source,
        epoch="mono-A",
        boot_id="A",
        instance_id="core-A",
        lower_ns="10",
        upper_ns="10",
    )
    fact: dict[str, Any] = dict(
        V,
        role=4,
        subject=ref("fixture.capture", 4),
        observer_id="local",
        evidence=ref("fixture.trace", 5),
        effective_h=h,
        reading=reading,
    )
    checkpoint = dict(
        V,
        store_id="fixture",
        branch_id=branch,
        lineage=dict(V, lineage=1, created_at_ns="0"),
        commit_id="c0",
        committed_manifest=ref("fixture.snapshot", 6),
        durable_ingress_frontier=ref("fixture.ingress-frontier", 7),
        evidence_h=h,
        process_anchor_ns="10",
        anchor_sample=fact,
    )
    elapsed = dict(V, lower_ns=str(WEEK), upper_ns=str(WEEK), nominal_ns=str(WEEK))
    end = deepcopy(fact)
    end.update(subject=ref("fixture.capture", 8), evidence=ref("fixture.trace", 9))
    end["reading"].update(lower_ns=str(WEEK + 10), upper_ns=str(WEEK + 10))
    proof = ref("fixture.duration-proof", 10)
    kind = seed % 3 + 1
    coverage = dict(
        V,
        kind=kind,
        branch_id=branch,
        process_epoch="p",
        start_ns="10",
        end_ns=str(WEEK + 10),
        proof=ref("fixture.lifecycle-proof", 11),
        effective_h=h,
    )
    if kind == 1:
        coverage.update(boot_id="A", instance_id="core-A")
    elif kind == 3:
        coverage.update(gap_id="tail")
    gap = dict(
        V,
        branch_id=branch,
        gap_id="tail",
        lower_ns="1",
        upper_ns="4",
        evidence=ref("fixture.gap-proof", 12),
        effective_h=h,
    )
    term = dict(V, gap_id="tail", coefficient="-1" if seed % 2 else "1")
    segment = dict(
        V,
        branch_id=branch,
        segment=ref("fixture.segment", 13),
        effective_h=h,
        constant_ns="5" if seed % 2 else "0",
        terms=[term],
    )
    mapping = dict(
        V,
        target_source=ref("fixture.continuous-scale", 15),
        target_epoch="continuous",
        start_transform=ref("fixture.before-boot-map", 16),
        start_lower_ns="-10",
        start_upper_ns="-10",
        end_transform=ref("fixture.after-boot-map", 17),
        end_lower_ns=str(WEEK - 10),
        end_upper_ns=str(WEEK - 10),
    )
    # Preserve several independent shapes for each newly frozen message.
    if name == "ClockElapsedRange":
        return [
            elapsed,
            dict(V, lower_ns="0", upper_ns="0"),
            dict(V, lower_ns="0", upper_ns=str(2**64 - 1)),
        ][seed % 3]
    if name == "ClockGapTerm":
        return dict(term, gap_id=f"gap-{seed}")
    if name == "ClockMappedEndpoints":
        return dict(mapping, target_epoch=f"continuous-{seed}")
    if name == "ClockRecoveryEvidence":
        recovery = dict(
            V,
            method=1,
            checkpoint=reference("ClockCheckpoint", checkpoint),
            start=fact,
            end=end,
            elapsed=elapsed,
            proof=proof,
            effective_h=h,
        )
        if kind != 1:
            end["reading"].update(
                boot_id="B",
                instance_id="core-B",
                epoch="mono-B",
                lower_ns="0",
                upper_ns="0",
            )
            recovery.update(method=2, mapping=mapping)
        return recovery
    samples: dict[str, dict[str, Any]] = {
        "ClockReading": reading,
        "ClockTimeFact": fact,
        "ClockCheckpoint": checkpoint,
        "ClockCoverage": coverage,
        "ClockGapBound": gap,
        "ClockSegmentDuration": segment,
    }
    return samples[name]


def clock_legal() -> list[dict[str, Any]]:
    from fixture_inputs import request

    fact = sample_clock("ClockTimeFact", 0)
    reading = fact.pop("reading")
    gap = sample_clock("ClockGapBound", 0)
    segment = sample_clock("ClockSegmentDuration", 0)
    no_bounds = {k: v for k, v in gap.items() if k not in ("lower_ns", "upper_ns")}
    calendar = {k: v for k, v in reading.items() if k not in ("lower_ns", "upper_ns")}
    # The two segments refer to the same branch, prefix and gap. One is u, the other 5-u.
    other = dict(
        segment,
        segment=ref("fixture.segment", 14),
        constant_ns="5",
        terms=[dict(V, gap_id="tail", coefficient="-1")],
    )
    return [
        request(
            "ClockTimeFact",
            dict(fact, role=5, unknown_reason="completion proof pending"),
        ),
        request(
            "ClockReading",
            dict(
                calendar,
                scale=2,
                lower_calendar_ns=str(-(2**63)),
                upper_calendar_ns=str(2**63 - 1),
            ),
        ),
        request("ClockReading", dict(calendar, scale=3, lower_ns=str(2**64 - 1))),
        request("ClockGapBound", no_bounds),
        request("ClockGapBound", dict(no_bounds, lower_ns="0")),
        request("ClockGapBound", dict(gap, lower_ns="0", upper_ns="0")),
        request("ClockSegmentDuration", other),
        request(
            "ClockElapsedRange",
            dict(V, lower_ns=str(2**64 - 4), upper_ns=str(2**64 - 1)),
        ),
        request(
            "ClockElapsedRange", dict(V, lower_ns="3", upper_ns="10", nominal_ns="9")
        ),
    ]


def clock_illegal() -> list[dict[str, Any]]:
    from fixture_inputs import request

    out = []

    def bad(label: str, name: str, value: dict[str, Any]) -> None:
        out.append(dict(label=label, request=request(name, value)))

    r = sample_clock("ClockReading", 0)
    bad(
        "missing both bounds",
        "ClockReading",
        {k: v for k, v in r.items() if k not in ("lower_ns", "upper_ns")},
    )
    bad(
        "reversed adjacent large offsets",
        "ClockReading",
        dict(r, lower_ns=str(2**63 + 1), upper_ns=str(2**63)),
    )
    bad(
        "calendar scalar on monotonic axis",
        "ClockReading",
        dict(r, lower_calendar_ns="-1"),
    )
    c = sample_clock("ClockCoverage", 0)
    bad("negative run interval", "ClockCoverage", dict(c, end_ns="9"))
    bad(
        "run without instance",
        "ClockCoverage",
        {k: v for k, v in c.items() if k != "instance_id"},
    )
    bad("unknown promoted to run", "ClockCoverage", dict(c, gap_id="tail"))
    bad(
        "nominal outside credible bounds",
        "ClockElapsedRange",
        dict(V, lower_ns="2", upper_ns="4", nominal_ns="5"),
    )
    bad("single sided elapsed", "ClockElapsedRange", dict(V, lower_ns="0"))
    bad(
        "reversed gap bounds",
        "ClockGapBound",
        dict(sample_clock("ClockGapBound", 0), upper_ns="0"),
    )
    segment = sample_clock("ClockSegmentDuration", 0)
    bad(
        "duplicate shared gap in one expression",
        "ClockSegmentDuration",
        dict(segment, terms=segment["terms"] * 2),
    )
    bad("zero gap coefficient", "ClockGapTerm", dict(V, gap_id="tail", coefficient="0"))
    for key, value in [
        ("boot_id", "B"),
        ("epoch", "other"),
        ("source", ref("fixture.wrong", 2)),
        ("lower_ns", "0"),
        ("upper_ns", "9"),
    ]:
        proof = sample_clock("ClockRecoveryEvidence", 0)
        if key == "lower_ns":
            proof["end"]["reading"].update(lower_ns=value, upper_ns=value)
        else:
            proof["end"]["reading"][key] = value
        bad("invalid direct endpoint " + key, "ClockRecoveryEvidence", proof)
    proof = sample_clock("ClockRecoveryEvidence", 1)
    bad(
        "cross-epoch without mapping",
        "ClockRecoveryEvidence",
        {k: v for k, v in proof.items() if k != "mapping"},
    )
    bad(
        "unrelated object as checkpoint",
        "ClockRecoveryEvidence",
        dict(proof, checkpoint=proof["proof"]),
    )
    bad(
        "terminal self-declared trust",
        "ClockRecoveryEvidence",
        dict(proof, trusted=True),
    )
    fact = proof["end"]
    bad("unknown and located", "ClockTimeFact", dict(fact, unknown_reason="no sample"))
    bad(
        "completion is not the process anchor",
        "ClockCheckpoint",
        dict(sample_clock("ClockCheckpoint", 0), anchor_sample=dict(fact, role=5)),
    )
    wrong = deepcopy(proof)
    wrong["mapping"]["end_upper_ns"] = "0"
    bad("reversed mapped endpoint", "ClockRecoveryEvidence", wrong)
    wrong = deepcopy(proof)
    wrong["elapsed"] = dict(V, lower_ns="0", upper_ns=str(2**64 - 1))
    bad("range exceeds mapped endpoint evidence", "ClockRecoveryEvidence", wrong)
    bad(
        "integer overflow",
        "ClockElapsedRange",
        dict(V, lower_ns="0", upper_ns=str(2**64)),
    )
    return out
