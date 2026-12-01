use crate::{METER_VERSION, measure, output_reserve};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{net::IpAddr, sync::Arc, time::Duration};
use ureq::http::Uri;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    provider: String,
    endpoint: String,
    requested_model: String,
    fixed_parameters: Value,
    key_env: String,
    production_send_enabled: bool,
    timeouts: Timeouts,
    max_response_bytes: usize,
    max_response_bytes_reason: String,
    meter: Meter,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Timeouts {
    connect_ms: u64,
    connect_reason: String,
    idle_ms: u64,
    idle_reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Meter {
    version: String,
    capacity: u64,
    proof: Proof,
    server_overhead_tokens: Option<u64>,
    server_overhead_basis: Option<String>,
    calibration: Option<Calibration>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Calibration {
    groups: Vec<Group>,
    margin_tokens: u64,
    margin_reason: String,
    evidence_path: String,
    evidence_commit: String,
    evidence_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    users: u64,
    system: bool,
    count: u64,
    max_extra: i64,
}
impl Meter {
    fn valid(&self, production: bool) -> bool {
        if self.version == METER_VERSION {
            return !production
                && self.server_overhead_tokens.is_none()
                && self.server_overhead_basis.is_none()
                && self.calibration.is_none();
        }
        let Some(c) = &self.calibration else {
            return false;
        };
        let max = c.groups.iter().map(|g| g.max_extra).max();
        !self.version.trim().is_empty()
            && self.server_overhead_basis.as_deref() == Some("measured")
            && max.is_some_and(|m| {
                self.server_overhead_tokens
                    .is_some_and(|n| i128::from(n) == i128::from(m) + i128::from(c.margin_tokens))
            })
            && c.margin_tokens > 0
            && !c.margin_reason.trim().is_empty()
            && [1, 2, 4].into_iter().all(|n| {
                [false, true].into_iter().all(|s| {
                    c.groups
                        .iter()
                        .any(|g| g.users == n && g.system == s && g.count >= 5)
                })
            })
            && !c.evidence_path.is_empty()
            && [
                (c.evidence_commit.as_str(), 40),
                (c.evidence_sha256.as_str(), 64),
            ]
            .iter()
            .all(|(s, len)| s.len() == *len && s.bytes().all(|b| b.is_ascii_hexdigit()))
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proof {
    tokenizer: String,
    template: String,
    hosted_bound_proven: bool,
    limitation: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    url: String,
    accessed: String,
}

/// Checked against a digest supplied by the caller's trusted resource binding.
#[derive(Clone)]
pub struct Profile {
    pub(crate) endpoint: Uri,
    pub(crate) model: String,
    pub(crate) key_env: String,
    pub(crate) production_send_enabled: bool,
    pub(crate) loopback: bool,
    pub(crate) connect: Duration,
    pub(crate) idle: Duration,
    pub(crate) max_response_bytes: usize,
    capacity: u64,
    pub(crate) meter_version: Arc<str>,
    server_overhead_tokens: u64,
}

impl Profile {
    pub fn parse(bytes: &[u8], expected: [u8; 32]) -> Result<Self, &'static str> {
        if <[u8; 32]>::from(Sha256::digest(bytes)) != expected {
            return Err("profile_digest");
        }
        let d: Document = serde_json::from_slice(bytes).map_err(|_| "profile_json")?;
        let endpoint: Uri = d.endpoint.parse().map_err(|_| "endpoint")?;
        let host = endpoint.host().ok_or("endpoint")?;
        let loopback = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
        if endpoint
            .authority()
            .is_none_or(|a| a.as_str().contains('@'))
            || !(endpoint.scheme_str() == Some("https")
                || cfg!(test) && loopback && endpoint.scheme_str() == Some("http"))
        {
            return Err("endpoint");
        }
        let valid_env = !d.key_env.is_empty()
            && d.key_env.bytes().enumerate().all(|(i, b)| {
                b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit())
            });
        if d.version != 1
            || d.provider.is_empty()
            || d.requested_model.is_empty()
            || d.fixed_parameters != json!({"stream":false})
            || !valid_env
            || d.timeouts.connect_ms == 0
            || d.timeouts.idle_ms == 0
            || d.timeouts.connect_reason.is_empty()
            || d.timeouts.idle_reason.is_empty()
            || d.max_response_bytes == 0
            || d.max_response_bytes_reason.is_empty()
            || !d.meter.valid(d.production_send_enabled)
            || d.meter.capacity == 0
            || d.meter.proof.hosted_bound_proven
            || d.meter.proof.tokenizer.is_empty()
            || d.meter.proof.template.is_empty()
            || d.meter.proof.limitation.is_empty()
            || d.sources.is_empty()
            || d.sources
                .iter()
                .any(|s| s.url.is_empty() || s.accessed.is_empty())
        {
            return Err("profile_fields");
        }
        Ok(Self {
            endpoint,
            model: d.requested_model,
            key_env: d.key_env,
            production_send_enabled: d.production_send_enabled,
            loopback,
            connect: Duration::from_millis(d.timeouts.connect_ms),
            idle: Duration::from_millis(d.timeouts.idle_ms),
            max_response_bytes: d.max_response_bytes,
            capacity: d.meter.capacity,
            meter_version: d.meter.version.into(),
            server_overhead_tokens: d.meter.server_overhead_tokens.unwrap_or(0),
        })
    }

    pub fn requested_model(&self) -> &str {
        &self.model
    }
    pub fn capacity(&self) -> u64 {
        self.capacity
    }
    pub fn meter_version(&self) -> &str {
        &self.meter_version
    }
    pub(crate) fn input_bound(&self, request: &[u8]) -> u128 {
        measure(request) as u128 + u128::from(self.server_overhead_tokens)
    }
    /// D5: request bytes, measured server overhead and the caller's output reserve.
    pub fn fits(&self, request: &[u8], max_tokens: u64) -> bool {
        self.input_bound(request) + u128::from(output_reserve(max_tokens))
            <= u128::from(self.capacity)
    }
}
