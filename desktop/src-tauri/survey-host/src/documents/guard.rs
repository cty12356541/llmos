//! The private library directory itself is the publication fence. All
//! cooperating processes lock the same inode; the OS releases it on exit.
//! No lock file, secondary journal or independently mutable recovery index.
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Read};
use std::path::Path;

use nlos_artifact::ContentDigest;

use crate::Result;

#[cfg(unix)]
fn same_file(a: &Metadata, b: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    a.dev() == b.dev() && a.ino() == b.ino()
}

#[cfg(unix)]
pub(super) fn lock(root: &Path) -> Result<File> {
    use std::fs::TryLockError;
    use std::time::{Duration, Instant};
    let meta = fs::symlink_metadata(root).map_err(|_| "storage")?;
    if !meta.is_dir() {
        return Err("storage");
    }
    let dir = File::open(root).map_err(|_| "storage")?;
    let start = Instant::now();
    loop {
        match dir.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) if start.elapsed() < Duration::from_secs(5) => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => return Err("storage"),
        }
    }
    let path = fs::symlink_metadata(root).map_err(|_| "storage")?;
    if !same_file(&dir.metadata().map_err(|_| "storage")?, &path) {
        return Err("storage");
    }
    Ok(dir)
}

// Only the macOS profile ships. Portable tests retain an in-process fence.
#[cfg(not(unix))]
pub(super) fn lock(root: &Path) -> Result<std::sync::MutexGuard<'static, ()>> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    if !fs::symlink_metadata(root).is_ok_and(|meta| meta.is_dir()) {
        return Err("storage");
    }
    LOCK.lock().map_err(|_| "storage")
}

fn optional(path: &Path) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err("storage"),
    }
}

fn regular(meta: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return false;
        }
    }
    meta.is_file()
}

// ArtifactStore verifies content and retention. Reject redirects and
// oversized replacements before its blob reader allocates the file. Missing
// paths are legal for a put and produce a typed BlobMissing for a read.
pub(super) fn blob(root: &Path, digest: ContentDigest, size: u64) -> Result<()> {
    let hex = digest.to_hex();
    let shard = root.join("artifacts/blobs").join(&hex[..2]);
    if optional(&shard)?.is_some_and(|m| !m.is_dir())
        || optional(&shard.join(hex))?.is_some_and(|m| !regular(&m) || m.len() != size)
    {
        return Err(super::store::BAD_ENTRY);
    }
    Ok(())
}

// ArtifactStore::open can initialize an absent or zero-length DB. That is
// appropriate only on first use of a pristine directory. Do not destroy the
// evidence of a damaged library, nor follow redirected storage or WAL paths.
pub(super) fn inspect(root: &Path) -> Result<Option<Metadata>> {
    let db = root.join("metadata.db");
    let Some(meta) = optional(&db)? else {
        if fs::read_dir(root).map_err(|_| "storage")?.next().is_some() {
            return Err("storage");
        }
        return Ok(None);
    };
    if !regular(&meta) || meta.len() < 100 {
        return Err("storage");
    }
    let mut header = [0; 16];
    File::open(&db)
        .and_then(|mut f| f.read_exact(&mut header))
        .map_err(|_| "storage")?;
    if &header != b"SQLite format 3\0" {
        return Err("storage");
    }
    for file in ["metadata.db-wal", "metadata.db-shm", "metadata.db-journal"] {
        if optional(&root.join(file))?.is_some_and(|m| !regular(&m)) {
            return Err("storage");
        }
    }
    for dir in [
        "artifacts",
        "artifacts/tmp",
        "artifacts/blobs",
        "cache",
        "cache/tmp",
        "cache/blobs",
    ] {
        if optional(&root.join(dir))?.is_some_and(|m| !m.is_dir()) {
            return Err("storage");
        }
    }
    Ok(Some(meta))
}

pub(super) fn confirm(root: &Path, expected: Option<&Metadata>) -> Result<Metadata> {
    let current = inspect(root)?.ok_or("storage")?;
    #[cfg(unix)]
    if expected.is_some_and(|meta| !same_file(&current, meta)) {
        return Err("storage");
    }
    #[cfg(not(unix))]
    let _ = expected;
    Ok(current)
}
