//! This file lives beside, never inside, the authorities it identifies.
//! A lock on the account directory serializes first use and roster changes.
//! Only a private, unpublished directory is initialized under this lock.
//! Never take a live library lock or wait for a worker while holding it.
use std::collections::BTreeMap;
use std::fs::{Metadata, TryLockError};
use std::time::{Duration, Instant, SystemTime};

use llmos_survey_host::Runner;
use serde::{Deserialize, Serialize};

use super::*;

const BINDINGS: &str = "local-bindings-v1";
const LIMIT: usize = 1024 * 1024;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct ObjectId {
    inode: u64,
    // The volume's mount number can change between boots. Prefer the
    // filesystem's persistent object number and birth time on APFS.
    created: Option<SystemTime>,
}

impl ObjectId {
    #[cfg(unix)]
    fn from(meta: &Metadata) -> Result<Self> {
        use std::os::unix::fs::MetadataExt;
        if !meta.is_dir()
            || meta.uid() != rustix::process::geteuid().as_raw()
            || meta.mode() & 0o077 != 0
        {
            return Err(STORAGE);
        }
        Ok(Self {
            inode: meta.ino(),
            created: meta.created().ok(),
        })
    }

    #[cfg(not(unix))]
    fn from(_: &Metadata) -> Result<Self> {
        Err(UNAVAILABLE)
    }

    fn at(path: &Path) -> Result<Self> {
        Self::from(&path.symlink_metadata().map_err(|_| STORAGE)?)
    }

    #[cfg(unix)]
    fn database(root: &Path) -> Result<Self> {
        use std::os::unix::fs::MetadataExt;
        let meta = root
            .join("metadata.db")
            .symlink_metadata()
            .map_err(|_| STORAGE)?;
        if !meta.is_file() || meta.nlink() != 1 || meta.uid() != rustix::process::geteuid().as_raw()
        {
            return Err(STORAGE);
        }
        Ok(Self {
            inode: meta.ino(),
            created: meta.created().ok(),
        })
    }

    #[cfg(not(unix))]
    fn database(_: &Path) -> Result<Self> {
        Err(UNAVAILABLE)
    }

    fn confirm(&self, path: &Path) -> Result<()> {
        if self != &Self::at(path)? {
            return Err(STORAGE);
        }
        Ok(())
    }
}

fn absent(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
        Err(_) => Err(STORAGE),
    }
}

fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let info = path.symlink_metadata().map_err(|_| STORAGE)?;
    if !info.is_file() || info.len() > limit as u64 {
        return Err(STORAGE);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if info.uid() != rustix::process::geteuid().as_raw()
            || info.mode() & 0o077 != 0
            || info.nlink() != 1
        {
            return Err(STORAGE);
        }
    }
    let mut bytes = Vec::with_capacity(info.len() as usize);
    File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| STORAGE)?;
    if bytes.len() as u64 != info.len() {
        return Err(STORAGE);
    }
    Ok(bytes)
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or(STORAGE)?;
    let mut temp = NamedTempFile::new_in(parent).map_err(|_| STORAGE)?;
    temp.write_all(bytes)
        .and_then(|()| temp.as_file().sync_all())
        .map_err(|_| STORAGE)?;
    temp.persist(path).map_err(|_| STORAGE)?;
    sync(parent)
}

fn sync(path: &Path) -> Result<()> {
    File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(|_| STORAGE)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    directory: ObjectId,
    id: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reports {
    directory: ObjectId,
    database: ObjectId,
    preparing: bool,
}

impl Reports {
    fn staging(&self, account: &Path) -> PathBuf {
        account.join(format!(".survey-prepared-{}", self.directory.inode))
    }

    // Before consent, only check the directory. The database file itself
    // is not examined until a document request holds a live publication.
    fn locate(&self, account: &Path) -> Result<PathBuf> {
        let mut dir = account.join("reports");
        if self.preparing && absent(&dir)? {
            dir = self.staging(account);
        }
        self.directory.confirm(&dir)?;
        Ok(dir)
    }

    fn verified_location(&self, account: &Path) -> Result<PathBuf> {
        let directory = self.locate(account)?;
        if ObjectId::database(&directory)? != self.database {
            return Err(STORAGE);
        }
        Ok(directory)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bindings {
    root: ObjectId,
    installations: ObjectId,
    batches: BTreeMap<String, Batch>,
    reports: Option<Reports>,
}

impl Bindings {
    // Detect a replaced account marker, missing entries and partial writes.
    // This is a consistency check, not protection against an account owner
    // rewriting all state or restoring an entire earlier profile.
    fn encode(&self, account: &[u8; 32]) -> Result<Vec<u8>> {
        let mut bytes = serde_json::to_vec(self).map_err(|_| STORAGE)?;
        let seal = sha256_domain_digest(
            b"llmos/survey/account-bindings/v1",
            &[&uid(), account, &bytes],
        );
        bytes.extend_from_slice(&seal);
        if bytes.len() > LIMIT {
            return Err(STORAGE);
        }
        Ok(bytes)
    }

    fn load(root: &Path, account: &[u8; 32]) -> Result<Self> {
        let bytes = read(&root.join(BINDINGS), LIMIT)?;
        let json = bytes
            .get(..bytes.len().checked_sub(32).ok_or(STORAGE)?)
            .ok_or(STORAGE)?;
        let bindings: Self = serde_json::from_slice(json).map_err(|_| STORAGE)?;
        if bindings.encode(account)? != bytes {
            return Err(STORAGE);
        }
        bindings.root.confirm(root)?;
        bindings
            .installations
            .confirm(&root.join("installations"))?;
        let reports = root.join("reports");
        match &bindings.reports {
            Some(library) => {
                library.locate(root)?;
            }
            None if absent(&reports)? => {}
            None => return Err(STORAGE),
        }
        Ok(bindings)
    }
}

fn private_stage(parent: &Path, prefix: &str) -> Result<tempfile::TempDir> {
    let scratch = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent)
        .map_err(|_| STORAGE)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(scratch.path(), fs::Permissions::from_mode(0o700))
            .map_err(|_| STORAGE)?;
    }
    Ok(scratch)
}

// Prepare both files *and* the installation parent before publishing the
// profile. A second process sees either no profile or the complete winner.
fn bootstrap(root: &Path) -> Result<()> {
    let parent = root.parent().ok_or(STORAGE)?;
    let scratch = private_stage(parent, ".survey-account-")?;
    let dir = scratch.path();
    let installations = dir.join("installations");
    private(&installations, true)?;
    let account = random()?;
    let bindings = Bindings {
        root: ObjectId::at(dir)?,
        installations: ObjectId::at(&installations)?,
        batches: BTreeMap::new(),
        reports: None,
    };
    write(&dir.join(MARKER), &account)?;
    write(&dir.join(BINDINGS), &bindings.encode(&account)?)?;
    if fs::rename(dir, root).is_ok() {
        let _ = scratch.keep();
        sync(parent)?;
    } else if absent(root)? {
        return Err(STORAGE);
    }
    Ok(())
}

pub(super) struct Locked<'a> {
    _guard: File,
    root: &'a Path,
    pub account: [u8; 32],
    bindings: Bindings,
}

impl<'a> Locked<'a> {
    pub fn open(paths: &'a Paths, create: bool) -> Result<Self> {
        paths.check_parents(create)?;
        let root = &paths.data;
        if create && absent(root)? {
            bootstrap(root)?;
        }
        private(root, false)?;
        let guard = File::open(root).map_err(|_| STORAGE)?;
        let start = Instant::now();
        loop {
            match guard.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if start.elapsed() < Duration::from_secs(5) => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => return Err(STORAGE),
            }
        }
        ObjectId::from(&guard.metadata().map_err(|_| STORAGE)?)?.confirm(root)?;
        let account = read(&root.join(MARKER), 32)?
            .try_into()
            .map_err(|_| STORAGE)?;
        let bindings = Bindings::load(root, &account)?;
        Ok(Self {
            _guard: guard,
            root,
            account,
            bindings,
        })
    }

    fn save(&self) -> Result<()> {
        self.bindings.root.confirm(self.root)?;
        write(
            &self.root.join(BINDINGS),
            &self.bindings.encode(&self.account)?,
        )
    }

    pub fn worker(&mut self, digest: &str, resources: &Path, pin: &str) -> Result<Installed> {
        let parent = self.root.join("installations");
        let path = parent.join(digest);
        if let Some(batch) = self.bindings.batches.get(digest) {
            batch.directory.confirm(&path)?;
            let worker = Installed::open(&path, resources, pin)?;
            if worker.identity().installation_id != batch.id {
                return Err(STORAGE);
            }
            return Ok(worker);
        }
        // A leaf with no committed binding could be an interrupted install.
        // Never claim someone else's authority or replace such a directory.
        if !absent(&path)? {
            return Err(STORAGE);
        }
        let worker = Installed::install(&path, resources, pin)?;
        sync(&parent)?;
        self.bindings.batches.insert(
            digest.to_owned(),
            Batch {
                directory: ObjectId::at(&path)?,
                id: worker.identity().installation_id.clone(),
            },
        );
        self.save()?;
        Ok(worker)
    }

    pub fn verify(&self, profile: &Profile) -> Result<()> {
        let batch = self.bindings.batches.get(&profile.digest).ok_or(STORAGE)?;
        if self.account != profile.account || batch.id != profile.installation_id {
            return Err("unauthorized");
        }
        batch
            .directory
            .confirm(&self.root.join("installations").join(&profile.digest))
    }

    // A grant can be rechecked with a live document lock held. Only stat
    // the registered file here, never acquire the library lock recursively.
    pub fn check_database(&self) -> Result<()> {
        if let Some(reports) = &self.bindings.reports {
            reports.verified_location(self.root)?;
        }
        Ok(())
    }

    // The private stage contains an empty ArtifactStore and nothing else.
    // Persist both identities before exposing the report directory. A crash
    // before registration can leave an unused empty stage, never a report.
    pub(super) fn prepare_reports(&mut self) -> Result<()> {
        if self.bindings.reports.is_some() || !absent(&self.root.join("reports"))? {
            return Err(STORAGE);
        }
        let temp = private_stage(self.root, ".survey-blank-")?;
        let dir = temp.path();
        llmos_survey_host::documents::initialize_empty(dir)?;
        let reports = Reports {
            directory: ObjectId::at(dir)?,
            database: ObjectId::database(dir)?,
            preparing: true,
        };
        sync(&dir.join("metadata.db"))?;
        sync(dir)?;
        let stage = reports.staging(self.root);
        if !absent(&stage)? {
            return Err(STORAGE);
        }
        fs::rename(dir, &stage).map_err(|_| STORAGE)?;
        let _ = temp.keep();
        sync(self.root)?;
        self.bindings.reports = Some(reports);
        self.save()
    }

    // Called only under Grant::publish. If a prior process stopped after
    // preparing or renaming, finish that exact empty library. A registered
    // library never goes through initialization again.
    pub fn reports(&mut self) -> Result<PathBuf> {
        if self.bindings.reports.is_none() {
            self.prepare_reports()?;
        }
        let reports = self.bindings.reports.as_mut().ok_or(STORAGE)?;
        let directory = reports.verified_location(self.root)?;
        let root = self.root.join("reports");
        if reports.preparing {
            if directory != root {
                fs::rename(directory, &root).map_err(|_| STORAGE)?;
                sync(self.root)?;
            }
            reports.preparing = false;
            self.save()?;
        }
        Ok(root)
    }
}
