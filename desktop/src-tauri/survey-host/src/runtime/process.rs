//! A fixed, credential-free pipe protocol for this audited, childless worker.
//! No hard OS sandbox or resource isolation is claimed.
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{REFUSED, STORAGE, directory, require};
use crate::{Result, Verb};

const PREFIX: &str = "field-survey-app-";
const DEADLINE: Duration = Duration::from_secs(15);
const MAX_OUTPUT: u64 = 4 * 1024 * 1024;
const MAX_DIAGNOSTICS: u64 = 16 * 1024;

pub(super) fn initialize(root: &Path) -> Result<()> {
    fs::create_dir(root.join("runs")).map_err(|_| STORAGE)?;
    File::create_new(root.join("launch.lock")).map_err(|_| STORAGE)?;
    Ok(())
}

// Serialize just staging and exec across hosts. Each live child also has
// its own file lease until reaped: unlinking a Mach-O during startup can
// terminate it on macOS. A later launch/open collects abandoned copies.
fn staging(root: &Path) -> Result<File> {
    let path = root.join("launch.lock");
    require(path.symlink_metadata().is_ok_and(|m| m.is_file()))?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|_| REFUSED)?;
    let start = Instant::now();
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) if start.elapsed() < DEADLINE => {
                thread::sleep(Duration::from_millis(5))
            }
            Err(_) => return Err(REFUSED),
        }
    }
    let runs = root.join("runs");
    directory(&runs)?;
    for entry in fs::read_dir(runs).map_err(|_| STORAGE)? {
        let entry = entry.map_err(|_| STORAGE)?;
        let name = entry.file_name();
        let suffix = name
            .to_str()
            .and_then(|s| s.strip_prefix(PREFIX))
            .ok_or(REFUSED)?;
        require(
            suffix.len() == 32
                && suffix.bytes().all(|b| b.is_ascii_hexdigit())
                && entry.file_type().is_ok_and(|ty| ty.is_file()),
        )?;
        let lease = match File::open(entry.path()) {
            Ok(file) => file,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err(STORAGE),
        };
        match lease.try_lock() {
            Ok(()) => match fs::remove_file(entry.path()) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(STORAGE),
            },
            Err(TryLockError::WouldBlock) => continue,
            Err(_) => return Err(STORAGE),
        }
    }
    Ok(lock)
}

pub(super) fn cleanup(root: &Path) -> Result<()> {
    staging(root).map(drop)
}

fn argument(action: Verb) -> &'static str {
    match action {
        Verb::Create => "create",
        Verb::Open => "open",
        Verb::Edit => "edit",
        Verb::Search => "search",
        Verb::Export => "export",
    }
}

fn spawn(root: &Path, payload: &[u8], action: Verb) -> Result<(Child, File, std::path::PathBuf)> {
    let _lock = staging(root)?;
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).map_err(|_| REFUSED)?;
    let runs = root.join("runs");
    let path = runs.join(format!("{PREFIX}{}", hex::encode(nonce)));
    // Never re-open and execute a path in the bundle after checking it.
    // Copy only the verified artifact bytes (including their code signature).
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o500);
    }
    let mut file = options.open(&path).map_err(|_| STORAGE)?;
    let written = file.write_all(payload);
    drop(file);
    let result = written.map_err(|_| STORAGE).and_then(|()| {
        let lease = File::open(&path).map_err(|_| STORAGE)?;
        lease.try_lock().map_err(|_| STORAGE)?;
        let child = Command::new(&path)
            .args(["--document-v1", argument(action)])
            .current_dir(&runs)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| REFUSED)?;
        Ok((child, lease))
    });
    match result {
        Ok((child, lease)) => Ok((child, lease, path)),
        Err(code) => {
            let _ = fs::remove_file(path);
            Err(code)
        }
    }
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn bounded(stream: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| REFUSED)?;
    require(bytes.len() as u64 <= limit)?;
    Ok(bytes)
}

fn capture(mut child: Child, input: &[u8], timeout: Duration) -> Result<(u32, Vec<u8>)> {
    let start = Instant::now();
    let pid = child.id();
    let (Some(mut stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        stop(&mut child);
        return Err(REFUSED);
    };
    thread::scope(|scope| {
        // Write concurrently too: a stuck reader must not defeat the deadline,
        // and every early exit must reap before joining blocked pipe threads.
        let writer = thread::Builder::new().spawn_scoped(scope, move || stdin.write_all(input));
        let out = thread::Builder::new().spawn_scoped(scope, move || bounded(stdout, MAX_OUTPUT));
        let err =
            thread::Builder::new().spawn_scoped(scope, move || bounded(stderr, MAX_DIAGNOSTICS));
        let (Ok(writer), Ok(out), Ok(err)) = (writer, out, err) else {
            stop(&mut child);
            return Err(REFUSED);
        };
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(3)),
                _ => {
                    stop(&mut child);
                    return Err(REFUSED);
                }
            }
        };
        writer.join().map_err(|_| REFUSED)?.map_err(|_| REFUSED)?;
        let output = out.join().map_err(|_| REFUSED)??;
        let diagnostics = err.join().map_err(|_| REFUSED)??;
        if status.code() == Some(2) && output.is_empty() {
            return Err("invalid_input");
        }
        require(status.success() && diagnostics.is_empty() && !output.is_empty())?;
        Ok((pid, output))
    })
}

pub(super) fn execute(
    root: &Path,
    bytes: &[u8],
    action: Verb,
    input: &[u8],
) -> Result<(u32, Vec<u8>)> {
    let (child, _lease, path) = spawn(root, bytes, action)?;
    let result = capture(child, input, DEADLINE);
    fs::remove_file(path).map_err(|_| STORAGE)?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exercise pipe pressure in a real child, without a shell or PATH lookup.
    #[test]
    fn capture_fixture() {
        match std::env::var("LLMOS_CAPTURE_CASE").as_deref() {
            Ok("sleep") => thread::sleep(Duration::from_secs(30)),
            Ok("stdout") => {
                let _ = std::io::stdout().write_all(&vec![b'x'; MAX_OUTPUT as usize + 1]);
            }
            Ok("stderr") => {
                let _ = std::io::stderr().write_all(&vec![b'x'; MAX_DIAGNOSTICS as usize + 1]);
            }
            _ => {}
        }
    }

    fn fixture(case: &str) -> Child {
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "runtime::process::tests::capture_fixture",
                "--nocapture",
            ])
            .env_clear()
            .env("LLMOS_CAPTURE_CASE", case)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    }

    #[test]
    fn deadline_also_applies_to_stalled_stdin_and_the_child_is_reaped() {
        let start = Instant::now();
        assert_eq!(
            capture(
                fixture("sleep"),
                &vec![1; 1024 * 1024],
                Duration::from_millis(100)
            ),
            Err(REFUSED)
        );
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn refuses_oversized_output_and_diagnostics() {
        let (_, output) = capture(fixture("normal"), &[], DEADLINE).unwrap();
        assert!(String::from_utf8(output).unwrap().contains("1 passed"));
        for case in ["stdout", "stderr"] {
            assert_eq!(capture(fixture(case), &[], DEADLINE), Err(REFUSED));
        }
    }
}
