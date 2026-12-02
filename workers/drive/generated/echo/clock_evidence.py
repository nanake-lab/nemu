"""DESIGN-CLOCK-01. Checks on normalized wire data, before any trusted source resolution."""

from __future__ import annotations

from typing import Any


def check_clock(name: str, v: dict[str, Any]) -> None:
    if name == "ClockReading":
        suffix = "calendar_ns" if v["scale"] == 2 else "ns"
        lo, hi = v.get("lower_" + suffix), v.get("upper_" + suffix)
        if lo is None and hi is None:
            raise ValueError("missing clock bounds")
    elif name in ("ClockElapsedRange", "ClockGapBound"):
        lo, hi = v.get("lower_ns"), v.get("upper_ns")
        if "nominal_ns" in v and not lo <= v["nominal_ns"] <= hi:
            raise ValueError("nominal outside elapsed bounds")
    elif name == "ClockMappedEndpoints":
        if v["start_lower_ns"] > v["start_upper_ns"]:
            raise ValueError("reversed mapped start bounds")
        lo, hi = v["end_lower_ns"], v["end_upper_ns"]
    elif name == "ClockCoverage":
        lo, hi = v["start_ns"], v["end_ns"]
    else:
        if name == "ClockGapTerm" and v["coefficient"] == 0:
            raise ValueError("empty gap term")
        if name == "ClockCheckpoint" and v["anchor_sample"]["role"] != 4:
            raise ValueError("wrong anchor role")
        if name == "ClockRecoveryEvidence":
            _recovery(v)
        return
    if lo is not None and hi is not None and lo > hi:
        raise ValueError("reversed time bounds")


def _recovery(v: dict[str, Any]) -> None:
    if v["checkpoint"]["object_type"] != "echo.clock-checkpoint":
        raise ValueError("wrong checkpoint type")
    if any(v[k]["role"] != 4 or "reading" not in v[k] for k in ("start", "end")):
        raise ValueError("missing recovery sample")
    if v["method"] == 2:
        m = v["mapping"]
        low = m["end_lower_ns"] - m["start_upper_ns"]
        high = m["end_upper_ns"] - m["start_lower_ns"]
    else:
        a, b = v["start"]["reading"], v["end"]["reading"]
        if (
            a["scale"] != 1
            or "boot_id" not in a
            or any(a[k] != b.get(k) for k in ("scale", "boot_id", "epoch", "source"))
        ):
            raise ValueError("incomparable monotonic samples")
        if any(k not in p for p in (a, b) for k in ("lower_ns", "upper_ns")):
            raise ValueError("incomplete direct samples")
        low = max(0, b["lower_ns"] - a["upper_ns"])
        high = b["upper_ns"] - a["lower_ns"]
    if v["elapsed"]["lower_ns"] < low or v["elapsed"]["upper_ns"] > high:
        raise ValueError("elapsed bounds outside endpoint evidence")
