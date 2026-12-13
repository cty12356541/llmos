//! Turn a batch of inspection notes into a reproducible per-route report.

use std::collections::BTreeMap;
use std::fmt::Write;

use sha2::{Digest, Sha256};

/// The library and CLI accept the same bounded input.
pub const MAX_INPUT_BYTES: usize = 1 << 20;

#[derive(Default)]
struct Route<'a> {
    checks: BTreeMap<&'a str, (&'a str, &'a str)>,
    ok: usize,
    issue: usize,
    pending: usize,
}

/// Group tab-separated route, checkpoint, status and note records.
/// Both routes and their checks are sorted before computing the report hash.
///
/// # Errors
///
/// Rejects empty or oversized batches, malformed records, unsupported statuses
/// and conflicting or duplicate checks on the same route.
pub fn survey_report(input: &str) -> Result<String, String> {
    if input.is_empty() || input.len() > MAX_INPUT_BYTES {
        return Err("expected 1 byte to 1 MiB of survey records".into());
    }
    let mut routes: BTreeMap<&str, Route> = BTreeMap::new();
    for (index, line) in input.lines().enumerate() {
        let number = index + 1;
        let fields: Vec<_> = line.splitn(5, '\t').map(str::trim).collect();
        let &[route, checkpoint, status, note] = fields.as_slice() else {
            return Err(format!("line {number}: expected four tab-separated fields"));
        };
        if fields.iter().any(|field| field.is_empty())
            || line.chars().any(|c| c.is_control() && c != '\t')
        {
            return Err(format!("line {number}: empty field or control character"));
        }
        let group = routes.entry(route).or_default();
        if group.checks.insert(checkpoint, (status, note)).is_some() {
            return Err(format!("line {number}: duplicate route and checkpoint"));
        }
        match status {
            "ok" => group.ok += 1,
            "issue" => group.issue += 1,
            "pending" => group.pending += 1,
            _ => return Err(format!("line {number}: expected ok, issue or pending")),
        }
    }

    let mut details = String::new();
    let (mut ok, mut issue, mut pending) = (0, 0, 0);
    for (route, group) in &routes {
        ok += group.ok;
        issue += group.issue;
        pending += group.pending;
        let _ = writeln!(
            details,
            "route\t{route}\tok={}\tissue={}\tpending={}",
            group.ok, group.issue, group.pending
        );
        for (checkpoint, (status, note)) in &group.checks {
            let _ = writeln!(details, "check\t{checkpoint}\t{status}\t{note}");
        }
    }
    let mut report = format!(
        "records={} routes={} ok={ok} issue={issue} pending={pending}\n{details}",
        ok + issue + pending,
        routes.len()
    );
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
    use super::{MAX_INPUT_BYTES, survey_report};

    #[test]
    fn groups_by_route_and_reconciles_status_totals() {
        let input = "west\tgate\tok\tlatched\n东侧\tgate\tpending\t待复核\nwest\tmeter\tissue\tlow";
        let report = survey_report(input).unwrap();
        assert!(report.starts_with(
            "records=3 routes=2 ok=1 issue=1 pending=1\n\
             route\twest\tok=1\tissue=1\tpending=0\n\
             check\tgate\tok\tlatched\ncheck\tmeter\tissue\tlow\n\
             route\t东侧\tok=0\tissue=0\tpending=1\ncheck\tgate\tpending\t待复核\nsha256="
        ));
        let reordered = input.lines().rev().collect::<Vec<_>>().join("\r\n");
        assert_eq!(survey_report(&reordered).unwrap(), report);
        assert_ne!(
            survey_report(&input.replace("low", "high")).unwrap(),
            report
        );
    }

    #[test]
    fn rejects_ambiguous_or_incomplete_batches() {
        for bad in [
            "",
            " ",
            "r\tx\tok",
            "\tx\tok\tnote",
            "r\tx\tok\t ",
            "r\tx\tbad\tnote",
            "r\tx\tok\tbad\0value",
            "r\tx\tok\tgood\textra",
            "r\tx\tok\tgood\n r \tx\tissue\tbad",
        ] {
            assert!(survey_report(bad).is_err(), "{bad:?}");
        }
        assert!(survey_report(&"a".repeat(MAX_INPUT_BYTES + 1)).is_err());
    }
}
