//! Stateless transformations of a caller-supplied snapshot. A digest detects
//! corruption, not authorization. Only the host may accept a proposed revision.

use std::collections::BTreeSet;
use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use field_survey_app::MAX_INPUT_BYTES;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

mod html;
mod image;
#[cfg(test)]
mod tests;

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Photo {
    id: String,
    revision: u64,
    sha256: String,
    png_base64: String,
}

#[derive(Clone, Copy, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Status {
    Ok,
    Issue,
    Pending,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Ok => "正常",
            Self::Issue => "异常",
            Self::Pending => "待复核",
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    route: String,
    checkpoint: String,
    status: Status,
    note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<Photo>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Report {
    version: u8,
    #[serde(rename = "report_id")]
    id: String,
    revision: u64,
    records: Vec<Record>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    report: Report,
    report_sha256: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    document: Document,
    expected_revision: u64,
    expected_sha256: String,
    route: String,
    checkpoint: String,
    status: Status,
    note: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Search {
    document: Document,
    query: String,
}

fn parse<T: DeserializeOwned + Serialize>(input: &str) -> Result<T> {
    const INVALID: &str = "invalid document-v1 JSON or fields";
    // Decode directly first: parsing through Value alone would discard duplicate keys.
    // Serde also accepts positional structs and objects for unit enum variants.
    // Require the emitted JSON types, permitting changes in whitespace and key order.
    let parsed: T = serde_json::from_str(input).map_err(|_| INVALID)?;
    let supplied: serde_json::Value = serde_json::from_str(input).map_err(|_| INVALID)?;
    if serde_json::to_value(&parsed).map_err(|_| INVALID)? != supplied {
        return Err(INVALID);
    }
    Ok(parsed)
}

fn json(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|_| "cannot encode document")
}

fn sha256(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn valid_text(text: &str, limit: usize) -> bool {
    (1..=limit).contains(&text.len())
        && text.trim() == text
        && !text.chars().any(|c| {
            c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

fn validate_photo(photo: &Photo) -> Result<()> {
    const MAX_PNG_BYTES: usize = 256 * 1024;
    if !valid_id(&photo.id)
        || photo.revision == 0
        || photo.png_base64.len() > MAX_PNG_BYTES.div_ceil(3) * 4
    {
        return Err("invalid photo id, revision or size");
    }
    let data = STANDARD
        .decode(&photo.png_base64)
        .map_err(|_| "invalid base64")?;
    if data.len() > MAX_PNG_BYTES || photo.sha256 != sha256(&data) {
        return Err("photo size or digest mismatch");
    }
    image::validate_png(&data)
}

impl Report {
    fn validate(&self) -> Result<()> {
        if self.version != 1 || !valid_id(&self.id) || self.revision == 0 {
            return Err("invalid version, report id or revision");
        }
        if !(1..=256).contains(&self.records.len()) {
            return Err("expected 1 to 256 records");
        }
        let mut checks = BTreeSet::new();
        let mut photos = BTreeSet::new();
        for record in &self.records {
            if !valid_text(&record.route, 128)
                || !valid_text(&record.checkpoint, 128)
                || !valid_text(&record.note, 1024)
            {
                return Err("invalid route, checkpoint or note");
            }
            if !checks.insert((&record.route, &record.checkpoint)) {
                return Err("duplicate route and checkpoint");
            }
            if let Some(photo) = &record.photo {
                if !photos.insert(&photo.id) || photos.len() > 8 {
                    return Err("duplicate photo id or too many photos");
                }
                validate_photo(photo)?;
            }
        }
        if photos.is_empty() {
            return Err("at least one photo required");
        }
        Ok(())
    }

    fn digest(&self) -> Result<String> {
        Ok(sha256(json(self)?.as_bytes()))
    }

    fn document(self) -> Result<String> {
        let report_sha256 = self.digest()?;
        let output = json(&Document {
            report: self,
            report_sha256,
        })?;
        // Leave space for the edit or search envelope on the next invocation.
        if output.len() > MAX_INPUT_BYTES - 8192 {
            return Err("document too large to reopen with edits");
        }
        Ok(output)
    }
}

impl Document {
    fn verify(&self) -> Result<()> {
        self.report.validate()?;
        if self.report_sha256 != self.report.digest()? {
            return Err("report digest mismatch");
        }
        Ok(())
    }
}

fn edit(request: Edit) -> Result<String> {
    request.document.verify()?;
    let mut report = request.document.report;
    if request.expected_revision != report.revision
        || request.expected_sha256 != request.document.report_sha256
    {
        return Err("edit base mismatch");
    }
    let record = report
        .records
        .iter_mut()
        .find(|r| r.route == request.route && r.checkpoint == request.checkpoint)
        .ok_or("unknown route and checkpoint")?;
    if !valid_text(&request.note, 1024)
        || (request.note == record.note && request.status == record.status)
    {
        return Err("invalid or unchanged edit");
    }
    record.note = request.note;
    record.status = request.status;
    report.revision = report.revision.checked_add(1).ok_or("revision overflow")?;
    report.document()
}

fn search(request: &Search) -> Result<String> {
    request.document.verify()?;
    let report = &request.document.report;
    let query = request.query.as_str();
    if !valid_text(query, 128) {
        return Err("invalid search query");
    }
    let matches: Vec<_> = report
        .records
        .iter()
        .filter(|record| {
            [&report.id, &record.route, &record.checkpoint, &record.note]
                .iter()
                .any(|text| text.contains(query))
                || record.status.label().contains(query)
                || record.photo.as_ref().is_some_and(|p| p.id.contains(query))
        })
        .map(|record| {
            serde_json::json!({
                "route": record.route, "checkpoint": record.checkpoint,
                "status": record.status, "note": record.note,
                "photo_id": record.photo.as_ref().map(|p| &p.id)
            })
        })
        .collect();
    json(&serde_json::json!({
        "report_id": report.id, "revision": report.revision, "matches": matches
    }))
}

pub(super) fn run(action: &str, input: &str) -> Result<String> {
    if input.len() > MAX_INPUT_BYTES || !input.trim_start().starts_with('{') {
        return Err("expected one JSON object up to 1 MiB");
    }
    let mut output = match action {
        "create" => {
            let report: Report = parse(input)?;
            report.validate()?;
            report.document()?
        }
        "open" | "export" => {
            let doc: Document = parse(input)?;
            doc.verify()?;
            if action == "open" {
                doc.report.document()?
            } else {
                html::render(&doc)
            }
        }
        "edit" => edit(parse(input)?)?,
        "search" => search(&parse(input)?)?,
        _ => return Err("unknown document-v1 command"),
    };
    output.push('\n');
    Ok(output)
}
