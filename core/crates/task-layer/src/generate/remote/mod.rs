//! Offline mode B speech. P and the selected instructions form the system message.
//! D uses the committed outer principal (self → assistant, others → user). E is one
//! user data message when present, and o is always the final user message. Each
//! record is JSON with its original string ID, exact delivered text and continuation
//! IDs. Both nested data and outer messages use JSON string escaping; payload text
//! cannot create new messages. Missing-record hints are data in E.
//!
//! Purpose: 这份回答会逐条核对，再按原顺序拼成你说的话。讲过去发生的事（past_event）或自己说过、想过的话（past_self）时，在 cites 标出依据的记录编号，方便对回原话。对不上的那句不会说出口。此刻的想法（now）和其他话（other）用空的 cites。每条 text 写你想说出口的那一段。请返回 JSON，格式为 {"points":[{"type":"other","text":"...","cites":[]}]}。
//!
//! Rules: Return JSON {"points":[{"type":"past_event|past_self|now|other","text":"...","cites":[]}]}. Cite visible record IDs for past claims. Use empty cites for current thoughts and other speech. Each text is the exact speech segment, in order.
//!
//! D2/D6/D7 verify structure and visible attribution. Semantic entailment and
//! classification need a separate gold standard and verifier (like D8). Part 4/5
//! measures miscitation and fabrication until then.
mod profile;
pub(crate) use profile::legacy_instructions;
pub use profile::{DEFAULT_PROFILE, SpeechProfile};

use crate::{
    cause_projection as cp,
    task::{
        projection::{self, CloudMaterial, CloudRequest, Governance, ProjectionError, SpeechCodec},
        speech::{Kind, Point, VisibleQuote},
    },
};
use core_types::{
    contract::Limits,
    generated::{QuoteLayer, RecordVersion, TaskInput},
};
use fact_view::ModeBText;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Borrow the committed records from ModeBInput and any additional dialogue
/// records resolved by the same fact view.
pub struct Speakers<'a> {
    pub records: &'a BTreeMap<String, ModeBText>,
    pub self_id: &'a str,
}

impl Governance for Speakers<'_> {
    fn layers(&self, id: &str) -> Option<(&RecordVersion, &[QuoteLayer])> {
        let r = self.records.get(id)?;
        Some((&r.version, &r.speaker.layers))
    }
    fn self_id(&self) -> &str {
        self.self_id
    }
    fn supported(&self, point: &Point, evidence: &[&VisibleQuote<'_>]) -> bool {
        point.kind != Kind::PastEvent || evidence.iter().any(|q| q.principal != self.self_id)
    }
}

pub struct PreparedSpeech {
    pub request: CloudRequest,
    /// Local replay metadata paired with the exact sent candidate.
    pub format_version: String,
}

pub fn prepare(
    task: &TaskInput,
    mut material: CloudMaterial<'_>,
    profile: &SpeechProfile,
    provider: &remote_text::Profile,
    speakers: &Speakers<'_>,
    limits: Limits,
) -> Result<PreparedSpeech, ProjectionError> {
    if profile.requested_model != provider.requested_model() || speakers.self_id.is_empty() {
        return Err("speech model or self identity mismatch".into());
    }
    let input = &mut material.input;
    input.budget.capacity = provider.capacity().min(profile.material_budget.get());
    // RequestCodec is infallible. Validate the text boundary before invoking it.
    let mut texts = BTreeMap::new();
    for r in &input.records {
        let id = std::str::from_utf8(&r.id.0).map_err(|_| "non-UTF8 record ID")?;
        let text = std::str::from_utf8(&r.body).map_err(|_| "non-UTF8 speech record")?;
        if let Some(author) = speakers.records.get(id)
            && (author.version.branch_id != material.latest.branch_id
                || author.version.record_id != id
                || author.version.content.digest.0 != r.content_version
                || author.text != text)
        {
            return Err("speaker record does not match material".into());
        }
        texts.insert(&r.id, text);
    }
    for rel in &input.relations {
        if rel.kind == cp::RelationKind::Continuation {
            std::str::from_utf8(&rel.to.0).map_err(|_| "non-UTF8 continuation ID")?;
        }
    }
    let mut roles = BTreeMap::new();
    for d in &input.dialogue {
        let text = texts.get(&d.id).ok_or("missing dialogue")?;
        let id = utf8(&d.id.0);
        let (version, layers) = speakers.layers(id).ok_or("missing dialogue author")?;
        let outer = layers
            .first()
            .filter(|l| &l.source == version && !l.principal_id.is_empty())
            .ok_or("invalid outer speaker")?;
        if let cp::Delivered::Partial { start, end } = d.delivered
            && (start >= end
                || usize::try_from(start)
                    .ok()
                    .zip(usize::try_from(end).ok())
                    .and_then(|(s, e)| text.get(s..e))
                    .is_none())
        {
            return Err("invalid delivered UTF-8 range".into());
        }
        roles.insert(
            d.id.clone(),
            if outer.principal_id == speakers.self_id {
                "assistant"
            } else {
                "user"
            },
        );
    }
    let codec = Codec {
        profile,
        roles,
        max_tokens: task.max_tokens.0,
    };
    Ok(PreparedSpeech {
        request: projection::prepare(task, material, &codec, limits)?,
        format_version: profile.instruction().version.clone(),
    })
}

fn utf8(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("validated speech text")
}

struct Codec<'a> {
    profile: &'a SpeechProfile,
    roles: BTreeMap<cp::RecordId, &'static str>,
    max_tokens: u64,
}
impl SpeechCodec for Codec<'_> {
    fn instructions(&self) -> &str {
        &self.profile.instruction().text
    }
    fn output_reserve(&self, tokens: u64) -> Result<u64, String> {
        Ok(remote_text::output_reserve(tokens))
    }
    fn measure(&self, bytes: &[u8]) -> u64 {
        remote_text::measure(bytes) as u64
    }
    fn encode(
        &self,
        plan: &cp::RequestPlan,
        records: &cp::RecordTable,
        instructions: &str,
        hints: &[String],
    ) -> Vec<u8> {
        let message = |role: &str, content: String| json!({"role":role,"content":content});
        let record = |id: &cp::RecordId, delivered: cp::Delivered, refs: &[cp::RecordId]| {
            let body = &records.get(id).expect("assembled record").body;
            let text = match delivered {
                cp::Delivered::Full => utf8(body),
                cp::Delivered::Partial { start, end } => utf8(&body[start as usize..end as usize]),
            };
            let continuation_refs: Vec<_> = refs.iter().map(|r| utf8(&r.0)).collect();
            json!({"id": utf8(&id.0), "text": text, "continuation_refs": continuation_refs})
        };
        let mut messages = vec![message(
            "system",
            format!("{}\n\n{}", utf8(&plan.protocol), instructions),
        )];
        for d in &plan.dialogue {
            messages.push(message(
                self.roles[&d.id],
                record(&d.id, d.delivered, &d.continuation_refs).to_string(),
            ));
        }
        if !plan.experience.is_empty() || !hints.is_empty() {
            let experience: Vec<_> = plan
                .experience
                .iter()
                .map(|e| record(&e.id, cp::Delivered::Full, &e.continuation_refs))
                .collect();
            messages.push(message(
                "user",
                json!({"experience":experience,"hints":hints}).to_string(),
            ));
        }
        messages.push(message(
            "user",
            record(
                &plan.latest,
                cp::Delivered::Full,
                &plan.latest_continuation_refs,
            )
            .to_string(),
        ));
        serde_json::to_vec(&json!({
            "model": self.profile.requested_model,
            "max_tokens": self.max_tokens,
            "response_format": self.profile.response_format,
            "thinking": self.profile.thinking,
            "stream": false,
            "messages": messages,
        }))
        .expect("JSON value")
    }
}

/// Extract only the completed visible content. Provider metadata and reasoning
/// are outside the outline. checked_text decodes the strict points schema.
pub fn outline(response: &[u8]) -> Result<String, String> {
    let envelope: Value = serde_json::from_slice(response).map_err(|_| "response is not JSON")?;
    let choice = envelope["choices"]
        .as_array()
        .and_then(|choices| choices.first())
        .ok_or("missing choice")?;
    match choice["finish_reason"].as_str() {
        Some("stop") => (),
        Some("length") => return Err("truncated response".into()),
        _ => return Err("incomplete response".into()),
    }
    let content = choice
        .pointer("/message/content")
        .and_then(Value::as_str)
        .ok_or("missing message content")?;
    if content.trim().is_empty() {
        return Err("empty message content".into());
    }
    Ok(content.into())
}

#[cfg(test)]
mod tests;
