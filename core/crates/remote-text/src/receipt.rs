use core_types::generated::RemoteAttemptStatus;
use sha2::{Digest, Sha256};
use std::{
    fmt,
    sync::{Arc, LazyLock},
    time::{Instant, SystemTime},
};

static ORIGIN: LazyLock<Instant> = LazyLock::new(Instant::now);
pub(crate) fn now() -> u128 {
    ORIGIN.elapsed().as_nanos()
}

/// Exact application bytes. Partial receipts contain only the confirmed prefix.
pub struct Payload {
    pub bytes: Arc<Vec<u8>>,
    pub sha256: [u8; 32],
    pub complete: bool,
}

pub struct Attempt {
    pub meter_version: Arc<str>,
    pub meter_check: crate::MeterCheck,
    pub status: RemoteAttemptStatus,
    pub reason: &'static str,
    pub sent: Option<Payload>,
    pub response: Option<Payload>,
    pub model: Option<String>,
    pub system_fingerprint: Option<String>,
    pub finish_reason: Option<String>,
    pub usage: Option<Vec<u8>>,
    pub send_ns: Option<u128>,
    pub send_wall: Option<SystemTime>,
    pub first_byte_ns: Option<u128>,
    pub end_ns: u128,
    pub http_status: Option<u16>,
}
impl fmt::Debug for Attempt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attempt")
            .field("status", &self.status)
            .field("reason", &self.reason)
            .finish_non_exhaustive()
    }
}
#[derive(Default)]
pub(crate) struct Captured {
    pub bytes: Arc<Vec<u8>>,
    hash: Sha256,
    pub complete: bool,
}
impl Captured {
    pub fn append(&mut self, b: &[u8]) {
        self.hash.update(b);
        Arc::make_mut(&mut self.bytes).extend_from_slice(b);
    }
    fn payload(&self) -> Payload {
        Payload {
            bytes: self.bytes.clone(),
            sha256: self.hash.clone().finalize().into(),
            complete: self.complete,
        }
    }
}
#[derive(Default)]
pub(crate) struct Progress {
    pub meter_version: Arc<str>,
    pub send: Option<(u128, SystemTime)>,
    pub first: Option<u128>,
    pub sent: Option<Captured>,
    pub response: Option<Captured>,
    pub http: Option<u16>,
    pub uncertain_write: bool,
}
impl Progress {
    pub fn finish(&self, status: RemoteAttemptStatus, reason: &'static str) -> Attempt {
        Attempt {
            meter_version: self.meter_version.clone(),
            meter_check: crate::MeterCheck::Unchecked,
            status,
            reason,
            sent: self.sent.as_ref().map(Captured::payload),
            response: self.response.as_ref().map(Captured::payload),
            send_ns: self.send.map(|t| t.0),
            send_wall: self.send.map(|t| t.1),
            first_byte_ns: self.first,
            end_ns: now(),
            http_status: self.http,
            model: None,
            system_fingerprint: None,
            finish_reason: None,
            usage: None,
        }
    }
}
