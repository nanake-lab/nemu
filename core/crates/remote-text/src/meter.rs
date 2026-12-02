use crate::Attempt;
use core_types::generated::RemoteAttemptStatus::REMOTE_ATTEMPT_SERVICE_FAULT;
use serde::Deserialize;
use std::{collections::BTreeSet, sync::Mutex};

// A process-local projection. At startup the host restores recorded violations from H.
static DISABLED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Add every meter version with a recorded violation before accepting requests.
/// Calling again is additive and cannot re-enable a disabled version.
pub fn restore_meter_violations(versions: impl IntoIterator<Item = impl AsRef<str>>) {
    DISABLED
        .lock()
        .unwrap()
        .extend(versions.into_iter().map(|v| v.as_ref().to_owned()));
}

pub(crate) fn disabled(version: &str) -> bool {
    DISABLED.lock().unwrap().contains(version)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterCheck {
    Unchecked,
    WithinBound,
    Violation,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: u64,
}

pub(crate) fn check(attempt: &mut Attempt, input_bound: u128) {
    let Some(usage) = attempt
        .usage
        .as_deref()
        .and_then(|raw| serde_json::from_slice::<Usage>(raw).ok())
    else {
        return;
    };
    if u128::from(usage.prompt_tokens) <= input_bound {
        attempt.meter_check = MeterCheck::WithinBound;
    } else {
        restore_meter_violations([&attempt.meter_version]);
        attempt.meter_check = MeterCheck::Violation;
        attempt.status = REMOTE_ATTEMPT_SERVICE_FAULT;
        attempt.reason = "meter_violation";
    }
}
