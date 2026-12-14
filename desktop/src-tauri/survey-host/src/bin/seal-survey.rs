//! Build-only. Sign the final, already code-signed worker bytes once, before
//! embedding the returned public pin in the host. Never persist a private key.
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use llmos_survey_host::runtime::{ENTRY, MAX_WORKER_BYTES, PACKAGE_ID, VERSION};
use nlos_artifact::{
    ContentDigest, PackageEntryRole, PackageFile, PackageFileEntry, SignerDescriptor,
    check_package_file, derive_artifact_id, package_manifest_message,
};
use sha2::{Digest, Sha256};

fn seal(executable: &Path, destination: &Path) -> Result<String, ()> {
    let metadata = fs::symlink_metadata(executable).map_err(|_| ())?;
    if !metadata.is_file() || !(1..=MAX_WORKER_BYTES).contains(&metadata.len()) {
        return Err(());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o100 == 0 {
            return Err(());
        }
    }
    let payload = fs::read(executable).map_err(|_| ())?;
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).map_err(|_| ())?;
    let signing = SigningKey::from_bytes(&seed);
    seed.fill(0);
    let public_key = signing.verifying_key().to_bytes();
    let derive = |purpose: &[u8]| -> [u8; 32] {
        Sha256::new()
            .chain_update(purpose)
            .chain_update(public_key)
            .finalize()
            .into()
    };
    let mut package = PackageFile {
        descriptor: SignerDescriptor {
            public_key,
            profile_digest: derive(b"llmos/survey/publisher/v1"),
            policy_digest: derive(b"llmos/survey/domain/v1"),
            bootstrap_key: derive(b"llmos/survey/bootstrap/v1")[..16]
                .try_into()
                .map_err(|_| ())?,
            // Same developer-key window as nlos-package. This is an offline
            // build pin, not a store certificate or an Apple signing identity.
            valid_from_ms: 0,
            valid_until_ms: i64::MAX as u64,
        },
        package_id: PACKAGE_ID,
        version: VERSION,
        entries: vec![PackageFileEntry {
            name: ENTRY.into(),
            role: PackageEntryRole::Executable,
            artifact_id: derive_artifact_id(PACKAGE_ID, VERSION, ENTRY),
            digest: ContentDigest::of_bytes(&payload).into_bytes(),
            payload,
        }],
        tasks: vec![],
        signature: [0; 64],
    };
    package.signature = signing
        .sign(&package_manifest_message(&package.manifest()))
        .to_bytes();
    let bytes = package.encode();
    if !check_package_file(&bytes).is_conformant() {
        return Err(());
    }
    let mut file = File::create_new(destination).map_err(|_| ())?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| ())?;
    Ok(format!(
        "{}:{}",
        ContentDigest::of_bytes(&bytes).to_hex(),
        hex::encode(public_key)
    ))
}

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [executable, destination] = args.as_slice() else {
        eprintln!("usage: seal-survey <signed-executable> <new-package>");
        return ExitCode::from(2);
    };
    match seal(Path::new(executable), Path::new(destination)) {
        Ok(pin) => {
            println!("{pin}");
            ExitCode::SUCCESS
        }
        Err(()) => {
            eprintln!("could not seal survey package");
            ExitCode::FAILURE
        }
    }
}
