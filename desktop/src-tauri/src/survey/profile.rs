//! OS-account boundary for one private installation library. Web content
//! never supplies a filesystem path, principal, signing key or export name.
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

mod bindings;
#[cfg(all(test, unix))]
mod tests;

use bindings::Locked;
use llmos_survey_host::{Result, Runner, runtime::Installed};
use tempfile::NamedTempFile;

use super::{UNAVAILABLE, random};
use crate::session::{DesktopSessionManager, UserProfile, WorkstationLocale, WorkstationTheme};
use crate::trusted_ui::sha256_domain_digest;

const STORAGE: &str = "storage";
const EXPORT_FAILED: &str = "export_failed";
const MARKER: &str = "local-account-v1";

#[derive(Clone)]
pub(super) struct Paths {
    pub home: PathBuf,
    pub data: PathBuf,
    pub downloads: PathBuf,
    pub resources: PathBuf,
}

fn private(path: &Path, create: bool) -> Result<()> {
    if create {
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        if let Err(e) = builder.create(path)
            && e.kind() != ErrorKind::AlreadyExists
        {
            return Err(STORAGE);
        }
    }
    owned_dir(path, true)
}

#[cfg(unix)]
fn owned_dir(path: &Path, private: bool) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let meta = path.symlink_metadata().map_err(|_| STORAGE)?;
    if !path.is_absolute()
        || !meta.is_dir()
        || meta.uid() != rustix::process::geteuid().as_raw()
        || (private && meta.mode() & 0o077 != 0)
    {
        return Err(STORAGE);
    }
    Ok(())
}

#[cfg(not(unix))]
fn owned_dir(_: &Path, _: bool) -> Result<()> {
    Err(UNAVAILABLE)
}

#[cfg(unix)]
fn uid() -> [u8; 4] {
    rustix::process::geteuid().as_raw().to_be_bytes()
}

#[cfg(not(unix))]
fn uid() -> [u8; 4] {
    [0; 4] // owned_dir refuses unsupported platforms.
}

pub(super) fn export_name(report_id: &str, revision: u64, suffix: &str) -> Result<String> {
    if !(1..=64).contains(&report_id.len())
        || !report_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        || !(1..(1 << 53)).contains(&revision)
        || !matches!(suffix, "html" | "json")
    {
        return Err(EXPORT_FAILED);
    }
    let nonce = hex::encode(&random()?[..12]);
    Ok(format!("NLOS-{report_id}-v{revision}-{nonce}.{suffix}"))
}

pub(super) struct Profile {
    paths: Paths,
    digest: String,
    installation_id: String,
    account: [u8; 32],
}

impl Profile {
    pub fn open(paths: Paths, pin: &str) -> Result<(Self, Installed, DesktopSessionManager)> {
        let (digest, key) = pin.split_once(':').ok_or(UNAVAILABLE)?;
        if ![digest, key]
            .iter()
            .all(|s| s.len() == 64 && s.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')))
        {
            return Err(UNAVAILABLE);
        }
        let mut locked = Locked::open(&paths, true)?;
        let worker = locked.worker(digest, &paths.resources, pin)?;
        let account = locked.account;
        drop(locked);
        let uid = uid();
        let subject = sha256_domain_digest(b"llmos/survey/local-profile/v1", &[&uid, &account]);
        let seal = sha256_domain_digest(b"llmos/survey/local-seal/v1", &[&uid, &account]);
        let user = UserProfile::with_isolated_scopes(
            subject[..16].try_into().map_err(|_| STORAGE)?,
            "当前系统账户",
            hex::encode_upper(&seal[..5]),
            WorkstationLocale::ZhCn,
            WorkstationTheme::System,
        )
        .map_err(|_| STORAGE)?;
        let manager = DesktopSessionManager::new_active(
            user,
            subject[16..].try_into().map_err(|_| STORAGE)?,
            "本机巡检",
        )
        .map_err(|_| STORAGE)?;
        Ok((
            Self {
                paths,
                digest: digest.to_owned(),
                installation_id: worker.identity().installation_id.clone(),
                account,
            },
            worker,
            manager,
        ))
    }

    pub fn verify(&self) -> Result<()> {
        Locked::open(&self.paths, false)?.verify(self)
    }

    pub fn verify_access(&self) -> Result<()> {
        let locked = Locked::open(&self.paths, false)?;
        locked.verify(self)?;
        locked.check_database()
    }

    pub fn reports(&self) -> Result<PathBuf> {
        let mut locked = Locked::open(&self.paths, false)?;
        locked.verify(self)?;
        locked.reports()
    }

    fn downloads(&self) -> Result<&Path> {
        let dir = &self.paths.downloads;
        if *dir != self.paths.home.join("Downloads") {
            return Err(EXPORT_FAILED);
        }
        owned_dir(dir, false).map_err(|_| EXPORT_FAILED)?;
        Ok(dir)
    }

    pub fn export(
        &self,
        bytes: &[u8],
        report_id: &str,
        revision: u64,
        suffix: &str,
    ) -> Result<String> {
        let name = export_name(report_id, revision, suffix)?;
        let dir = self.downloads()?;
        let mut temp = NamedTempFile::new_in(dir).map_err(|_| EXPORT_FAILED)?;
        temp.write_all(bytes)
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|_| EXPORT_FAILED)?;
        temp.persist_noclobber(dir.join(&name))
            .map_err(|_| EXPORT_FAILED)?;
        Ok(name)
    }

    pub fn reveal(&self) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            use std::process::{Command, Stdio};
            let status = Command::new("/usr/bin/open")
                .arg(self.downloads()?)
                .env_clear()
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|_| EXPORT_FAILED)?;
            if status.success() {
                return Ok(());
            }
        }
        Err(EXPORT_FAILED)
    }
}

impl Paths {
    fn check_parents(&self, create: bool) -> Result<()> {
        owned_dir(&self.home, false)?;
        let parent = self.data.parent().ok_or(STORAGE)?;
        let mut current = self.home.clone();
        for component in parent
            .strip_prefix(&self.home)
            .map_err(|_| STORAGE)?
            .components()
        {
            let std::path::Component::Normal(name) = component else {
                return Err(STORAGE);
            };
            current.push(name);
            if create && !current.try_exists().map_err(|_| STORAGE)? {
                // First login may have no Application Support directory yet.
                private(&current, true)?;
            } else {
                owned_dir(&current, false)?;
            }
        }
        Ok(())
    }
}
