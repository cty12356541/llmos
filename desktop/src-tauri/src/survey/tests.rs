use super::*;

#[test]
fn export_names_accept_only_report_numbers_business_revisions_and_known_formats() {
    use profile::export_name;
    for id in ["", "../other", "a/b", "a.b", "A\n", "中文", &"A".repeat(65)] {
        assert_eq!(export_name(id, 1, "html"), Err("export_failed"));
    }
    for revision in [0, 1 << 53, u64::MAX] {
        assert_eq!(export_name("A", revision, "json"), Err("export_failed"));
    }
    for suffix in ["", ".json", "JSON", "txt", "html/other"] {
        assert_eq!(export_name("A", 1, suffix), Err("export_failed"));
    }
    let id = "A_9-".repeat(16);
    let version = (1 << 53) - 1;
    let name = export_name(&id, version, "json").unwrap();
    assert!(name.starts_with(&format!("NLOS-{id}-v{version}-")));
    assert!(name.ends_with(".json"));
}

#[test]
fn main_local_document_is_the_only_authority_origin() {
    let good = tauri::Url::parse("tauri://localhost/survey.html").unwrap();
    assert!(local("main", &good));
    assert!(!local("other", &good));
    for url in [
        "tauri://localhost",
        "https://localhost/survey.html",
        "tauri://localhost/index.html",
        "tauri://other/survey.html",
        "tauri://localhost/survey.html?reload",
        "tauri://localhost/survey.html#x",
        "http://localhost:1420/survey.html",
        "tauri://guest@localhost/survey.html",
    ] {
        assert!(!local("main", &tauri::Url::parse(url).unwrap()));
    }
}

#[test]
fn no_paths_auth_facts_or_clocks_in_request() {
    for value in [
        json!({"op":"prepare","principal":"x"}),
        json!({"op":"status","pin":"fake"}),
        json!({"op":"decide","challenge":"abc","allow":true,"source":"pointer","nowMs":400}),
        json!({"op":"list","session":"a".repeat(64),"applicationId":"forged"}),
        json!({"op":"showExport","session":"a".repeat(64),"path":"file"}),
        json!({"op":"open","reportId":"ok","path":"file","session":"a".repeat(64)}),
        json!({"op":"revoke"}),
    ] {
        assert!(Call::parse(value).is_err());
    }
}

use crate::session::{DesktopSessionManager, UserProfile, WorkstationLocale, WorkstationTheme};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP41CcGAAQMAZcDFWkbAAAAAElFTkSuQmCC";

#[test]
fn digest_has_a_size_limit_and_requires_a_png_signature() {
    assert_eq!(
        digest_png(PNG).unwrap()["sha256"],
        "3b2648c6d98d5c2f541c68e01cbc2648b4e52c1c1680f9a423faf9a020691586"
    );
    assert_eq!(digest_png("bm90IGEgcG5n"), Err(INVALID));
    assert_eq!(digest_png(&"x".repeat(400_000)), Err(INVALID));
}

fn new_gate() -> Gate {
    let user = UserProfile::with_isolated_scopes(
        [42; 16],
        "测试用户",
        "本机标识",
        WorkstationLocale::ZhCn,
        WorkstationTheme::System,
    )
    .unwrap();
    let desktop = DesktopSessionManager::new_active(user, [60; 16], "测试区").unwrap();
    let mut gate = Gate::new(desktop);
    gate.focus(true);
    gate
}

fn challenge(gate: &mut Gate) -> String {
    let identity = llmos_survey_host::Identity {
        publisher_key: "ac".repeat(32),
        package_sha256: "ab".repeat(32),
        executable_sha256: "ba".repeat(32),
        application_id: "11".repeat(16),
        installation_id: "12".repeat(16),
        generation: 1,
        principal: "f4".repeat(16),
    };
    let prepared = gate
        .prepare(&identity, &"bb".repeat(32), json!(identity))
        .unwrap();
    assert_eq!(prepared["armMs"], 350);
    assert_eq!(prepared["seal"], "本机标识");
    prepared["challenge"].as_str().unwrap().to_owned()
}

#[test]
fn expiry_denial_and_replacement_consume_the_challenge() {
    let mut gate = new_gate();
    let first = challenge(&mut gate);
    let new = challenge(&mut gate);
    assert_ne!(first, new);
    assert_eq!(
        gate.decide(first, false, None, Moment::now(), Value::Null),
        Err("denied")
    );
    let denied = gate
        .decide(new.clone(), false, None, Moment::now(), Value::Null)
        .unwrap();
    assert_eq!(denied["authorized"], false);
    assert!(denied.get("session").is_none());
    assert_eq!(
        gate.decide(
            new,
            true,
            Some(Source::Keyboard),
            Moment::now(),
            Value::Null
        ),
        Err("denied")
    );
    let late = challenge(&mut gate);
    gate.expire();
    assert_eq!(
        gate.decide(
            late,
            true,
            Some(Source::Pointer),
            Moment::now(),
            Value::Null
        ),
        Err("expired")
    );
}

#[test]
fn early_queued_click_automation_and_refocus_cannot_arm() {
    let mut gate = new_gate();
    let id = challenge(&mut gate);
    let early = Moment::now();
    std::thread::sleep(Duration::from_millis(380));
    let attempt =
        |gate: &mut Gate, source, when| gate.decide(id.clone(), true, source, when, Value::Null);
    assert_eq!(
        attempt(&mut gate, Some(Source::Pointer), early),
        Err("not_ready")
    );
    assert_eq!(
        attempt(&mut gate, Some(Source::Automation), Moment::now()),
        Err("denied")
    );
    assert_eq!(attempt(&mut gate, None, Moment::now()), Err("denied"));
    gate.focus(false);
    assert_eq!(
        attempt(&mut gate, Some(Source::Keyboard), Moment::now()),
        Err("not_ready")
    );
    gate.focus(true);
    assert_eq!(
        attempt(&mut gate, Some(Source::Keyboard), Moment::now()),
        Err("not_ready")
    );
    assert_eq!(gate.status(Value::Null)["authorized"], false);
    std::thread::sleep(Duration::from_millis(380));
    let allowed = attempt(&mut gate, Some(Source::Keyboard), Moment::now()).unwrap();
    let token = allowed["session"].as_str().unwrap();
    assert!(gate.check(token).is_ok());
    let page = gate.page;
    gate.navigate(false);
    assert!(gate.page(page).is_err());
    assert_eq!(gate.check(token), Err("unauthorized"));
    gate.navigate(true);
    assert!(gate.page(gate.page).is_err());
}

fn paths(dir: &tempfile::TempDir, resources: PathBuf) -> Paths {
    let home = dir.path().to_owned();
    let downloads = home.join("Downloads");
    fs::create_dir_all(&downloads).unwrap();
    Paths {
        data: home.join(ID),
        home,
        downloads,
        resources,
    }
}

#[cfg(unix)]
#[test]
fn preexisting_links_to_another_profile_are_refused() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(&dir, dir.path().to_owned());
    symlink(&paths.downloads, &paths.data).unwrap();
    let pin = format!("{}:{}", "f".repeat(64), "a".repeat(64));
    assert!(matches!(Host::open(paths.clone(), &pin), Err("storage")));
    assert_eq!(fs::read_dir(&paths.downloads).unwrap().count(), 0);
}

fn send(host: &Host, request: Value) -> Result<Value> {
    let page = host.lock()?.page;
    host.request(Call::parse(request)?, page, Moment::now())
}

fn consent(host: &Host) -> String {
    let pending = send(host, json!({"op":"prepare"})).unwrap();
    assert_eq!(
        pending["identity"]["manifestDigest"],
        host.worker.manifest_digest_hex()
    );
    std::thread::sleep(Duration::from_millis(380));
    let access = send(
        host,
        json!({"op":"decide","challenge":pending["challenge"],"allow":true,"source":"keyboard"}),
    )
    .unwrap();
    assert_eq!(access["authorized"], true);
    access["session"].as_str().unwrap().to_owned()
}

#[test]
#[ignore = "supply LLMOS_TEST_SURVEY_RESOURCES and LLMOS_TEST_SURVEY_PIN from a sealed installation"]
fn installed_survey_consent_reports_and_revoke() {
    let dir = tempfile::tempdir().unwrap();
    let mut paths = paths(
        &dir,
        PathBuf::from(std::env::var_os("LLMOS_TEST_SURVEY_RESOURCES").unwrap()),
    );
    paths.data = dir.path().join("Library/Application Support").join(ID);
    let pin = std::env::var("LLMOS_TEST_SURVEY_PIN").unwrap();
    let (host, peer) = std::thread::scope(|scope| {
        let other = scope.spawn(|| Host::open(paths.clone(), &pin).unwrap());
        (
            Host::open(paths.clone(), &pin).unwrap(),
            other.join().unwrap(),
        )
    });
    host.lock().unwrap().focus(true);
    peer.lock().unwrap().focus(true);
    let status = send(&host, json!({"op":"status"})).unwrap();
    assert_eq!(status["authorized"], false);
    let a = send(&host, json!({"op":"prepare"})).unwrap();
    let b = send(&peer, json!({"op":"prepare"})).unwrap();
    assert_eq!(a["seal"], b["seal"]);
    assert_ne!(a["challenge"], b["challenge"]);
    let denied = send(
        &host,
        json!({"op":"decide","challenge":a["challenge"],"allow":false}),
    )
    .unwrap();
    assert_eq!(denied["authorized"], false);
    assert_eq!(
        send(&host, json!({"op":"list","session":"a".repeat(64)})),
        Err("unauthorized")
    );
    assert!(!paths.data.join("reports").exists());
    let token = consent(&host);
    assert_eq!(
        send(&peer, json!({"op":"list","session":token})),
        Err("unauthorized")
    );
    let digest = send(
        &host,
        json!({"op":"digestPng","session":token,"pngBase64":PNG}),
    )
    .unwrap();
    let report_id = format!("Plant_7-{}", hex::encode(&random().unwrap()[..10]));
    let command = hex::encode(&random().unwrap()[..16]);
    let input = json!({"version":1,"report_id":report_id,"revision":7,
        "records":[{"route":"北区","checkpoint":"泵房","note":"待复检","status":"pending",
        "photo":{"id":"ATT","revision":1,"sha256":digest["sha256"],"png_base64":PNG}}]});
    let written = send(
        &host,
        json!({"op":"create","commandId":command,"reportJson":input.to_string(),"session":token}),
    )
    .unwrap();
    assert_eq!(written["state"], "committed");
    assert_eq!(written["document"]["report"], input);
    let execution = &written["receipt"]["execution"];
    assert_eq!(execution["verb"], "create");
    assert_ne!(
        execution["pid"].as_u64().unwrap(),
        u64::from(std::process::id())
    );
    let opened = send(
        &host,
        json!({"op":"open","reportId":report_id,"session":token}),
    )
    .unwrap();
    assert_eq!(opened["document"], written["document"]);
    let edited = send(
        &host,
        json!({
            "op":"edit","reportId":report_id,"commandId":hex::encode(&random().unwrap()[..16]),
            "expectedRevision":7,"expectedSha256":opened["document"]["report_sha256"],
            "route":"北区","checkpoint":"泵房","status":"ok","note":"复检合格","session":token
        }),
    )
    .unwrap();
    assert_eq!(edited["document"]["report"]["revision"], 8);
    assert_eq!(edited["receipt"]["artifactRevision"], 2);
    let search = send(
        &host,
        json!({
            "op":"search","reportId":report_id,"expectedRevision":8,
            "expectedSha256":edited["document"]["report_sha256"],"query":"复检合格","session":token
        }),
    )
    .unwrap();
    assert_eq!(search["matches"][0]["photo_id"], "ATT");
    // An imported business revision can differ from the Artifact revision.
    let export = |format: &str, doc: &Value| {
        send(
            &host,
            json!({
                "op":"export","reportId":report_id,"expectedRevision":doc["report"]["revision"],
                "expectedSha256":doc["report_sha256"],"format":format,"session":token
            }),
        )
    };
    assert_eq!(export("json", &opened["document"]), Err("stale"));
    assert_eq!(export("txt", &edited["document"]), Err(INVALID));
    assert_eq!(fs::read_dir(&paths.downloads).unwrap().count(), 0);
    for format in ["json", "html"] {
        let save = || {
            let file = export(format, &edited["document"]).unwrap();
            let name = file["fileName"].as_str().unwrap();
            let nonce = name
                .strip_prefix(&format!("NLOS-{report_id}-v8-"))
                .unwrap()
                .strip_suffix(&format!(".{format}"))
                .unwrap();
            assert_eq!(nonce.len(), 24);
            assert!(nonce.bytes().all(|b| matches!(b,b'0'..=b'9' | b'a'..=b'f')));
            let path = paths.downloads.join(name);
            let bytes = fs::read_to_string(&path).unwrap();
            assert!(
                bytes.contains(&report_id) && bytes.contains(PNG) && bytes.contains("复检合格")
            );
            path
        };
        let first = save();
        fs::write(&first, b"preserve previous export").unwrap();
        assert_ne!(first, save());
        assert_eq!(fs::read(first).unwrap(), b"preserve previous export");
    }
    #[cfg(unix)]
    {
        let moved = paths.home.join("moved-downloads");
        fs::rename(&paths.downloads, &moved).unwrap();
        std::os::unix::fs::symlink(&moved, &paths.downloads).unwrap();
        assert_eq!(
            host.profile.export(b"forbidden", &report_id, 8, "json"),
            Err("export_failed")
        );
        assert_eq!(fs::read_dir(&moved).unwrap().count(), 4);
    }
    let page = host.lock().unwrap().page;
    let permit = Access {
        host: &host,
        page,
        token: &token,
    };
    permit
        .publish(|| {
            assert!(matches!(
                host.gate.try_lock(),
                Err(std::sync::TryLockError::WouldBlock)
            ));
            Ok(())
        })
        .unwrap();
    send(&host, json!({"op":"revoke","session":token})).unwrap();
    assert_eq!(
        permit.publish(|| panic!("revoked publish")),
        Err::<(), _>("unauthorized")
    );
    assert_eq!(
        send(
            &host,
            json!({"op":"open","reportId":report_id,"session":token})
        ),
        Err("unauthorized")
    );
    let second = consent(&host);
    assert_ne!(second, token);
    assert_eq!(
        send(&host, json!({"op":"revoke","session":token})),
        Err("unauthorized")
    );
    host.lock().unwrap().expire();
    assert_eq!(
        send(
            &host,
            json!({"op":"digestPng","session":second,"pngBase64":PNG})
        ),
        Err("expired")
    );
    let reopened = Host::open(paths.clone(), &pin).unwrap();
    reopened.lock().unwrap().focus(true);
    assert_eq!(
        send(&reopened, json!({"op":"list","session":second})),
        Err("unauthorized")
    );
    let fresh = consent(&reopened);
    let recovered = send(
        &reopened,
        json!({"op":"query","commandId":command,"session":fresh}),
    )
    .unwrap();
    assert_eq!(recovered["document"], written["document"]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let reports = paths.data.join("reports");
        let moved = paths.data.join("moved");
        fs::rename(&reports, &moved).unwrap();
        symlink(moved, reports).unwrap();
        assert_eq!(
            send(&reopened, json!({"op":"list","session":fresh})),
            Err("storage")
        );
    }
}

#[cfg(target_os = "macos")]
#[path = "install_test.rs"]
mod install_test;
