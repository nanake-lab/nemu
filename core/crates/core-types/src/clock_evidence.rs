//! Structural checks for the persistent time evidence in DESIGN-CLOCK-01.
//! The caller authenticates the referenced sources against a committed prefix.
use crate::contract::{Result, require};
use crate::generated::*;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

fn ordered<T: Ord>(low: Option<T>, high: Option<T>) -> Result<()> {
    require(
        low.zip(high).is_none_or(|(a, b)| a <= b),
        "reversed time bounds",
    )
}

fn typed<T: DeserializeOwned>(fields: &Map<String, Value>) -> Result<T> {
    T::deserialize(Value::Object(fields.clone())).map_err(|e| e.to_string())
}

fn reading(r: &ClockReading) -> Result<()> {
    if r.scale == ClockScale::CLOCK_CALENDAR {
        require(
            r.lower_calendar_ns.is_some() || r.upper_calendar_ns.is_some(),
            "missing calendar bounds",
        )?;
        ordered(
            r.lower_calendar_ns.as_ref().map(|n| n.0),
            r.upper_calendar_ns.as_ref().map(|n| n.0),
        )
    } else {
        require(
            r.lower_ns.is_some() || r.upper_ns.is_some(),
            "missing clock bounds",
        )?;
        ordered(
            r.lower_ns.as_ref().map(|n| n.0),
            r.upper_ns.as_ref().map(|n| n.0),
        )
    }
}

impl ClockElapsedRange {
    /// U1's representative for Phi only. An incomplete or conflicting elapsed
    /// proof cannot be represented by this closed range.
    pub fn phi_delta_ns(&self) -> Result<u64> {
        let (lo, hi) = (self.lower_ns.0, self.upper_ns.0);
        require(lo <= hi, "reversed elapsed bounds")?;
        if let Some(n) = &self.nominal_ns {
            require((lo..=hi).contains(&n.0), "nominal outside elapsed bounds")?;
            Ok(n.0)
        } else {
            Ok(lo + (hi - lo) / 2)
        }
    }
}

fn recovery(v: &ClockRecoveryEvidence) -> Result<()> {
    require(
        v.checkpoint.object_type == "echo.clock-checkpoint",
        "wrong checkpoint type",
    )?;
    for fact in [&v.start, &v.end] {
        require(
            fact.role == ClockFactRole::CLOCK_PROCESS_CAPTURE && fact.reading.is_some(),
            "missing recovery sample",
        )?;
    }
    if v.method == ClockRecoveryMethod::CLOCK_SAME_EPOCH {
        let a = v.start.reading.as_ref().ok_or("start sample")?;
        let b = v.end.reading.as_ref().ok_or("end sample")?;
        require(
            a.scale == ClockScale::CLOCK_MONOTONIC
                && a.scale == b.scale
                && a.boot_id.is_some()
                && a.boot_id == b.boot_id
                && a.epoch == b.epoch
                && a.source == b.source,
            "incomparable monotonic samples",
        )?;
        let (Some(al), Some(au), Some(bl), Some(bu)) =
            (&a.lower_ns, &a.upper_ns, &b.lower_ns, &b.upper_ns)
        else {
            return Err("incomplete direct samples".into());
        };
        check_delta(
            &v.elapsed,
            i128::from(bl.0) - i128::from(au.0),
            i128::from(bu.0) - i128::from(al.0),
        )?;
    } else {
        let m = v.mapping.as_ref().ok_or("missing epoch mapping")?;
        check_delta(
            &v.elapsed,
            i128::from(m.end_lower_ns.0) - i128::from(m.start_upper_ns.0),
            i128::from(m.end_upper_ns.0) - i128::from(m.start_lower_ns.0),
        )?;
    }
    Ok(())
}

// i128 covers the full difference of two signed or unsigned readings.
fn check_delta(e: &ClockElapsedRange, low: i128, high: i128) -> Result<()> {
    require(
        low <= i128::from(e.lower_ns.0) && i128::from(e.upper_ns.0) <= high,
        "elapsed bounds outside endpoint evidence",
    )
}

impl ClockRecoveryEvidence {
    /// Supply the checkpoint from the current trusted head. The source verifier
    /// authenticates both endpoints, transforms and uncertainty at this prefix.
    /// A successful comparison neither reads a clock nor commits any state.
    pub fn check_recovery_binding(
        &self,
        checkpoint: &ClockCheckpoint,
        prefix: &ObjectRef,
        limits: crate::contract::Limits,
        verify_sources: impl FnOnce(&Self) -> Result<ClockElapsedRange>,
    ) -> Result<u64> {
        use crate::WireMessage;
        self.canonical_bytes(limits)?;
        let bytes = checkpoint.canonical_bytes(limits)?;
        let value = serde_json::to_value(checkpoint).map_err(|e| e.to_string())?;
        let digest = crate::contract::Schema::shared_builtin()?.digest(
            ClockCheckpoint::NAME,
            &value,
            limits,
        )?;
        require(
            self.checkpoint.resource_version == "1"
                && self.checkpoint.byte_length.0 == bytes.len() as u64
                && crate::scalar::hex(&self.checkpoint.digest.0) == digest
                && self.start == checkpoint.anchor_sample
                && self.effective_h == *prefix,
            "wrong committed clock checkpoint, sample or evidence prefix",
        )?;
        require(
            verify_sources(self)? == self.elapsed,
            "unconfirmed elapsed evidence",
        )?;
        checkpoint
            .process_anchor_ns
            .0
            .checked_add(self.elapsed.phi_delta_ns()?)
            .ok_or_else(|| "process coordinate overflow".into())
    }
}

/// Called on every nested clock object after the IDL decoder has checked its shape.
pub(crate) fn validate(name: &str, fields: &Map<String, Value>) -> Result<()> {
    match name {
        "ClockReading" => reading(&typed(fields)?),
        "ClockElapsedRange" => typed::<ClockElapsedRange>(fields)?
            .phi_delta_ns()
            .map(|_| ()),
        "ClockCoverage" => {
            let v: ClockCoverage = typed(fields)?;
            ordered(Some(v.start_ns.0), Some(v.end_ns.0))
        }
        "ClockGapBound" => {
            let v: ClockGapBound = typed(fields)?;
            ordered(v.lower_ns.map(|n| n.0), v.upper_ns.map(|n| n.0))
        }
        "ClockGapTerm" => require(
            typed::<ClockGapTerm>(fields)?.coefficient.0 != 0,
            "empty gap term",
        ),
        "ClockCheckpoint" => require(
            typed::<ClockCheckpoint>(fields)?.anchor_sample.role
                == ClockFactRole::CLOCK_PROCESS_CAPTURE,
            "wrong anchor role",
        ),
        "ClockMappedEndpoints" => {
            let m: ClockMappedEndpoints = typed(fields)?;
            ordered(Some(m.start_lower_ns.0), Some(m.start_upper_ns.0))?;
            ordered(Some(m.end_lower_ns.0), Some(m.end_upper_ns.0))
        }
        "ClockRecoveryEvidence" => recovery(&typed(fields)?),
        _ => Ok(()),
    }
}
