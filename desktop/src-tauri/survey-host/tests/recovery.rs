//! Exercise the actual sealed worker, independent publisher and reader
//! processes, and the OS release of the publication fence on SIGKILL.
#![cfg(unix)]

use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Command;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

use llmos_survey_host::{Grant, Result, Runner, documents::dispatch, runtime::Installed};
use serde_json::{Value, json};

fn install(path: &Path) -> Installed {
    let executable =
        std::env::var_os("LLMOS_TEST_SURVEY_WORKER").expect("set LLMOS_TEST_SURVEY_WORKER");
    let worker = path.join("Contents/MacOS/field-survey-app");
    let resources = path.join("Contents/Resources");
    fs::create_dir_all(worker.parent().unwrap()).unwrap();
    fs::create_dir_all(&resources).unwrap();
    fs::copy(executable, &worker).unwrap();
    let sealed = Command::new(env!("CARGO_BIN_EXE_seal-survey"))
        .arg(worker)
        .arg(resources.join("survey.nlos-pkg"))
        .output()
        .unwrap();
    assert!(sealed.status.success());
    Installed::install(
        &path.join("installation"),
        &resources,
        String::from_utf8(sealed.stdout).unwrap().trim(),
    )
    .unwrap()
}

struct Permit {
    pause_after: usize,
    count: AtomicUsize,
}

impl Permit {
    fn new(pause_after: usize) -> Self {
        Self {
            pause_after,
            count: AtomicUsize::new(0),
        }
    }
}

impl Grant for Permit {
    fn check(&self) -> Result<()> {
        Ok(())
    }
    fn publish<T>(&self, write: impl FnOnce() -> Result<T>) -> Result<T> {
        let result = write()?;
        if self.count.fetch_add(1, Ordering::SeqCst) + 1 == self.pause_after {
            fs::write("paused", []).unwrap();
            // The parent kills this test process. Bound the wait in case it exits early.
            std::thread::sleep(Duration::from_secs(20));
            panic!("parent did not stop the publisher");
        }
        Ok(result)
    }
}

fn call(root: &Path, host: &Installed, permit: &Permit, request: Value) -> Value {
    dispatch(root, host, permit, serde_json::from_value(request).unwrap())
        .unwrap()
        .response
}

fn report() -> Value {
    json!({"version":1,"report_id":"survey-8","revision":8,
        "records":[{"route":"东区","checkpoint":"电表","status":"pending","note":"复核",
            "photo":{"id":"P03","revision":1,
                "png_base64":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP41CcGAAQMAZcDFWkbAAAAAElFTkSuQmCC",
                "sha256":"3b2648c6d98d5c2f541c68e01cbc2648b4e52c1c1680f9a423faf9a020691586"}}]})
}

#[test]
#[ignore = "requires LLMOS_TEST_SURVEY_WORKER pointing to an independently built field-survey-app"]
fn query_waits_for_live_publication_and_reconciles_after_process_death() {
    const CHILD: &str = "LLMOS_TEST_SURVEY_PAUSE_AFTER";
    let command = "1".repeat(32);
    if let Ok(stage) = std::env::var(CHILD) {
        assert!(Path::new("isolated-test").is_file());
        let writer = install(&std::env::current_dir().unwrap().join("writer"));
        fs::write("writer-key", &writer.identity().publisher_key).unwrap();
        call(
            Path::new("reports"),
            &writer,
            &Permit::new(stage.parse().unwrap()),
            json!({"op":"create","commandId":command,"reportJson":report().to_string()}),
        );
        panic!("publisher missed the stop point");
    }

    let temp = tempfile::tempdir().unwrap();
    let reader = install(&temp.path().join("reader"));
    for stage in [1, 2] {
        let fixture = temp.path().join(format!("stage-{stage}"));
        fs::create_dir(&fixture).unwrap();
        fs::write(fixture.join("isolated-test"), []).unwrap();
        let root = fixture.join("reports");
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "query_waits_for_live_publication_and_reconciles_after_process_death",
            ])
            .current_dir(&fixture)
            .env(CHILD, stage.to_string())
            .spawn()
            .unwrap();
        let start = Instant::now();
        while !fixture.join("paused").exists() {
            assert!(
                child.try_wait().unwrap().is_none(),
                "publisher exited early"
            );
            if start.elapsed() > Duration::from_secs(20) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("timed out waiting for publication");
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        let query = json!({"op":"query","commandId":command});
        let grant = Permit::new(0);
        let (tx, rx) = mpsc::channel();
        let observed = std::thread::scope(|scope| {
            let reader_task = scope.spawn(|| {
                tx.send(call(&root, &reader, &grant, query.clone()))
                    .unwrap()
            });
            let locked = fs::File::open(&root).unwrap().try_lock();
            let early = rx.recv_timeout(Duration::from_millis(200));
            child.kill().unwrap();
            assert_eq!(child.wait().unwrap().signal(), Some(9));
            assert!(matches!(locked, Err(fs::TryLockError::WouldBlock)));
            assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
            reader_task.join().unwrap();
            rx.recv().unwrap()
        });
        assert_eq!(call(&root, &reader, &grant, query.clone()), observed);
        assert_eq!(grant.count.load(Ordering::SeqCst), 0);
        let writer_key = fs::read_to_string(fixture.join("writer-key")).unwrap();
        assert_ne!(writer_key, reader.identity().publisher_key);
        if stage == 1 {
            assert_eq!(observed["state"], "unknown");
            assert_eq!(observed["canRecover"], true);
            assert_eq!(observed["candidate"]["report"], report());
            let saved = call(
                &root,
                &reader,
                &grant,
                json!({"op":"create","commandId":"2".repeat(32),
                "reportJson":observed["candidate"].to_string()}),
            );
            assert_eq!(saved["state"], "committed");
            assert_eq!(saved["document"], observed["candidate"]);
            assert_eq!(call(&root, &reader, &grant, query)["state"], "conflict");
        } else {
            assert_eq!(observed["state"], "committed");
            assert_eq!(observed["receipt"]["identity"]["publisherKey"], writer_key);
            assert!(observed.get("canRecover").is_none());
        }
        let opened = call(
            &root,
            &reader,
            &grant,
            json!({"op":"open","reportId":"survey-8"}),
        );
        assert_eq!(opened["document"]["report"], report());
        assert_eq!(opened["history"].as_array().unwrap().len(), 1);
    }
}
