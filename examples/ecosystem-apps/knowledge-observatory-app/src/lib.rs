//! Extract short document summaries and a deterministic inverted index.

use std::collections::BTreeMap;
use std::fmt::Write;

use sha2::{Digest, Sha256};

/// The library and CLI accept the same bounded input.
pub const MAX_INPUT_BYTES: usize = 1 << 20;

fn excerpt(text: &str) -> String {
    let first = text
        .split_inclusive(['.', '!', '?', '。', '！', '？'])
        .next()
        .unwrap_or_default();
    let mut chars = first.chars();
    let mut summary: String = chars.by_ref().take(160).collect();
    if chars.next().is_some() {
        summary.push('…');
    }
    summary
}

/// Index tab-separated ID, title and text records. Each term has one posting
/// per document with the combined number of title and body occurrences.
/// Summaries use the first sentence, capped at 160 Unicode scalar values.
///
/// # Errors
///
/// Rejects empty or oversized batches, malformed records, duplicate IDs,
/// IDs above 128 bytes and documents without indexable body text.
pub fn knowledge_index(input: &str) -> Result<String, String> {
    if input.is_empty() || input.len() > MAX_INPUT_BYTES {
        return Err("expected 1 byte to 1 MiB of knowledge records".into());
    }
    let mut documents = BTreeMap::new();
    let mut postings: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
    let mut tokens = 0_usize;
    for (index, line) in input.lines().enumerate() {
        let number = index + 1;
        let fields: Vec<_> = line.splitn(4, '\t').map(str::trim).collect();
        let &[id, title, text] = fields.as_slice() else {
            return Err(format!(
                "line {number}: expected three tab-separated fields"
            ));
        };
        if fields.iter().any(|field| field.is_empty())
            || line.chars().any(|c| c.is_control() && c != '\t')
        {
            return Err(format!("line {number}: empty field or control character"));
        }
        // IDs recur once per indexed term. Bound the size of each posting.
        if id.len() > 128 {
            return Err(format!("line {number}: ID exceeds 128 bytes"));
        }
        if !text.chars().any(char::is_alphanumeric) {
            return Err(format!("line {number}: no indexable body text"));
        }
        if documents.insert(id, (title, excerpt(text))).is_some() {
            return Err(format!("line {number}: duplicate document ID"));
        }
        for field in [title, text] {
            for term in field
                .split(|c: char| !c.is_alphanumeric())
                .filter(|s| !s.is_empty())
            {
                let docs = postings.entry(term.to_lowercase()).or_default();
                *docs.entry(id).or_default() += 1;
                tokens += 1;
            }
        }
    }

    let mut report = format!(
        "documents={} terms={} tokens={tokens}\n",
        documents.len(),
        postings.len()
    );
    for (id, (title, summary)) in documents {
        let _ = writeln!(report, "summary\t{id}\t{title}\t{summary}");
    }
    for (term, docs) in postings {
        for (id, hits) in docs {
            let _ = writeln!(report, "term\t{term}\t{id}\t{hits}");
        }
    }
    let hash = Sha256::digest(report.as_bytes());
    report.push_str("sha256=");
    for byte in hash {
        let _ = write!(report, "{byte:02x}");
    }
    report.push('\n');
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::{MAX_INPUT_BYTES, excerpt, knowledge_index};

    #[test]
    fn merges_case_variants_and_indexes_the_entire_document() {
        let input = "b\tBeta\tRUST rust.\na\tRust\tFast. Rust!";
        let report = knowledge_index(input).unwrap();
        assert!(report.starts_with(
            "documents=2 terms=3 tokens=6\n\
             summary\ta\tRust\tFast.\nsummary\tb\tBeta\tRUST rust.\n\
             term\tbeta\tb\t1\nterm\tfast\ta\t1\nterm\trust\ta\t2\nterm\trust\tb\t2\nsha256="
        ));
        let reordered = input.lines().rev().collect::<Vec<_>>().join("\r\n");
        assert_eq!(knowledge_index(&reordered).unwrap(), report);
        assert_ne!(
            knowledge_index(&input.replace("Rust!", "Safe!")).unwrap(),
            report
        );
    }

    #[test]
    fn clips_excerpts_at_character_boundaries() {
        assert_eq!(excerpt("已完成。接着检查。"), "已完成。");
        assert_eq!(excerpt(&"界".repeat(161)), format!("{}…", "界".repeat(160)));
        let report = knowledge_index("数据\tRésumé\t知识。RÉSUMÉ").unwrap();
        assert!(report.contains("term\trésumé\t数据\t2\n"));
        assert!(report.contains("term\t知识\t数据\t1\n"));
    }

    #[test]
    fn rejects_ambiguous_or_unindexable_batches() {
        for bad in [
            "",
            " ",
            "d\ttitle",
            "\ttitle\tbody",
            "d\t\tbody",
            "d\ttitle\t...",
            "d\ttitle\tbad\0value",
            "d\ttitle\tbody\textra",
            "d\tone\tbody\n d \ttwo\tother",
        ] {
            assert!(knowledge_index(bad).is_err(), "{bad:?}");
        }
        assert!(knowledge_index(&format!("{}\ttitle\tbody", "x".repeat(129))).is_err());
        assert!(knowledge_index(&"a".repeat(MAX_INPUT_BYTES + 1)).is_err());
    }
}
