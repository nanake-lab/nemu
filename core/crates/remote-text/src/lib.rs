#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

/// Legacy byte-only meter. Historical profiles using it remain closed to hosted sends.
pub const METER_VERSION: &str = "request-utf8-bytes-v1";

/// Number of application payload bytes that a caller proposes to send.
pub fn measure(request: &[u8]) -> usize {
    request.len()
}

/// ADR 0045 D5 reserves the caller's entire output allowance.
pub fn output_reserve(max_tokens: u64) -> u64 {
    max_tokens
}

mod meter;
mod observe;
mod profile;
mod receipt;
mod transport;
pub use meter::{MeterCheck, restore_meter_violations};
pub use profile::Profile;
pub use receipt::{Attempt, Payload};
pub use transport::{Cancellation, send};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod live_tests;
