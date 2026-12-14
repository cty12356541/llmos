//! Exercises only synthetic accounts in private temporary directories.
use super::*;
use llmos_survey_host::Runner;
use std::os::unix::fs::MetadataExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn paths(home: &Path) -> Paths {
    Paths {
        home: home.to_owned(),
        data: home
            .join("Library/Application Support")
            .join(super::super::ID),
        resources: std::env::var_os("LLMOS_TEST_SURVEY_RESOURCES")
            .map(PathBuf::from)
            .unwrap_or_default(),
        downloads: home.join("Downloads"),
    }
}

fn pin() -> String {
    std::env::var("LLMOS_TEST_SURVEY_PIN").unwrap()
}

#[test]
#[ignore = "requires one sealed installation; use a disposable account"]
fn preserve_account_installation_and_library_across_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    let pin = pin();
    let (profile, worker, _) = Profile::open(paths.clone(), &pin).unwrap();
    let installation = paths
        .data
        .join("installations")
        .join(&worker.identity().package_sha256);
    let marker = paths.data.join(MARKER);
    let original = fs::read(&marker).unwrap();
    assert!(!paths.data.join("reports").exists());
    let reports = profile.reports().unwrap();
    assert!(reports.join("metadata.db").is_file());
    fs::write(reports.join("fixture"), b"preserve me").unwrap();
    let saved = dir.path().join("saved");
    for path in [&marker, &installation, &reports] {
        fs::rename(path, &saved).unwrap();
        assert!(profile.verify().is_err());
        assert!(profile.reports().is_err());
        assert!(Profile::open(paths.clone(), &pin).is_err());
        assert!(!path.exists());
        fs::rename(&saved, path).unwrap();
        profile.verify().unwrap();
    }
    fs::write(&marker, [0xab; 32]).unwrap();
    assert!(Profile::open(paths.clone(), &pin).is_err());
    fs::write(&marker, &original).unwrap();
    fs::rename(&reports, &saved).unwrap();
    private(&reports, true).unwrap();
    assert!(profile.reports().is_err());
    assert!(Profile::open(paths.clone(), &pin).is_err());
    assert!(fs::read_dir(&reports).unwrap().next().is_none());
    fs::remove_dir(&reports).unwrap();
    fs::rename(&saved, &reports).unwrap();
    let (reopened, same, _) = Profile::open(paths, &pin).unwrap();
    assert_eq!(same.identity(), worker.identity());
    assert_eq!(
        fs::read(reopened.reports().unwrap().join("fixture")).unwrap(),
        b"preserve me"
    );
}

fn launch(home: &Path, mode: &str) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "survey::profile::tests::launch_child",
            "--ignored",
            "--nocapture",
        ])
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("LLMOS_TEST_PROFILE_ROOT", home)
        .env("LLMOS_TEST_PROFILE_MODE", mode)
        .env("LLMOS_TEST_SURVEY_RESOURCES", paths(home).resources)
        .env("LLMOS_TEST_SURVEY_PIN", pin())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

fn prepared(data: &Path) -> PathBuf {
    fs::read_dir(data)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(".survey-prepared-")
        })
        .unwrap()
        .path()
}

#[test]
#[ignore = "child process for temporary profile and library publication tests"]
fn launch_child() {
    let home = PathBuf::from(std::env::var_os("LLMOS_TEST_PROFILE_ROOT").unwrap());
    let mode = std::env::var("LLMOS_TEST_PROFILE_MODE").unwrap();
    let paths = paths(&home);
    let (profile, worker, _) = Profile::open(paths.clone(), &pin()).unwrap();
    let instance = &worker.identity().installation_id;
    match mode.as_str() {
        "account" => println!("instance={instance}"),
        "library" => {
            let inode = profile
                .reports()
                .unwrap()
                .join("metadata.db")
                .metadata()
                .unwrap()
                .ino();
            println!("instance={instance}/{inode}");
        }
        "prepared" | "renamed" => {
            let mut locked = Locked::open(&paths, false).unwrap();
            locked.prepare_reports().unwrap();
            if mode == "renamed" {
                fs::rename(prepared(&paths.data), paths.data.join("reports")).unwrap();
            }
            File::create_new(home.join("ready")).unwrap();
            std::thread::sleep(Duration::from_secs(60));
            panic!("test parent did not stop the initializing child");
        }
        _ => panic!("unknown profile test mode"),
    }
}

#[test]
#[ignore = "requires sealed resources; two child processes race in a private temporary home"]
fn locked_first_launch() {
    let home = tempfile::tempdir().unwrap();
    for mode in ["account", "library"] {
        let children = [launch(home.path(), mode), launch(home.path(), mode)];
        let ids = children.map(|child| {
            let result = child.wait_with_output().unwrap();
            assert!(result.status.success());
            String::from_utf8(result.stdout)
                .unwrap()
                .lines()
                .find_map(|l| l.strip_prefix("instance="))
                .unwrap()
                .to_owned()
        });
        assert_eq!(ids[0], ids[1]);
        assert_eq!(
            paths(home.path()).data.join("reports").exists(),
            mode == "library"
        );
    }
}

#[test]
#[ignore = "requires sealed resources; stops only the child initializing its own temporary library"]
fn restart_finishes_the_same_prepared_library() {
    use std::os::unix::process::ExitStatusExt;
    for mode in ["prepared", "renamed"] {
        let home = tempfile::tempdir().unwrap();
        let paths = paths(home.path());
        let mut child = launch(home.path(), mode);
        let deadline = Instant::now() + Duration::from_secs(30);
        while !home.path().join("ready").exists() {
            assert!(child.try_wait().unwrap().is_none());
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("child did not prepare a library");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        child.kill().unwrap();
        assert_eq!(child.wait().unwrap().signal(), Some(9));
        let reports = paths.data.join("reports");
        let before = if mode == "renamed" {
            reports.clone()
        } else {
            prepared(&paths.data)
        };
        let db = before.join("metadata.db").metadata().unwrap();
        let (profile, _, _) = Profile::open(paths, &pin()).unwrap();
        assert_eq!(reports.exists(), mode == "renamed");
        assert_eq!(profile.reports().unwrap(), reports);
        assert_eq!(
            reports.join("metadata.db").metadata().unwrap().ino(),
            db.ino()
        );
        assert_eq!(profile.reports().unwrap(), reports);
    }
}

#[test]
fn marker_or_binding_damage_cannot_bootstrap_an_existing_account() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    let initial = Locked::open(&paths, true).unwrap().account;
    let marker = paths.data.join(MARKER);
    let binding = paths.data.join("local-bindings-v1");
    let bytes = fs::read(&binding).unwrap();
    assert!(!bytes.windows(initial.len()).any(|w| w == initial));
    for path in [&marker, &binding] {
        let saved = dir.path().join("saved");
        fs::rename(path, &saved).unwrap();
        assert!(Locked::open(&paths, true).is_err());
        assert!(!path.exists());
        fs::rename(&saved, path).unwrap();
    }
    fs::write(&marker, [0xa5; 32]).unwrap();
    assert!(Locked::open(&paths, true).is_err());
    fs::write(&marker, initial).unwrap();
    fs::write(&binding, &bytes[..bytes.len() - 1]).unwrap();
    assert!(Locked::open(&paths, true).is_err());
    assert!(!paths.data.join("reports").exists());
}

#[test]
fn interrupted_or_replaced_library_is_never_adopted() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    drop(Locked::open(&paths, true).unwrap());
    let root = paths.data.join("reports");
    // An interrupted first publication must not be mistaken for a committed library.
    private(&root, true).unwrap();
    assert!(Locked::open(&paths, true).is_err());
    fs::remove_dir(&root).unwrap();
    let reports = Locked::open(&paths, true).unwrap().reports().unwrap();
    fs::rename(reports, dir.path().join("saved")).unwrap();
    assert!(Locked::open(&paths, true).is_err());
    assert!(!root.exists());
    private(&root, true).unwrap();
    assert!(Locked::open(&paths, true).is_err());
    assert!(fs::read_dir(&root).unwrap().next().is_none());
}

#[test]
#[ignore = "requires two distinctly sealed resource pairs, LLMOS_TEST_SURVEY_RESOURCES and PIN plus their _B counterparts"]
fn signing_batch_round_trip_preserves_account_and_library() {
    let dir = tempfile::tempdir().unwrap();
    let a = paths(dir.path());
    let mut b = a.clone();
    b.resources = PathBuf::from(std::env::var_os("LLMOS_TEST_SURVEY_RESOURCES_B").unwrap());
    let b_pin = std::env::var("LLMOS_TEST_SURVEY_PIN_B").unwrap();
    let (first, one, _) = Profile::open(a.clone(), &pin()).unwrap();
    let root = first.reports().unwrap();
    fs::write(root.join("fixture"), b"preserve me").unwrap();
    let (second, two, _) = Profile::open(b, &b_pin).unwrap();
    assert_ne!(one.identity().publisher_key, two.identity().publisher_key);
    assert_ne!(
        one.identity().installation_id,
        two.identity().installation_id
    );
    assert_eq!(one.identity().application_id, two.identity().application_id);
    assert_eq!(first.account, second.account);
    assert_eq!(second.reports().unwrap(), root);
    first.verify().unwrap();
    let (back, same, _) = Profile::open(a, &pin()).unwrap();
    assert_eq!(same.identity(), one.identity());
    assert_eq!(first.account, back.account);
    assert_eq!(
        fs::read(back.reports().unwrap().join("fixture")).unwrap(),
        b"preserve me"
    );
}

#[test]
fn an_emptied_root_or_a_different_valid_database_does_not_reset_the_library() {
    let home = tempfile::tempdir().unwrap();
    let owner = paths(home.path());
    let reports = || Locked::open(&owner, true).unwrap().reports();
    let root = reports().unwrap();
    let db = root.join("metadata.db");
    assert!(db.is_file());
    assert!(llmos_survey_host::documents::initialize_empty(&root).is_err());
    let saved = home.path().join("saved");
    fs::create_dir(&saved).unwrap();
    for entry in fs::read_dir(&root).unwrap() {
        let entry = entry.unwrap();
        fs::rename(entry.path(), saved.join(entry.file_name())).unwrap();
    }
    assert!(reports().is_err());
    assert!(!db.exists());
    let other = tempfile::tempdir().unwrap();
    let other_root = Locked::open(&paths(other.path()), true)
        .unwrap()
        .reports()
        .unwrap();
    fs::copy(other_root.join("metadata.db"), &db).unwrap();
    assert!(reports().is_err());
    fs::remove_file(&db).unwrap();
    for entry in fs::read_dir(&saved).unwrap() {
        let entry = entry.unwrap();
        fs::rename(entry.path(), root.join(entry.file_name())).unwrap();
    }
    assert_eq!(reports().unwrap(), root);
}

#[test]
#[ignore = "requires sealed resources; all user input is simulated in this temporary profile"]
fn access_rechecks_a_replaced_database_but_revocation_still_works() {
    use super::super::{Access, Call, Host, Moment};
    use llmos_survey_host::Grant;
    use serde_json::json;

    let home = tempfile::tempdir().unwrap();
    let host = Host::open(paths(home.path()), &pin()).unwrap();
    host.lock().unwrap().focus(true);
    let page = host.lock().unwrap().page;
    let call = |request| host.request(Call::parse(request).unwrap(), page, Moment::now());
    let prepare = call(json!({"op":"prepare"})).unwrap();
    std::thread::sleep(Duration::from_millis(380));
    let status = call(
        json!({"op":"decide","allow":true,"source":"keyboard","challenge":prepare["challenge"]}),
    )
    .unwrap();
    let token = status["session"].as_str().unwrap();
    let grant = Access {
        host: &host,
        page,
        token,
    };
    let root = grant.publish(|| host.profile.reports()).unwrap();
    grant.check().unwrap();
    let db = root.join("metadata.db");
    fs::rename(&db, home.path().join("original")).unwrap();
    fs::copy(home.path().join("original"), &db).unwrap();
    assert_eq!(grant.check(), Err("storage"));
    let mut called = false;
    assert_eq!(
        grant.publish(|| {
            called = true;
            Ok(())
        }),
        Err("storage")
    );
    assert!(!called);
    assert_eq!(
        call(json!({"op":"revoke","session":token})).unwrap()["authorized"],
        false
    );
    assert_eq!(grant.check(), Err("unauthorized"));
    assert_eq!(grant.publish(|| Ok(())), Err("unauthorized"));
    assert_eq!(call(json!({"op":"status"})).unwrap()["authorized"], false);
}
