use crate::{METER_VERSION, measure, output_reserve};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{net::IpAddr, time::Duration};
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
            || d.production_send_enabled
            || d.timeouts.connect_ms == 0
            || d.timeouts.idle_ms == 0
            || d.timeouts.connect_reason.is_empty()
            || d.timeouts.idle_reason.is_empty()
            || d.max_response_bytes == 0
            || d.max_response_bytes_reason.is_empty()
            || d.meter.version != METER_VERSION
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
        })
    }

    pub fn requested_model(&self) -> &str {
        &self.model
    }
    pub fn capacity(&self) -> u64 {
        self.capacity
    }
    /// Local arithmetic only. This predicate cannot authorize hosted sends.
    pub fn fits(&self, request: &[u8], max_tokens: u64) -> bool {
        self.capacity
            .checked_sub(output_reserve(max_tokens))
            .is_some_and(|room| measure(request) as u64 <= room)
    }
}
