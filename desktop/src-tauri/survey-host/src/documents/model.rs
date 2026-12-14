//! The pinned worker owns the document-v1 codec, including PNG validation.
//! Check its typed result against the exact input and the requested change.
//! Declaration order here is also the worker's report digest order.
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{Execution, Result, Verb};

pub(super) const INPUT_LIMIT: usize = 1024 * 1024;
pub(super) const INVALID: &str = "invalid_input";
pub(super) const CORRUPT: &str = "storage";
pub(super) const WORKER: &str = "unavailable";
// Revisions must round-trip through the desktop's JSON numbers.
const MAX_REVISION: u64 = (1 << 53) - 1;

pub(super) fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(super) fn hex_bytes<const N: usize>(text: &str) -> Result<[u8; N]> {
    if text.len() != 2 * N || text.bytes().any(|b| b.is_ascii_uppercase()) {
        return Err(INVALID);
    }
    let mut bytes = [0; N];
    hex::decode_to_slice(text, &mut bytes).map_err(|_| INVALID)?;
    Ok(bytes)
}

pub(super) fn validate_id(id: &str) -> Result<()> {
    if !(1..=64).contains(&id.len())
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(INVALID);
    }
    Ok(())
}

fn valid_text(text: &str, max: usize) -> bool {
    (1..=max).contains(&text.len())
        && text.trim() == text
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}

pub(super) fn encode(value: &impl Serialize) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|_| CORRUPT)
}

// Decode into a concrete struct before Value can discard duplicate keys.
// The equality check also rejects positional structs and enum objects.
pub(super) fn decode<T: DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<T> {
    let parsed = serde_json::from_slice::<T>(bytes).map_err(|_| INVALID)?;
    let input = serde_json::from_slice::<Value>(bytes).map_err(|_| INVALID)?;
    if serde_json::to_value(&parsed).map_err(|_| INVALID)? != input {
        return Err(INVALID);
    }
    Ok(parsed)
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Photo {
    id: String,
    revision: u64,
    sha256: String,
    png_base64: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    route: String,
    checkpoint: String,
    status: String,
    note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<Photo>,
}

impl Record {
    fn label(&self) -> Result<&'static str> {
        match self.status.as_str() {
            "ok" => Ok("正常"),
            "issue" => Ok("异常"),
            "pending" => Ok("待复核"),
            _ => Err(INVALID),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report {
    version: u8,
    pub report_id: String,
    pub revision: u64,
    records: Vec<Record>,
}

impl Report {
    fn validate(&self) -> Result<()> {
        validate_id(&self.report_id)?;
        if self.version != 1
            || !(1..=MAX_REVISION).contains(&self.revision)
            || !(1..=256).contains(&self.records.len())
        {
            return Err(INVALID);
        }
        let mut records = BTreeSet::new();
        let mut photos = BTreeSet::new();
        for record in &self.records {
            record.label()?;
            if !valid_text(&record.route, 128)
                || !valid_text(&record.checkpoint, 128)
                || !valid_text(&record.note, 1024)
                || !records.insert((&record.route, &record.checkpoint))
            {
                return Err(INVALID);
            }
            if let Some(photo) = &record.photo {
                validate_id(&photo.id)?;
                hex_bytes::<32>(&photo.sha256)?;
                if !(1..=MAX_REVISION).contains(&photo.revision)
                    || !photos.insert(&photo.id)
                    || photo.png_base64.is_empty()
                {
                    return Err(INVALID);
                }
            }
        }
        if !(1..=8).contains(&photos.len()) {
            return Err(INVALID);
        }
        Ok(())
    }

    pub fn import(bytes: &[u8]) -> Result<(Verb, Self)> {
        if bytes.len() > INPUT_LIMIT {
            return Err(INVALID);
        }
        if let Ok(report) = decode::<Self>(bytes) {
            report.validate()?;
            return Ok((Verb::Create, report));
        }
        Ok((Verb::Open, Document::parse(bytes)?.report))
    }

    pub fn counts(&self) -> (usize, usize) {
        (
            self.records.len(),
            self.records.iter().filter(|r| r.status == "issue").count(),
        )
    }

    pub fn edited(mut self, patch: &Patch) -> Result<Self> {
        let row = self
            .records
            .iter_mut()
            .find(|r| r.route == patch.route && r.checkpoint == patch.checkpoint)
            .ok_or(INVALID)?;
        if row.status == patch.status && row.note == patch.note {
            return Err(INVALID);
        }
        row.status.clone_from(&patch.status);
        row.note.clone_from(&patch.note);
        self.revision += 1;
        self.validate()?;
        Ok(self)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    pub report: Report,
    pub report_sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Patch {
    pub expected_revision: u64,
    pub expected_sha256: String,
    pub route: String,
    pub checkpoint: String,
    pub status: String,
    pub note: String,
}

impl Document {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > INPUT_LIMIT {
            return Err(INVALID);
        }
        let doc = decode::<Self>(bytes)?;
        doc.report.validate()?;
        if doc.report_sha256 != digest(&encode(&doc.report)?) {
            return Err(INVALID);
        }
        Ok(doc)
    }

    pub fn check_base(&self, revision: u64, sha256: &str) -> Result<()> {
        if revision != self.report.revision || sha256 != self.report_sha256 {
            return Err("stale");
        }
        Ok(())
    }

    pub fn edit_input(&self, p: &Patch) -> Result<Vec<u8>> {
        self.check_base(p.expected_revision, &p.expected_sha256)?;
        encode(
            &json!({"document":self,"expected_revision":p.expected_revision,"expected_sha256":p.expected_sha256,
            "route":p.route,"checkpoint":p.checkpoint,"status":p.status,"note":p.note}),
        )
    }

    pub fn search_input(&self, query: &str) -> Result<Vec<u8>> {
        if !valid_text(query, 128) {
            return Err(INVALID);
        }
        encode(&json!({"document":self,"query":query}))
    }

    pub fn search_result(&self, query: &str, output: &[u8]) -> Result<Value> {
        let report = &self.report;
        let mut matches = Vec::new();
        for row in &report.records {
            let photo = row.photo.as_ref().map(|p| p.id.as_str());
            if [&report.report_id, &row.route, &row.checkpoint, &row.note]
                .iter()
                .any(|s| s.contains(query))
                || row.label()?.contains(query)
                || photo.is_some_and(|id| id.contains(query))
            {
                matches.push(json!({"route":row.route,"checkpoint":row.checkpoint,"status":row.status,"note":row.note,"photo_id":photo}));
            }
        }
        let mut result = serde_json::from_slice::<Value>(output).map_err(|_| WORKER)?;
        if result
            != json!({"report_id":report.report_id,"revision":report.revision,"matches":matches})
        {
            return Err(WORKER);
        }
        Ok(json!({"matches":result["matches"].take()}))
    }

    pub fn check_html(&self, output: &[u8]) -> Result<()> {
        let page = std::str::from_utf8(output).map_err(|_| WORKER)?;
        if !page.starts_with("<!doctype html>")
            || !page.trim_end().ends_with("</html>")
            || !page.contains(&format!(
                "<b>{}</b>　第 {} 版",
                self.report.report_id, self.report.revision
            ))
            || !page.contains(&format!("<code>SHA-256 {}</code>", self.report_sha256))
        {
            return Err(WORKER);
        }
        Ok(())
    }
}

pub(super) fn verify_execution(
    verb: Verb,
    input: &[u8],
    output: &[u8],
    execution: &Execution,
) -> Result<()> {
    if execution.pid == 0
        || execution.executed_at_ms == 0
        || execution.verb != verb
        || execution.input_sha256 != digest(input)
        || execution.output_sha256 != digest(output)
    {
        return Err(WORKER);
    }
    Ok(())
}
