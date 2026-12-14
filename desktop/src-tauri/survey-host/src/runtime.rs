//! Offline first-party trial only (COOPERATIVE / OBSERVED). The OS account,
//! host binary and the one audited worker are in the same trust domain.
//! Neither a third-party native loader nor a sandbox.
mod authority;
mod process;

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{Execution, Identity, Result, Runner, Verb};
use nlos_artifact::{
    ContentDigest, PackageEntryRole, PackageFile, check_package_file, decode_package_file,
};
use nlos_types::PackageId;

pub const PACKAGE_ID: PackageId = PackageId::from_bytes(*b"nlos-survey-d014");
pub const VERSION: u64 = 1 << 32;
pub const ENTRY: &str = "field-survey-app";
pub const MAX_WORKER_BYTES: u64 = 16 * 1024 * 1024;
const REFUSED: &str = "unavailable";
const STORAGE: &str = "storage";

fn now_ms() -> Result<u64> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| REFUSED)?;
    u64::try_from(duration.as_millis()).map_err(|_| REFUSED)
}

fn require(condition: bool) -> Result<()> {
    condition.then_some(()).ok_or(REFUSED)
}

fn directory(path: &Path) -> Result<()> {
    require(path.is_absolute() && path.symlink_metadata().is_ok_and(|m| m.is_dir()))
}

fn read_file(path: &Path, limit: u64, executable: bool) -> Result<Vec<u8>> {
    let info = path.symlink_metadata().map_err(|_| REFUSED)?;
    require(info.is_file() && (1..=limit).contains(&info.len()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = info.permissions().mode();
        require(mode & 0o6022 == 0 && (!executable || mode & 0o100 != 0))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    let mut bytes = Vec::new();
    let file = File::open(path).map_err(|_| REFUSED)?;
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| REFUSED)?;
    require(bytes.len() as u64 == info.len())?;
    Ok(bytes)
}

/// The pin is supplied by trusted compiled code only. Pin the full file
/// (including unsigned key metadata) *before* decoding, then independently
/// verify the manifest signature, payload digest, role and artifact binding.
fn bundle(resources: &Path, pin: &str) -> Result<PackageFile> {
    let contents = resources.parent().ok_or(REFUSED)?;
    let binaries = contents.join("MacOS");
    for dir in [contents, resources, &binaries] {
        directory(dir)?;
    }
    let bytes = read_file(
        &resources.join("survey.nlos-pkg"),
        MAX_WORKER_BYTES + 1024,
        false,
    )?;
    let (digest, key) = pin.split_once(':').ok_or(REFUSED)?;
    require(ContentDigest::of_bytes(&bytes).to_hex() == digest)?;
    require(check_package_file(&bytes).is_conformant())?;
    let package = decode_package_file(&bytes).map_err(|_| REFUSED)?;
    require(
        hex::encode(package.descriptor.public_key) == key
            && package.package_id == PACKAGE_ID
            && package.version == VERSION
            && package.tasks.is_empty()
            && (package.descriptor.valid_from_ms..package.descriptor.valid_until_ms)
                .contains(&now_ms()?),
    )?;
    let [entry] = package.entries.as_slice() else {
        return Err(REFUSED);
    };
    require(entry.role == PackageEntryRole::Executable && entry.name == ENTRY)?;
    require(read_file(&binaries.join(ENTRY), MAX_WORKER_BYTES, true)? == entry.payload)?;
    Ok(package)
}

/// Only this admitted installation may run. Reopen the durable authorities on
/// use so a missing, replaced, disabled or revoked profile cannot be masked by
/// cached connections or a replayed verification receipt.
pub struct Installed {
    root: PathBuf,
    resources: PathBuf,
    identity: Identity,
    manifest_digest: ContentDigest,
}

impl Installed {
    /// Install once into a new directory beneath the private account profile.
    /// Existing state is always verified and never repaired implicitly.
    pub fn install(root: &Path, resources: &Path, pin: &str) -> Result<Self> {
        if root.try_exists().map_err(|_| STORAGE)? {
            return Self::open(root, resources, pin);
        }
        let package = bundle(resources, pin)?;
        let parent = root.parent().ok_or(REFUSED)?;
        directory(parent)?;
        let stage = tempfile::Builder::new()
            .prefix(".survey-install-")
            .tempdir_in(parent)
            .map_err(|_| STORAGE)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(stage.path(), fs::Permissions::from_mode(0o700))
                .map_err(|_| STORAGE)?;
        }
        authority::install(stage.path(), &package)?;
        process::initialize(stage.path())?;
        // One atomic publication. A concurrent winner has a nonempty
        // directory and can only be accepted through the same open checks.
        if fs::rename(stage.path(), root).is_ok() {
            let _ = stage.keep();
        } else if !root.try_exists().map_err(|_| STORAGE)? {
            return Err(STORAGE);
        }
        Self::open(root, resources, pin)
    }

    pub fn open(root: &Path, resources: &Path, pin: &str) -> Result<Self> {
        let package = bundle(resources, pin)?;
        let (identity, manifest_digest, _) = authority::verify(root, &package, pin)?;
        process::cleanup(root)?;
        Ok(Self {
            root: root.to_owned(),
            resources: resources.to_owned(),
            identity,
            manifest_digest,
        })
    }

    pub fn manifest_digest_hex(&self) -> String {
        self.manifest_digest.to_hex()
    }

    fn verified_payload(&self) -> Result<Vec<u8>> {
        let pin = format!(
            "{}:{}",
            self.identity.package_sha256, self.identity.publisher_key
        );
        let package = bundle(&self.resources, &pin)?;
        let (current, digest, bytes) = authority::verify(&self.root, &package, &pin)?;
        require(current == self.identity && digest == self.manifest_digest)?;
        Ok(bytes)
    }
}

impl Runner for Installed {
    fn identity(&self) -> &Identity {
        &self.identity
    }

    fn recheck(&self) -> Result<()> {
        self.verified_payload().map(drop)
    }

    fn run(&self, action: Verb, input: &[u8]) -> Result<(Vec<u8>, Execution)> {
        if input.len() > 1024 * 1024 || std::str::from_utf8(input).is_err() {
            return Err("invalid_input");
        }
        let bytes = self.verified_payload()?;
        let executed_at_ms = now_ms()?;
        let (pid, output) = process::execute(&self.root, &bytes, action, input)?;
        self.recheck()?;
        let receipt = Execution {
            pid,
            verb: action,
            executed_at_ms,
            input_sha256: ContentDigest::of_bytes(input).to_hex(),
            output_sha256: ContentDigest::of_bytes(&output).to_hex(),
        };
        Ok((output, receipt))
    }
}
