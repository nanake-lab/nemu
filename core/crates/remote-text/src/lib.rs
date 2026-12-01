#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

/// Version of the local byte counter. Hosted prompt overhead is unproven.
pub const METER_VERSION: &str = "request-utf8-bytes-v1";

/// Number of application payload bytes that a caller proposes to send.
pub fn measure(request: &[u8]) -> usize {
    request.len()
}

/// ADR 0045 D5 reserves the caller's entire output allowance.
pub fn output_reserve(max_tokens: u64) -> u64 {
    max_tokens
}

mod observe;
mod profile;
mod receipt;
mod transport;
pub use profile::Profile;
pub use receipt::{Attempt, Payload};
pub use transport::{Cancellation, send};

#[cfg(test)]
mod tests;
