//! Installed-batch acceptance. Only the test executable simulates a local
//! confirmation. Both .app trees are temporary, already verified ZIP extracts.
//! No test command, authorization shortcut or input override ships in the UI.
use super::*;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;
use tempfile::TempDir;

const APP: &str = "NLOS 巡检.app";
const CASE: &str = "LLMOS_TEST_SURVEY_MATRIX";

fn new_id() -> String {
    hex::encode(&random().unwrap()[..16])
}

struct Client {
    host: Host,
    session: String,
}

impl Client {
    fn start(paths: &Paths, pin: &str) -> Self {
        let host = Host::open(paths.clone(), pin).unwrap();
        host.lock().unwrap().focus(true);
        assert_eq!(
            send(&host, json!({"op":"status"})).unwrap()["authorized"],
            false
        );
        let session = consent(&host);
        Self { host, session }
    }

    fn invoke(&self, mut call: Value) -> Result<Value> {
        call["session"] = json!(self.session);
        send(&self.host, call)
    }

    fn get(&self, call: Value) -> Value {
        self.invoke(call).unwrap()
    }
}

fn profile(root: &Path) -> Paths {
    Paths {
        home: root.to_owned(),
        data: root.join("Library/Application Support").join(ID),
        downloads: root.join("Downloads"),
        resources: root
            .join("Applications")
            .join(APP)
            .join("Contents/Resources"),
    }
}

fn copy_batch(root: &TempDir, stage: &Path, label: &str) -> String {
    let source = stage.join(label).join(APP);
    let destination = root.path().join("Applications").join(APP);
    assert!(!destination.exists());
    assert!(
        Command::new("/usr/bin/ditto")
            .args([&source, &destination])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict", "--deep"])
            .arg(&destination)
            .status()
            .unwrap()
            .success()
    );
    let pin = fs::read_to_string(stage.join(label).join("pin")).unwrap();
    assert!(
        fs::read(destination.join("Contents/MacOS/llmos-desktop"))
            .unwrap()
            .windows(pin.len())
            .any(|w| w == pin.as_bytes())
    );
    pin
}

// The child withholds the response and parks after the authoritative write.
// Its parent kills the entire client, not the subprocess doing the signing.
#[test]
#[ignore = "child process of the two-batch installation test"]
fn disconnect_child() {
    let home = std::env::current_dir().unwrap();
    let request = fs::read(home.join("synthetic-request.json")).unwrap();
    let pin = std::env::var("TEST_CHILD_PIN").unwrap();
    let client = Client::start(&profile(&home), &pin);
    let result = client.get(serde_json::from_slice(&request).unwrap());
    assert_eq!(result["state"], "committed");
    fs::File::create_new(home.join("reply-withheld")).unwrap();
    std::thread::sleep(Duration::from_secs(60));
    panic!("parent did not disconnect the test client");
}

fn interrupted_create(root: &TempDir, pin: &str, text: &str) -> String {
    use std::os::unix::process::ExitStatusExt;
    let home = root.path();
    let id = new_id();
    let request = json!({"op":"create","reportJson":text,"commandId":id});
    fs::write(home.join("synthetic-request.json"), request.to_string()).unwrap();
    let mut process = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "survey::tests::install_test::disconnect_child",
            "--ignored",
            "--nocapture",
        ])
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("PATH", "/usr/bin:/bin")
        .env("TMPDIR", home)
        .env("TEST_CHILD_PIN", pin)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(45);
    while !home.join("reply-withheld").exists() {
        assert!(
            process.try_wait().unwrap().is_none(),
            "child exited before the write"
        );
        if Instant::now() > deadline {
            let _ = process.kill();
            let _ = process.wait();
            panic!("child did not finish the installed write");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    process.kill().unwrap();
    assert_eq!(process.wait().unwrap().signal(), Some(9));
    id
}

fn check_receipt(write: &Value, pin: &str, text: &str) {
    let receipt = &write["receipt"];
    let exec = &receipt["execution"];
    let input: Value = serde_json::from_str(text).unwrap();
    assert_eq!(write["state"], "committed");
    assert_eq!(write["document"]["report"], input);
    assert_eq!(exec["verb"], "create");
    assert_eq!(
        exec["inputSha256"],
        hex::encode(sha256_bytes(text.as_bytes()))
    );
    assert!(exec["pid"].as_u64().unwrap() > 0);
    assert_ne!(exec["pid"].as_u64().unwrap(), u64::from(std::process::id()));
    let (digest, publisher) = pin.split_once(':').unwrap();
    assert_eq!(receipt["identity"]["packageSha256"], digest);
    assert_eq!(receipt["identity"]["publisherKey"], publisher);
    assert_eq!(write["document"]["report_sha256"], receipt["sha256"]);
}

fn race(paths: &Paths, pin: &str, client: &Client, base: &Value) -> (Value, Value) {
    let peer = Client::start(paths, pin);
    let report = &base["report"];
    let row = &report["records"][0];
    let barrier = std::sync::Barrier::new(2);
    let submit = |who: &Client, note: &str| {
        let request = json!({"op":"edit","reportId":report["report_id"],"commandId":new_id(),
            "expectedRevision":report["revision"],"expectedSha256":base["report_sha256"],
            "route":row["route"],"checkpoint":row["checkpoint"],"status":"issue","note":note});
        barrier.wait();
        who.get(request)
    };
    let (a, b) = std::thread::scope(|s| {
        let other = s.spawn(|| submit(&peer, "交接甲已复核"));
        (submit(client, "交接乙已复核"), other.join().unwrap())
    });
    let (won, lost) = if a["state"] == "committed" {
        (a, b)
    } else {
        (b, a)
    };
    assert_eq!(won["state"], "committed");
    assert_eq!(lost["state"], "conflict");
    assert_eq!(
        won["document"]["report"]["revision"],
        report["revision"].as_u64().unwrap() + 1
    );
    let saved = &won["document"]["report"]["records"][0];
    assert_eq!(row["photo"], saved["photo"]);
    assert_ne!(lost["edit"]["note"], saved["note"]);
    (won, lost)
}

fn backup(client: &Client, paths: &Paths, doc: &Value) -> String {
    let report = &doc["report"];
    let row = &report["records"][0];
    let mut request = json!({"op":"search","reportId":report["report_id"],
        "expectedRevision":report["revision"],"expectedSha256":doc["report_sha256"],"query":row["note"]});
    let found = client.get(request.clone());
    assert!(
        found["matches"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["photo_id"] == row["photo"]["id"] && m["note"] == row["note"])
    );
    request.as_object_mut().unwrap().remove("query");
    request["op"] = json!("export");
    let mut output = String::new();
    for kind in ["html", "json"] {
        request["format"] = json!(kind);
        let name = client.get(request.clone());
        let file = name["fileName"].as_str().unwrap();
        assert_eq!(Path::new(file).components().count(), 1);
        let text = fs::read_to_string(paths.downloads.join(file)).unwrap();
        assert!(text.contains(row["photo"]["png_base64"].as_str().unwrap()));
        if kind == "json" {
            assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), *doc);
            output = text;
        } else {
            assert!(text.contains(report["report_id"].as_str().unwrap()));
            assert!(text.contains(row["note"].as_str().unwrap()));
        }
    }
    client.get(json!({"op":"revoke"}));
    for op in ["search", "export"] {
        request["op"] = json!(op);
        if op == "search" {
            request.as_object_mut().unwrap().remove("format");
            request["query"] = json!("复核");
        } else {
            request.as_object_mut().unwrap().remove("query");
            request["format"] = json!("html");
        }
        assert_eq!(client.invoke(request.clone()), Err("unauthorized"));
    }
    output
}

#[test]
#[ignore = "two trusted macOS trial batches, supplied by check-survey-install.py"]
fn install_replace_rollback_and_restore() {
    let stage = PathBuf::from(std::env::var_os(CASE).unwrap());
    let root = tempfile::tempdir().unwrap();
    let p = profile(root.path());
    fs::create_dir(&p.downloads).unwrap();
    let app = root.path().join("Applications").join(APP);
    let first = copy_batch(&root, &stage, "A");
    let text = fs::read_to_string(stage.join("A.json")).unwrap();
    let input = fs::read_to_string(stage.join("B.json")).unwrap();
    let old_id = interrupted_create(&root, &first, &text);
    let started = Instant::now();
    let old = Client::start(&p, &first);
    let created = old.get(json!({"op":"query","commandId":old_id}));
    let elapsed = started.elapsed().as_millis();
    check_receipt(&created, &first, &text);
    let (won, lost) = race(&p, &first, &old, &created["document"]);
    let doc = &won["document"];
    let lookup = json!({"op":"open","reportId":created["reportId"]});
    let copy = backup(&old, &p, doc);
    assert_eq!(fs::read_dir(&p.downloads).unwrap().count(), 2);
    drop(old);

    // Remove only the application. Files in the account and Downloads stay put.
    fs::rename(&app, root.path().join("previous.app")).unwrap();
    let second = copy_batch(&root, &stage, "B");
    assert_ne!(first, second);
    assert!(Host::open(p.clone(), &first).is_err());
    let newer = Client::start(&p, &second);
    let joined = newer.get(lookup.clone());
    assert_eq!(joined["document"], *doc);
    assert_eq!(joined["receipt"], won["receipt"]);
    let draft = newer.get(json!({"op":"query","commandId":lost["commandId"]}));
    assert_eq!(draft["state"], "conflict");
    assert_eq!(draft["edit"], lost["edit"]);
    let added = newer.get(json!({"op":"create","commandId":new_id(),"reportJson":input}));
    check_receipt(&added, &second, &input);
    assert_ne!(added["reportId"], created["reportId"]);
    assert_ne!(
        added["receipt"]["identity"]["installationId"],
        created["receipt"]["identity"]["installationId"]
    );
    assert_eq!(
        added["receipt"]["identity"]["applicationId"],
        created["receipt"]["identity"]["applicationId"]
    );
    let second_doc = &added["document"];
    let record = &second_doc["report"]["records"][0];
    let update=newer.get(json!({"op":"edit","reportId":added["reportId"],"commandId":new_id(),
        "expectedRevision":second_doc["report"]["revision"],"expectedSha256":second_doc["report_sha256"],
        "route":record["route"],"checkpoint":record["checkpoint"],"status":"ok","note":"另一批次已复核"}));
    assert_eq!(update["state"], "committed");
    assert_eq!(
        update["document"]["report"]["records"][0]["photo"],
        record["photo"]
    );
    backup(&newer, &p, &update["document"]);
    assert_eq!(fs::read_dir(&p.downloads).unwrap().count(), 4);
    drop(newer);

    // Reinstall A from the verified ZIP tree, with no rebuild of its worker.
    fs::rename(&app, root.path().join("newer.app")).unwrap();
    assert_eq!(copy_batch(&root, &stage, "A"), first);
    let back = Client::start(&p, &first);
    assert_eq!(back.get(lookup.clone())["document"], *doc);
    let after = back.get(json!({"op":"open","reportId":added["reportId"]}));
    assert_eq!(after["document"], update["document"]);
    assert_eq!(after["receipt"], update["receipt"]);
    assert_eq!(back.get(json!({"op":"query","commandId":old_id})), created);

    let fresh = tempfile::tempdir().unwrap();
    let mut other = profile(fresh.path());
    other.resources = p.resources.clone();
    fs::create_dir(&other.downloads).unwrap();
    let recovery = Client::start(&other, &first);
    assert!(
        recovery.get(json!({"op":"list"}))["reports"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let restored = recovery.get(json!({"op":"create","commandId":new_id(),"reportJson":copy}));
    assert_eq!(restored["document"], *doc);
    assert_eq!(restored["receipt"]["artifactRevision"], 1);
    assert_ne!(restored["commandId"], won["commandId"]);
    let binary = app.join("Contents/MacOS/field-survey-app");
    fs::rename(&binary, root.path().join("unavailable-worker")).unwrap();
    assert_eq!(back.invoke(lookup), Err(UNAVAILABLE));
    assert!(Host::open(p, &first).is_err());
    println!(
        "SURVEY_RESULT {}",
        json!({
            "mode":"installed-workers-with-test-consent","signal":9,"reopenAndConsentMs":elapsed,
            "created":[created["receipt"],added["receipt"]],"edited":[won["receipt"],update["receipt"]],
            "recoveredDigest":restored["receipt"]["sha256"],"downloads":4,
            "losingEditRecovered":true,"missingEntryRefused":true,"rollbackReadBoth":true
        })
    );
}
