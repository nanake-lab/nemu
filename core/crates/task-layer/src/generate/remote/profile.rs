use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechProfile {
    version: u32,
    provider_resource: Resource,
    pub(super) requested_model: String,
    pub(super) response_format: ResponseFormat,
    pub(super) thinking: Thinking,
    pub(super) material_budget: NonZeroU64,
    material_budget_reason: String,
    format: Formats,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resource {
    file: String,
    version: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Thinking {
    r#type: ThinkingMode,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ThinkingMode {
    Enabled,
    Disabled,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ResponseFormat {
    r#type: JsonObject,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum JsonObject {
    JsonObject,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Formats {
    selected: Selection,
    purpose: Instruction,
    rules: Instruction,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Selection {
    Purpose,
    Rules,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Instruction {
    pub version: String,
    pub text: String,
}

pub const DEFAULT_PROFILE: &[u8] = include_bytes!("../../../../../../profiles/remote/speech.json");

impl SpeechProfile {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let p: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if p.version != 1
            || p.provider_resource.file != "deepseek.json"
            || p.provider_resource.version != 1
            || p.requested_model.is_empty()
            || p.material_budget_reason.is_empty()
            || p.format.purpose.version == p.format.rules.version
            || [&p.format.purpose, &p.format.rules]
                .iter()
                .any(|i| i.version.is_empty() || i.text.is_empty())
        {
            return Err("invalid speech resource".into());
        }
        Ok(p)
    }

    pub(super) fn instruction(&self) -> &Instruction {
        match self.format.selected {
            Selection::Purpose => &self.format.purpose,
            Selection::Rules => &self.format.rules,
        }
    }
}

// Preserve the pre-resource instructions for existing SpeechCodec implementations.
pub(crate) fn legacy_instructions() -> &'static str {
    static DEFAULT: std::sync::LazyLock<SpeechProfile> = std::sync::LazyLock::new(|| {
        SpeechProfile::parse(DEFAULT_PROFILE).expect("bundled speech profile")
    });
    &DEFAULT.format.rules.text
}
