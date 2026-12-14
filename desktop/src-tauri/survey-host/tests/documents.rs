//! A deterministic worker double for exercising the real ArtifactStore. Installed
//! execution and signatures are independently checked by the host integration gate.
use std::fs;
use std::path::Path;
use std::sync::{
    Arc, Barrier,
    atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
};

use llmos_survey_host::{
    Execution, Grant, Identity, Result, Runner, Verb,
    documents::{Outcome, Request, dispatch},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn id(n: u64) -> String {
    format!("{n:032x}")
}

fn report(name: &str, revision: u64, status: &str, note: &str) -> String {
    // Canonical field order emitted by field-survey-app --document-v1, raw 1x1 PNG.
    format!(
        r#"{{"version":1,"report_id":"{name}","revision":{revision},"records":[{{"route":"A","checkpoint":"B","status":"{status}","note":{},"photo":{{"id":"P","revision":1,"sha256":"431ced6916a2a21a156e38701afe55bbd7f88969fbbfc56d7fe099d47f265460","png_base64":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="}}}}]}}"#,
        json!(note)
    )
}
fn create(n: u64, name: &str) -> Value {
    json!({"op":"create","commandId":id(n),"reportJson":report(name, 6, "pending", "原文")})
}
fn edit(n: u64, base: &Value, note: &str) -> Value {
    json!({"op":"edit","commandId":id(n),"reportId":"R","expectedRevision":base["report"]["revision"],
        "expectedSha256":base["report_sha256"],"route":"A","checkpoint":"B","status":"issue","note":note})
}
fn query(n: u64) -> Value {
    json!({"op":"query","commandId":id(n)})
}

#[derive(Default)]
struct Access {
    denied: AtomicBool,
    published: AtomicUsize,
    stop_after: Option<usize>,
}
impl Grant for Access {
    fn check(&self) -> Result<()> {
        if self.denied.load(SeqCst) {
            Err("expired")
        } else {
            Ok(())
        }
    }
    fn publish<T>(&self, write: impl FnOnce() -> Result<T>) -> Result<T> {
        self.check()?;
        if self.stop_after == Some(self.published.fetch_add(1, SeqCst)) {
            return Err("expired");
        }
        write()
    }
}
struct Worker {
    identity: Identity,
    calls: AtomicUsize,
    barrier: Option<Arc<Barrier>>,
    tamper: bool,
    stale: AtomicBool,
    after_run: Option<Arc<Access>>,
}
impl Default for Worker {
    fn default() -> Self {
        Self {
            identity: Identity {
                publisher_key: "1".repeat(64),
                package_sha256: "2".repeat(64),
                executable_sha256: "3".repeat(64),
                application_id: id(8),
                installation_id: id(5),
                generation: 1,
                principal: id(10),
            },
            calls: AtomicUsize::new(0),
            barrier: None,
            tamper: false,
            stale: AtomicBool::new(false),
            after_run: None,
        }
    }
}
impl Runner for Worker {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn recheck(&self) -> Result<()> {
        if self.stale.load(SeqCst) {
            Err("not_ready")
        } else {
            Ok(())
        }
    }
    fn run(&self, verb: Verb, input: &[u8]) -> Result<(Vec<u8>, Execution)> {
        self.calls.fetch_add(1, SeqCst);
        let data: Value = serde_json::from_slice(input).map_err(|_| "invalid_input")?;
        let r = match verb {
            Verb::Create => &data,
            Verb::Edit | Verb::Search => &data["document"]["report"],
            _ => &data["report"],
        };
        let name = r["report_id"].as_str().ok_or("invalid_input")?;
        let revision = r["revision"].as_u64().ok_or("invalid_input")?;
        let one = &r["records"][0];
        let mut line = match verb {
            Verb::Create | Verb::Edit | Verb::Open => {
                let change = verb == Verb::Edit;
                if change && let Some(barrier) = &self.barrier { barrier.wait(); }
                let source = if change { &data } else { one };
                let text = report(name, revision + u64::from(change), source["status"].as_str().unwrap(),
                                  if self.tamper { "越界" } else { source["note"].as_str().unwrap() });
                format!(r#"{{"report":{text},"report_sha256":"{}"}}"#, sha(text.as_bytes()))
            },
            Verb::Search => json!({"report_id":name,"revision":revision,"matches":[{"route":"A","checkpoint":"B","status":one["status"],"note":one["note"],"photo_id":"P"}]}).to_string(),
            Verb::Export => format!("<!doctype html>\n<html><b>{name}</b>　第 {revision} 版<code>SHA-256 {}</code></html>",data["report_sha256"].as_str().unwrap()),
        };
        line.push('\n');
        if let Some(access) = &self.after_run {
            access.denied.store(true, SeqCst);
        }
        let execution = Execution {
            verb,
            pid: 37,
            input_sha256: sha(input),
            output_sha256: sha(line.as_bytes()),
            executed_at_ms: 42000,
        };
        Ok((line.into_bytes(), execution))
    }
}
fn call(root: &Path, worker: &Worker, access: &Access, req: Value) -> Result<Outcome> {
    dispatch(root, worker, access, serde_json::from_value(req).unwrap())
}
fn run(root: &Path, req: Value) -> Value {
    call(root, &Worker::default(), &Access::default(), req)
        .unwrap()
        .response
}
#[test]
fn rejects_authority_and_path_injection_before_io() {
    for req in [
        json!({"op":"list","path":"/tmp"}),
        json!({"op":"open","reportId":"R","allow":true}),
        json!({"op":"export","reportId":"R","format":"pdf","expectedRevision":6,"expectedSha256":"x"}),
        json!({"op":"query","commandId":id(1),"principal":"other"}),
    ] {
        assert!(serde_json::from_value::<Request>(req).is_err());
    }
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("absent");
    let worker = Worker::default();
    let access = Access::default();
    access.denied.store(true, SeqCst);
    assert_eq!(
        call(&root, &worker, &access, create(1, "R")).err(),
        Some("expired")
    );
    assert!(!root.exists());
    assert_eq!(worker.calls.load(SeqCst), 0);
}
#[test]
fn committed_history_single_use_and_reinstall_readback() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = run(root, create(1, "R"));
    let second = run(root, edit(2, &first["document"], "修正"));
    assert_eq!(second["state"], "committed");
    assert_eq!(second["receipt"]["revision"], 7);
    assert_eq!(second["receipt"]["artifactRevision"], 2);
    assert_eq!(second["receipt"]["execution"]["verb"], "edit");
    assert_eq!(run(root, query(1)), first);
    assert_eq!(run(root, query(2)), second);
    for req in [
        create(1, "R"),
        create(1, "X"),
        edit(2, &first["document"], "另一次"),
    ] {
        assert_eq!(
            call(root, &Worker::default(), &Access::default(), req).err(),
            Some("id_reused")
        );
    }
    let mut installed = Worker::default();
    installed.identity.installation_id = id(44);
    installed.identity.principal = id(55);
    let reopened = call(
        root,
        &installed,
        &Access::default(),
        json!({"op":"open","reportId":"R"}),
    )
    .unwrap()
    .response;
    assert_eq!(
        reopened["history"],
        json!([second["receipt"], first["receipt"]])
    );
    assert_eq!(reopened["receipt"], second["receipt"]);
    assert_eq!(reopened["document"], second["document"]);
    run(root, create(3, "S"));
    let list = run(root, json!({"op":"list"}));
    assert_eq!(list["reports"].as_array().unwrap().len(), 2);
    assert_eq!(list["drafts"], json!([]));
    installed.identity.application_id = id(77);
    assert_eq!(
        call(root, &installed, &Access::default(), query(1)).err(),
        Some("not_found")
    );
    assert_eq!(
        call(root, &installed, &Access::default(), json!({"op":"list"}))
            .unwrap()
            .response,
        json!({"reports":[],"drafts":[]})
    );
}
#[test]
fn competing_edits_keep_losing_patch_and_same_bytes_have_one_winner() {
    for other in ["乙", "甲"] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let base = run(root, create(1, "R"));
        let worker = Worker {
            barrier: Some(Arc::new(Barrier::new(2))),
            ..Worker::default()
        };
        let access = Access::default();
        let results = std::thread::scope(|scope| {
            let a = scope.spawn(|| {
                call(root, &worker, &access, edit(2, &base["document"], "甲"))
                    .unwrap()
                    .response
            });
            let b = call(root, &worker, &access, edit(3, &base["document"], other))
                .unwrap()
                .response;
            [a.join().unwrap(), b]
        });
        assert_eq!(
            results.iter().filter(|x| x["state"] == "committed").count(),
            1
        );
        let loser = results.iter().find(|x| x["state"] == "conflict").unwrap();
        let loser_id = loser["commandId"].as_str().unwrap();
        assert_eq!(
            loser["edit"]["note"],
            if *loser_id == id(2) { "甲" } else { other }
        );
        assert_eq!(run(root, json!({"op":"list"}))["drafts"], json!([loser]));
        assert_eq!(
            run(root, json!({"op":"dismiss","commandId":loser_id})),
            json!({"dismissed":true})
        );
        assert_eq!(run(root, json!({"op":"list"}))["drafts"], json!([]));
        assert_eq!(
            run(root, json!({"op":"query","commandId":loser_id})),
            *loser
        );
        assert_eq!(
            run(root, edit(4, &base["document"], "迟到"))["state"],
            "conflict"
        );
    }
}
#[test]
fn read_export_require_live_grant_and_current_base() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = run(root, create(1, "R"));
    let base = &first["document"];
    let mut req = json!({"op":"search","reportId":"R","expectedRevision":6,"expectedSha256":base["report_sha256"],"query":"原文"});
    let worker = Worker::default();
    let access = Access::default();
    let matches = run(root, req.clone());
    assert_eq!(matches["matches"][0]["photo_id"], "P");
    req.as_object_mut().unwrap().remove("query");
    req["op"] = json!("export");
    req["format"] = json!("json");
    let json_bytes = call(root, &worker, &access, req.clone())
        .unwrap()
        .export
        .unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&json_bytes).unwrap(), *base);
    let other = tempfile::tempdir().unwrap();
    let imported = run(
        other.path(),
        json!({"op":"create","commandId":id(88),"reportJson":String::from_utf8(json_bytes).unwrap()}),
    );
    assert_eq!(imported["document"], *base);
    req["format"] = json!("html");
    assert!(
        call(root, &worker, &access, req.clone())
            .unwrap()
            .export
            .unwrap()
            .starts_with(b"<!doctype html>")
    );
    let late = Arc::new(Access::default());
    let revoked = Worker {
        after_run: Some(late.clone()),
        ..Worker::default()
    };
    assert_eq!(
        call(root, &revoked, &late, req.clone()).err(),
        Some("expired")
    );
    run(root, edit(2, base, "修正"));
    assert_eq!(
        call(root, &worker, &access, req.clone()).err(),
        Some("stale")
    );
    access.denied.store(true, SeqCst);
    for denied in [
        query(1),
        req,
        json!({"op":"search","reportId":"R","expectedRevision":6,"expectedSha256":base["report_sha256"],"query":"原文"}),
    ] {
        assert_eq!(call(root, &worker, &access, denied).err(), Some("expired"));
    }
}
#[test]
fn late_or_malformed_worker_cannot_commit() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let late = Arc::new(Access::default());
    let revoked = Worker {
        after_run: Some(late.clone()),
        ..Worker::default()
    };
    assert_eq!(
        call(root, &revoked, &late, create(1, "R")).err(),
        Some("expired")
    );
    let bad = Worker {
        tamper: true,
        ..Worker::default()
    };
    assert!(call(root, &bad, &Access::default(), create(2, "R")).is_err());
    assert_eq!(
        run(root, json!({"op":"list"})),
        json!({"reports":[],"drafts":[]})
    );
    let base = run(root, create(3, "R"));
    assert!(
        call(
            root,
            &bad,
            &Access::default(),
            edit(4, &base["document"], "改动")
        )
        .is_err()
    );
    let mut forged = edit(5, &base["document"], "修订");
    forged["expectedSha256"] = json!("0".repeat(64));
    assert_eq!(
        call(root, &Worker::default(), &Access::default(), forged).err(),
        Some("stale")
    );
    let mut forged_doc = base["document"].clone();
    forged_doc["report"]["records"][0]["note"] = json!("伪造");
    let import = json!({"op":"create","commandId":id(6),"reportJson":forged_doc.to_string()});
    assert_eq!(
        call(root, &Worker::default(), &Access::default(), import).err(),
        Some("invalid_input")
    );
    assert_eq!(
        run(root, json!({"op":"open","reportId":"R"}))["document"],
        base["document"]
    );
    for n in [1, 2, 4, 5, 6] {
        assert_eq!(
            call(root, &Worker::default(), &Access::default(), query(n)).err(),
            Some("not_found")
        );
    }
}
#[test]
fn interrupted_edit_is_reconciled_only_by_query_and_cannot_be_dismissed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let base = run(root, create(1, "R"));
    let interrupted = Access {
        stop_after: Some(1),
        ..Access::default()
    };
    let req = edit(2, &base["document"], "保留的编辑");
    assert_eq!(
        call(root, &Worker::default(), &interrupted, req.clone()).err(),
        Some("expired")
    );
    let pending = run(root, query(2));
    assert_eq!(pending["state"], "unknown");
    assert_eq!(pending["canRecover"], true);
    assert_eq!(pending["edit"]["note"], "保留的编辑");
    assert_eq!(
        run(root, json!({"op":"list"}))["drafts"],
        json!([{"commandId":id(2),"reportId":"R","state":"unknown"}])
    );
    assert!(
        call(
            root,
            &Worker::default(),
            &Access::default(),
            json!({"op":"dismiss","commandId":id(2)})
        )
        .is_err()
    );
    assert_eq!(
        call(root, &Worker::default(), &Access::default(), req).err(),
        Some("id_reused")
    );
    assert_eq!(
        run(root, json!({"op":"open","reportId":"R"}))["document"],
        base["document"]
    );
    assert_eq!(run(root, query(2)), pending);
    let other = run(root, edit(3, &base["document"], "另一窗口的修订"));
    let retry = run(root, edit(4, &base["document"], "保留的编辑"));
    assert_eq!(retry["state"], "conflict");
    assert_eq!(run(root, query(2))["state"], "conflict");
    assert_eq!(run(root, query(2))["edit"], pending["edit"]);
    assert_eq!(run(root, query(3)), other);
}

#[test]
fn competing_reuse_of_one_number_cannot_publish_twice() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let base = run(root, create(1, "R"));
    let worker = Worker {
        barrier: Some(Arc::new(Barrier::new(2))),
        ..Worker::default()
    };
    let access = Access::default();
    let results = std::thread::scope(|scope| {
        let a = scope.spawn(|| call(root, &worker, &access, edit(2, &base["document"], "一")));
        let b = call(root, &worker, &access, edit(2, &base["document"], "二"));
        [a.join().unwrap(), b]
    });
    assert_eq!(results.iter().filter(|res| res.is_ok()).count(), 1);
    assert_eq!(
        results.iter().find_map(|res| res.as_ref().err()),
        Some(&"id_reused")
    );
    let committed = run(root, query(2));
    assert_eq!(committed["state"], "committed");
    assert_eq!(committed["receipt"]["artifactRevision"], 2);
    assert_eq!(
        committed,
        results.into_iter().flatten().next().unwrap().response
    );
}

#[test]
fn a_new_head_during_read_fences_search_and_export() {
    struct Late<'a> {
        inner: Worker,
        path: &'a Path,
        edit: Value,
    }
    impl Runner for Late<'_> {
        fn identity(&self) -> &Identity {
            self.inner.identity()
        }
        fn recheck(&self) -> Result<()> {
            self.inner.recheck()
        }
        fn run(&self, verb: Verb, input: &[u8]) -> Result<(Vec<u8>, Execution)> {
            let bytes = self.inner.run(verb, input)?;
            assert_eq!(run(self.path, self.edit.clone())["state"], "committed");
            Ok(bytes)
        }
    }
    for op in ["search", "export"] {
        let tmp = tempfile::tempdir().unwrap();
        let base = run(tmp.path(), create(1, "R"));
        let late = Late {
            inner: Worker::default(),
            path: tmp.path(),
            edit: edit(2, &base["document"], "修订"),
        };
        let mut req = json!({"op":op,"reportId":"R","expectedRevision":6,"expectedSha256":base["document"]["report_sha256"]});
        if op == "export" {
            req["format"] = json!("html");
        } else {
            req["query"] = json!("原文");
        }
        let answer = dispatch(
            tmp.path(),
            &late,
            &Access::default(),
            serde_json::from_value(req).unwrap(),
        );
        assert_eq!(answer.err(), Some("stale"));
    }
}

#[test]
fn stale_install_and_corrupt_committed_content_cannot_be_read_as_success() {
    let tmp = tempfile::tempdir().unwrap();
    let first = run(tmp.path(), create(1, "R"));
    let worker = Worker::default();
    worker.stale.store(true, SeqCst);
    assert_eq!(
        call(tmp.path(), &worker, &Access::default(), query(1)).err(),
        Some("not_ready")
    );
    let digest = first["receipt"]["execution"]["outputSha256"]
        .as_str()
        .unwrap();
    let blob = tmp
        .path()
        .join("artifacts/blobs")
        .join(&digest[..2])
        .join(digest);
    std::fs::write(blob, b"damaged synthetic report").unwrap();
    for request in [query(1), json!({"op":"open","reportId":"R"})] {
        let healthy = Worker::default();
        assert_eq!(
            call(tmp.path(), &healthy, &Access::default(), request).err(),
            Some("storage")
        );
        assert_eq!(healthy.calls.load(SeqCst), 0);
    }
}

#[test]
fn import_revision_is_independent_from_a_bounded_receipt_history() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = run(root, create(1, "R"));
    let mut report = first.clone();
    for n in 2..=32 {
        report = run(root, edit(n, &report["document"], &format!("编辑 {n}")));
    }
    let opened = run(root, json!({"op":"open","reportId":"R"}));
    let history = opened["history"].as_array().unwrap();
    assert_eq!(history.len(), 30);
    assert_eq!(history[0]["revision"], 37);
    assert_eq!(history[29]["artifactRevision"], 3);
    assert!(
        history
            .iter()
            .all(|entry| entry.get("document").is_none() && entry.get("report").is_none())
    );
    assert_eq!(run(root, query(1)), first);
}

#[test]
fn concurrent_first_open_does_not_race_store_initialization() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("empty-library");
    let gate = Barrier::new(2);
    std::thread::scope(|scope| {
        let a = scope.spawn(|| {
            gate.wait();
            run(&root, create(31, "R"))
        });
        gate.wait();
        let b = run(&root, create(32, "S"));
        assert_eq!(a.join().unwrap()["state"], "committed");
        assert_eq!(b["state"], "committed");
    });
    assert_eq!(
        run(&root, json!({"op":"list"}))["reports"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn interrupted_creation_and_import_keep_a_bound_candidate_only_for_explicit_query() {
    let seed = tempfile::tempdir().unwrap();
    let first = run(seed.path(), create(1, "R"));
    for payload in [
        create(2, "R"),
        json!({"op":"create","commandId":id(2),"reportJson":first["document"].to_string()}),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let fault = Access {
            stop_after: Some(1),
            ..Access::default()
        };
        assert_eq!(
            call(root, &Worker::default(), &fault, payload).unwrap_err(),
            "expired"
        );
        assert_eq!(
            run(root, json!({"op":"list"})),
            json!({"reports":[],"drafts":[{"commandId":id(2),"state":"unknown","reportId":"R"}]})
        );
        let worker = Worker::default();
        let access = Access::default();
        let expected = json!({"state":"unknown","reportId":"R","commandId":id(2),
                "canRecover":true,"candidate":first["document"]});
        for _ in 0..2 {
            assert_eq!(
                call(root, &worker, &access, query(2)).unwrap().response,
                expected
            );
        }
        assert_eq!(worker.calls.load(SeqCst), 0);
        assert_eq!(access.published.load(SeqCst), 0);
        assert_eq!(
            call(root, &worker, &access, json!({"op":"open","reportId":"R"})).unwrap_err(),
            "not_found"
        );
        assert_eq!(
            call(root, &worker, &access, create(2, "S")).unwrap_err(),
            "id_reused"
        );
        // A human-reviewed proposal has its own number and still uses CAS.
        let saved = run(
            root,
            json!({"op":"create","commandId":id(3),"reportJson":expected["candidate"].to_string()}),
        );
        assert_eq!(saved["state"], "committed");
        assert_eq!(saved["document"], first["document"]);
        let old = run(root, query(2));
        assert_eq!(old["state"], "conflict");
        assert_eq!(old["candidate"], first["document"]);
        assert!(old.get("canRecover").is_none());
        assert!(
            run(root, json!({"op":"list"}))["drafts"][0]
                .get("candidate")
                .is_none()
        );
        assert_eq!(run(root, query(3)), saved);
    }
}

fn corrupt_blob(root: &Path, matches: impl Fn(&Value) -> bool) {
    for shard in fs::read_dir(root.join("artifacts/blobs")).unwrap() {
        for blob in fs::read_dir(shard.unwrap().path()).unwrap() {
            let path = blob.unwrap().path();
            let mut bytes = fs::read(&path).unwrap();
            if serde_json::from_slice::<Value>(&bytes).is_ok_and(|data| matches(&data)) {
                bytes[0] ^= 1;
                fs::write(path, bytes).unwrap();
                return;
            }
        }
    }
    panic!("missing test blob");
}

#[test]
fn damaged_candidate_is_neither_a_report_nor_a_recoverable_creation() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let worker = Worker::default();
    let access = Access {
        stop_after: Some(1),
        ..Access::default()
    };
    assert_eq!(
        call(root, &worker, &access, create(1, "R")).unwrap_err(),
        "expired"
    );
    corrupt_blob(root, |v| v["report"]["report_id"] == "R");
    assert_eq!(
        call(root, &worker, &Access::default(), query(1)).unwrap_err(),
        "storage"
    );
    assert_eq!(
        run(root, json!({"op":"list"})),
        json!({"reports":[],"drafts":[{"commandId":id(1),"state":"unknown","reportId":"R"}]})
    );
    assert_eq!(worker.calls.load(SeqCst), 1);
}

#[test]
fn a_bad_old_receipt_or_one_unreadable_report_does_not_hide_intact_reports() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = run(root, create(1, "R"));
    let second = run(root, edit(2, &first["document"], "修订后"));
    let intact = run(root, create(3, "S"));
    run(root, create(4, "T"));
    corrupt_blob(root, |v| v["commandId"] == id(1));
    let current = run(root, json!({"op":"open","reportId":"R"}));
    assert_eq!(current["historyIncomplete"], true);
    assert_eq!(current["history"], json!([second["receipt"]]));
    assert_eq!(current["document"], second["document"]);
    let partial = run(root, json!({"op":"list"}));
    assert_eq!(partial["unreadable"], 1);
    assert_eq!(partial["reports"].as_array().unwrap().len(), 3);
    corrupt_blob(root, |v| v["commandId"] == id(4));
    corrupt_blob(root, |v| {
        v["report"]["report_id"] == "R" && v["report"]["revision"] == 7
    });
    let page = run(root, json!({"op":"list"}));
    // Unreadable counts withheld entries: two commands and two reports.
    assert_eq!(page["unreadable"], 4);
    assert_eq!(page["reports"].as_array().unwrap().len(), 1);
    assert_eq!(page["reports"][0]["reportId"], "S");
    assert_eq!(run(root, query(3)), intact);
    for request in [
        query(1),
        query(2),
        query(4),
        json!({"op":"open","reportId":"R"}),
        json!({"op":"open","reportId":"T"}),
    ] {
        assert_eq!(
            call(root, &Worker::default(), &Access::default(), request).unwrap_err(),
            "storage"
        );
    }
}

#[test]
fn existing_library_never_reinitializes_missing_empty_or_redirected_metadata() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = run(root, create(1, "R"));
    let db = root.join("metadata.db");
    let saved = root.join("intact");
    fs::rename(&db, &saved).unwrap();
    let refuse = || {
        for req in [json!({"op":"list"}), query(1), create(2, "S")] {
            let worker = Worker::default();
            assert_eq!(
                call(root, &worker, &Access::default(), req).unwrap_err(),
                "storage"
            );
            assert_eq!(worker.calls.load(SeqCst), 0);
        }
    };
    refuse();
    assert!(!db.exists());
    fs::write(&db, []).unwrap();
    refuse();
    assert_eq!(fs::metadata(&db).unwrap().len(), 0);
    fs::remove_file(&db).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&saved, &db).unwrap();
        refuse();
        fs::remove_file(&db).unwrap();
        fs::hard_link(&saved, &db).unwrap();
        refuse();
        fs::remove_file(&db).unwrap();
    }
    fs::rename(saved, &db).unwrap();
    assert_eq!(run(root, query(1)), first);
}

#[test]
fn list_uses_exclusive_scanned_id_cursors_across_pages() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let names: std::collections::BTreeSet<_> = (1..=50)
        .map(|n| {
            let name = format!("R-{n}");
            run(root, create(n, &name));
            name
        })
        .collect();
    let mut page = run(root, json!({"op":"list"}));
    let mut seen = std::collections::BTreeSet::new();
    let mut cursor = String::new();
    loop {
        assert!(page.get("unreadable").is_none());
        for summary in page["reports"].as_array().unwrap() {
            assert!(seen.insert(summary["reportId"].as_str().unwrap().to_owned()));
        }
        let Some(next) = page["nextCursor"].as_str() else {
            break;
        };
        assert!(next > cursor.as_str());
        assert_eq!(hex::decode(next).unwrap().len(), 16);
        cursor = next.to_owned();
        page = run(root, json!({"op":"list","after":cursor}));
    }
    assert!(!cursor.is_empty());
    assert_eq!(seen, names);
    for invalid in ["abc".to_owned(), "A".repeat(32), "z".repeat(32)] {
        assert_eq!(
            call(
                root,
                &Worker::default(),
                &Access::default(),
                json!({"op":"list","after":invalid})
            )
            .unwrap_err(),
            "invalid_input"
        );
    }
}

#[cfg(unix)]
#[test]
fn redirected_report_bytes_are_withheld_without_hiding_siblings() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = run(root, create(1, "R"));
    let intact = run(root, create(2, "S"));
    let digest = first["receipt"]["execution"]["outputSha256"]
        .as_str()
        .unwrap();
    let blob = root.join("artifacts/blobs").join(&digest[..2]).join(digest);
    let elsewhere = root.join("redirect");
    fs::rename(&blob, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &blob).unwrap();
    assert_eq!(
        call(root, &Worker::default(), &Access::default(), query(1)).unwrap_err(),
        "storage"
    );
    let page = run(root, json!({"op":"list"}));
    assert_eq!(page["unreadable"], 1);
    assert_eq!(page["reports"].as_array().unwrap().len(), 1);
    assert_eq!(run(root, query(2)), intact);
}

#[test]
fn hidden_page_still_advances_and_grant_failure_is_not_partial_success() {
    use nlos_artifact::{
        ArtifactStore, ContentDigest, CreateArtifactSpec, ProvenanceSourceTriple,
        PutRevisionRequest,
    };
    use nlos_types::{ApplicationId, ArtifactId, IdempotencyKey};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    // Put one page of owner-scoped hidden entries before any visible heads.
    // They need no parseable report content to advance the scanned cursor.
    llmos_survey_host::documents::initialize_empty(root).unwrap();
    let store = ArtifactStore::open(root).unwrap();
    for n in 1..=128_u128 {
        let artifact_id = ArtifactId::from_bytes(n.to_be_bytes());
        store
            .create_artifact(CreateArtifactSpec {
                artifact_id,
                idempotency_key: IdempotencyKey::from_bytes(n.to_be_bytes()),
                application_id: Some(ApplicationId::from_bytes(8_u128.to_be_bytes())),
                owner: Some("local-account".into()),
                content_type: "application/vnd.llmos.survey.candidate-v1+json".into(),
                created_at_ms: 1,
            })
            .unwrap();
        store
            .put_revision(PutRevisionRequest {
                artifact_id,
                expected_head_revision: 0,
                bytes: b"hidden",
                created_at_ms: 1,
                provenance: ProvenanceSourceTriple {
                    source_a: n.to_be_bytes(),
                    source_b: 8_u128.to_be_bytes(),
                    source_digest: ContentDigest::of_bytes(b"hidden"),
                },
            })
            .unwrap();
    }
    drop(store);
    run(root, create(1, "R"));
    let page = run(root, json!({"op":"list"}));
    assert_eq!(page, json!({"reports":[],"drafts":[],"nextCursor":id(128)}));
    assert_eq!(
        run(root, json!({"op":"list","after":page["nextCursor"]}))["reports"][0]["reportId"],
        "R"
    );

    struct Expires(AtomicUsize);
    impl Grant for Expires {
        fn check(&self) -> Result<()> {
            if self.0.fetch_add(1, SeqCst) >= 24 {
                Err("expired")
            } else {
                Ok(())
            }
        }
        fn publish<T>(&self, _: impl FnOnce() -> Result<T>) -> Result<T> {
            panic!("list must not publish")
        }
    }
    let req = serde_json::from_value(json!({"op":"list"})).unwrap();
    assert_eq!(
        dispatch(root, &Worker::default(), &Expires(AtomicUsize::new(0)), req).unwrap_err(),
        "expired"
    );
}

fn db_bytes(root: &Path) -> Vec<u8> {
    assert!(!root.join("metadata.db-wal").exists());
    fs::read(root.join("metadata.db")).unwrap()
}

fn overwrite_db(root: &Path, snapshot: &[u8]) {
    let file = root.join("metadata.db");
    #[cfg(unix)]
    let before = std::os::unix::fs::MetadataExt::ino(&file.metadata().unwrap());
    fs::write(&file, snapshot).unwrap();
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::fs::MetadataExt::ino(&file.metadata().unwrap()),
        before
    );
}

fn witness_refuses(root: &Path, request: Value) {
    let worker = Worker::default();
    assert_eq!(
        call(root, &worker, &Access::default(), request).unwrap_err(),
        "storage"
    );
    assert_eq!(worker.calls.load(SeqCst), 0);
}

#[test]
fn witness_refuses_valid_empty_and_earlier_nonempty_metadata_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    run(root, json!({"op":"list"}));
    let empty = db_bytes(root);
    let created = run(root, create(1, "R"));
    let previous = db_bytes(root);
    let saved = run(root, edit(2, &created["document"], "真实修订"));
    let current = db_bytes(root);
    for old in [&empty, &previous] {
        overwrite_db(root, old);
        for request in [
            json!({"op":"list"}),
            json!({"op":"open","reportId":"R"}),
            query(2),
            create(1, "Other"),
            edit(2, &created["document"], "另一份修订"),
        ] {
            witness_refuses(root, request);
        }
        overwrite_db(root, &current);
        assert_eq!(run(root, query(2)), saved);
    }
}

#[test]
fn witness_binds_proof_and_content_not_just_revision_numbers() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    for (dir, note) in [(&a, "甲"), (&b, "乙")] {
        let base = run(dir.path(), create(1, "R"));
        run(dir.path(), edit(2, &base["document"], note));
    }
    overwrite_db(a.path(), &db_bytes(b.path()));
    witness_refuses(a.path(), json!({"op":"list"}));
}

#[test]
fn witness_is_mandatory_private_fixed_size_and_fails_closed_on_damage() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let file = root.join("publication-v1");
    run(root, json!({"op":"list"}));
    let length = fs::metadata(&file).unwrap().len();
    assert!(length <= 256);
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::fs::MetadataExt::mode(&file.metadata().unwrap()) & 0o077,
        0
    );
    let saved = run(root, create(1, "R"));
    let good = fs::read(&file).unwrap();
    assert_eq!(good.len() as u64, length);
    fs::remove_file(&file).unwrap();
    witness_refuses(root, query(1));
    assert!(!file.exists());
    fs::write(&file, &good[..good.len() - 1]).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    }
    witness_refuses(root, query(1));
    let mut bad = good.clone();
    bad[12] ^= 1;
    fs::write(&file, bad).unwrap();
    witness_refuses(root, query(1));
    fs::write(&file, good).unwrap();
    assert_eq!(run(root, query(1)), saved);
}

#[test]
fn witness_keeps_reservations_conflicts_and_dismissals_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let base = run(root, create(1, "R"));
    let original = db_bytes(root);
    let interrupted = Access {
        stop_after: Some(1),
        ..Default::default()
    };
    assert_eq!(
        call(
            root,
            &Worker::default(),
            &interrupted,
            edit(2, &base["document"], "中断")
        )
        .unwrap_err(),
        "expired"
    );
    let reserved = db_bytes(root);
    assert_eq!(run(root, query(2))["canRecover"], true);
    overwrite_db(root, &original);
    witness_refuses(root, query(2));
    overwrite_db(root, &reserved);
    let winner = run(root, edit(3, &base["document"], "成功"));
    let committed = db_bytes(root);
    assert_eq!(
        run(root, edit(4, &base["document"], "冲突"))["state"],
        "conflict"
    );
    let conflict = db_bytes(root);
    overwrite_db(root, &committed);
    witness_refuses(root, query(4));
    overwrite_db(root, &conflict);
    run(root, json!({"op":"dismiss","commandId":id(4)}));
    let dismissed = db_bytes(root);
    overwrite_db(root, &conflict);
    witness_refuses(root, json!({"op":"list"}));
    overwrite_db(root, &dismissed);
    assert_eq!(run(root, query(3)), winner);
}

#[test]
fn witness_confirms_an_interrupted_publication_before_acknowledging_it() {
    use nlos_artifact::{ArtifactStore, PutRevisionRequest};
    use nlos_types::ApplicationId;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let file = root.join("publication-v1");
    let base = run(root, create(1, "R"));
    let mut request = edit(2, &base["document"], "已查证的修订");
    let interrupted = Access {
        stop_after: Some(1),
        ..Default::default()
    };
    let worker = Worker::default();
    assert_eq!(
        call(root, &worker, &interrupted, request.clone()).unwrap_err(),
        "expired"
    );
    let reserved = db_bytes(root);
    let before = fs::read(&file).unwrap();
    assert_eq!(run(root, query(2))["state"], "unknown");
    assert_eq!(fs::read(&file).unwrap(), before);

    // Commit only the ArtifactStore CAS. This leaves the exact durable state
    // of a successful DB write followed by a failed publication-file update.
    {
        let db = ArtifactStore::open(root).unwrap();
        let app = ApplicationId::from_bytes(8_u128.to_be_bytes());
        let rows = db
            .list_owned_artifacts(app, "local-account", None, 16, 42000)
            .unwrap();
        let report = rows
            .iter()
            .find(|row| row.content_type.contains("document-v1"))
            .unwrap();
        let provenance = rows
            .iter()
            .filter(|row| row.content_type.contains("command-v1"))
            .map(|row| {
                db.inspect_provenance(row.artifact_id, 1)
                    .unwrap()
                    .source_triple
            })
            .find(|value| value.source_a == 2_u128.to_be_bytes())
            .unwrap();
        request["document"] = base["document"].clone();
        let (bytes, _) = worker
            .run(Verb::Edit, &serde_json::to_vec(&request).unwrap())
            .unwrap();
        db.put_revision(PutRevisionRequest {
            artifact_id: report.artifact_id,
            expected_head_revision: 1,
            bytes: &bytes,
            created_at_ms: 42000,
            provenance,
        })
        .unwrap();
    }
    let worker = Worker::default();
    let blocked = Access {
        stop_after: Some(0),
        ..Default::default()
    };
    assert_eq!(
        call(root, &worker, &blocked, query(2)).unwrap_err(),
        "expired"
    );
    assert_eq!(fs::read(&file).unwrap(), before);
    let access = Access::default();
    let saved = call(root, &worker, &access, query(2)).unwrap().response;
    assert_eq!(saved["state"], "committed");
    assert_eq!(saved["document"]["report"]["revision"], 7);
    let confirmed = fs::read(&file).unwrap();
    assert_ne!(confirmed, before);
    assert_eq!(
        call(root, &worker, &access, query(1)).unwrap().response,
        base
    );
    assert_eq!(access.published.load(SeqCst), 1);
    assert_eq!(worker.calls.load(SeqCst), 0);
    assert_eq!(fs::read(&file).unwrap(), confirmed);
    overwrite_db(root, &reserved);
    witness_refuses(root, query(2));
    witness_refuses(root, edit(3, &base["document"], "旧基线"));
}

#[test]
fn witness_is_rechecked_after_worker_execution_before_any_reservation() {
    struct DuringExecution<'a>(&'a Path, Worker);
    impl Runner for DuringExecution<'_> {
        fn identity(&self) -> &Identity {
            self.1.identity()
        }
        fn recheck(&self) -> Result<()> {
            self.1.recheck()
        }
        fn run(&self, verb: Verb, input: &[u8]) -> Result<(Vec<u8>, Execution)> {
            let result = self.1.run(verb, input)?;
            fs::rename(self.0.join("publication-v1"), self.0.join("saved")).unwrap();
            Ok(result)
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let runner = DuringExecution(root, Worker::default());
    let access = Access::default();
    let request = serde_json::from_value(create(1, "R")).unwrap();
    assert_eq!(
        dispatch(root, &runner, &access, request).unwrap_err(),
        "storage"
    );
    assert_eq!(access.published.load(SeqCst), 0);
    fs::rename(root.join("saved"), root.join("publication-v1")).unwrap();
    assert_eq!(
        call(root, &Worker::default(), &access, query(1)).unwrap_err(),
        "not_found"
    );
    assert_eq!(run(root, create(1, "R"))["state"], "committed");
}
