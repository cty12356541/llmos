//! A portable, read-only export. Only validated PNG base64 goes in image URLs.

use std::fmt::Write;

use super::{Document, Status};

fn text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(super) fn render(document: &Document) -> String {
    let report = &document.report;
    let count = |status| report.records.iter().filter(|r| r.status == status).count();
    let mut page = format!(
        r#"<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>巡检报告 · {id}</title><style>{style}</style></head>
<body><main>
<header><h1>巡检报告</h1><p>编号 <b>{id}</b>　第 {revision} 版</p></header>
<section aria-label="巡检概况"><span>共 <b>{total}</b> 项</span><span>正常 <b>{ok}</b></span><span class="issue">异常 <b>{issues}</b></span><span>待复核 <b>{pending}</b></span></section>
"#,
        style = include_str!("report.css"),
        id = report.id,
        revision = report.revision,
        total = report.records.len(),
        ok = count(Status::Ok),
        issues = count(Status::Issue),
        pending = count(Status::Pending),
    );
    for (index, record) in report.records.iter().enumerate() {
        let class = if record.status == Status::Issue {
            "issue"
        } else {
            "status"
        };
        let _ = write!(
            page,
            r#"<article><div><b class="{class}">{:02}　{}</b>
<h2>{} · {}</h2><p>{}</p></div>"#,
            index + 1,
            record.status.label(),
            text(&record.route),
            text(&record.checkpoint),
            text(&record.note)
        );
        if let Some(photo) = &record.photo {
            let _ = write!(
                page,
                r#"<figure><img alt="巡检附件 {}" src="data:image/png;base64,{}">
<figcaption>附件 {}　第 {} 版<code>SHA-256 {}</code></figcaption></figure>"#,
                photo.id, photo.png_base64, photo.id, photo.revision, photo.sha256
            );
        }
        page.push_str("</article>\n");
    }
    let _ = write!(
        page,
        "<footer>报告数据摘要<code>SHA-256 {}</code></footer></main></body></html>",
        document.report_sha256
    );
    page
}
