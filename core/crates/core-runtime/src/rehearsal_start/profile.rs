//! V2-198. Only the embedded, reviewed bytes for this disconnected resource may load.
use crate::{Error, Result, check};
use core_kernel::dynamics::{DynamicsFuses, DynamicsLaw};
use core_types::generated::{LawVersion, Lineage};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub(super) const BYTES: &[u8] = include_bytes!("../../../../../profiles/rehearsal/start.json");
pub(super) const SCHEMA: &[u8] =
    include_bytes!("../../../../../profiles/rehearsal/start.schema.json");

#[derive(Deserialize)]
pub(super) struct Profile {
    pub version: String,
    pub nature: [f64; 4],
    pub unconfigured_roles: [String; 5],
    pub law: LawVersion,
    #[serde(with = "LawInput")]
    pub dynamics: DynamicsLaw,
    #[serde(with = "FuseInput")]
    pub fuses: DynamicsFuses,
}

#[derive(Deserialize)]
#[serde(remote = "DynamicsLaw")]
struct LawInput {
    version: String,
    baseline_prior: [f64; 4],
    gain_prior: [f64; 4],
    sigma_prior: [f64; 4],
    tau_prior_s: [f64; 4],
    baseline_weight: f64,
    variance_weight: f64,
    duration_weight: f64,
    change_prior: f64,
    change_prior_weight: f64,
    change_min: f64,
    gain_min: f64,
    gain_max: f64,
    recovery_min: f64,
    recovery_max: f64,
    detector_shift_sigma: f64,
    detector_threshold: f64,
}

#[derive(Deserialize)]
#[serde(remote = "DynamicsFuses")]
struct FuseInput {
    jump_notice: f64,
    drift_run: u64,
    drift_margin: f64,
}

// This closed v1 schema uses constants, required object members, fixed-size
// numeric vectors and primitive types. The schema is compiled into the binary.
fn matches_schema(value: &Value, schema: &Value) -> bool {
    if let Some(expected) = schema.get("const") {
        return value == expected;
    }
    match schema["type"].as_str() {
        Some("object") => {
            let (Some(object), Some(properties), Some(required)) = (
                value.as_object(),
                schema["properties"].as_object(),
                schema["required"].as_array(),
            ) else {
                return false;
            };
            schema["additionalProperties"] == false
                && required
                    .iter()
                    .all(|key| key.as_str().is_some_and(|key| object.contains_key(key)))
                && object.iter().all(|(key, field)| {
                    properties
                        .get(key)
                        .is_some_and(|rule| matches_schema(field, rule))
                })
        }
        Some("array") => value.as_array().is_some_and(|items| {
            Some(items.len() as u64) == schema["minItems"].as_u64()
                && Some(items.len() as u64) == schema["maxItems"].as_u64()
                && items
                    .iter()
                    .all(|item| matches_schema(item, &schema["items"]))
        }),
        Some("number") => value.is_number(),
        Some("integer") => value.is_u64() || value.is_i64(),
        Some("string") => value.is_string(),
        _ => false,
    }
}

impl Profile {
    pub fn load(lineage: Lineage, bytes: &[u8], schema_bytes: &[u8]) -> Result<Self> {
        check(
            lineage == Lineage::REHEARSAL,
            "start resource requires rehearsal lineage",
        )?;
        let json_error = |e: serde_json::Error| Error::Contract(e.to_string());
        let schema: Value = serde_json::from_slice(schema_bytes).map_err(json_error)?;
        let hash = core_types::scalar::hex(&Sha256::digest(bytes));
        check(
            schema["x-sha256"].as_str() == Some(&hash),
            "start resource digest mismatch",
        )?;
        let value: Value = serde_json::from_slice(bytes).map_err(json_error)?;
        check(
            matches_schema(&value, &schema),
            "unsupported rehearsal start schema or version",
        )?;
        serde_json::from_value(value).map_err(json_error)
    }
}
