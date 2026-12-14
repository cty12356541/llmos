//! The signed file, artifact, verification receipt, live application and
//! installer key must agree. A historical receipt alone is not authorization.
use std::path::Path;

use super::{PACKAGE_ID, REFUSED, STORAGE, VERSION, directory, now_ms, require};
use crate::{Identity, Result};
use nlos_application::{
    ApplicationAuthority, ApplicationStatus, InstallApplicationRequest, derive_application_id,
    derive_installation_id,
};
use nlos_artifact::{
    ArtifactStore, ContentDigest, CreateArtifactSpec, PackageFile, ProvenanceSourceTriple,
    PutRevisionRequest, SignedPackage, VerifyPackageRequest, package_manifest_message,
};
use nlos_identity::{IdentityAuthority, KeyPurpose};
use nlos_types::{ArtifactId, IdempotencyKey, PrincipalId};

fn key() -> Result<IdempotencyKey> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(|_| STORAGE)?;
    Ok(IdempotencyKey::from_bytes(id))
}

fn signed(package: &PackageFile, signer: PrincipalId) -> SignedPackage {
    SignedPackage {
        manifest: package.manifest(),
        signer,
        signature: package.signature,
    }
}

/// Called only on an unpublished, private staging directory. All authorities
/// close before the atomic rename, and retries reopen the winning installation.
pub(super) fn install(root: &Path, package: &PackageFile) -> Result<()> {
    let identity = IdentityAuthority::open(root.join("identity")).map_err(|_| STORAGE)?;
    let signer = identity
        .bootstrap_principal(package.descriptor.bootstrap_request())
        .map_err(|_| REFUSED)?
        .binding()
        .principal_id;
    let now = now_ms()?;
    let envelope = signed(package, signer);
    ArtifactStore::precheck_signed_package(&identity, &envelope, now).map_err(|_| REFUSED)?;
    let artifacts = ArtifactStore::open(root.join("artifacts")).map_err(|_| STORAGE)?;
    let entry = &package.entries[0];
    let artifact_id = ArtifactId::from_bytes(entry.artifact_id);
    artifacts
        .create_artifact(CreateArtifactSpec {
            artifact_id,
            idempotency_key: key()?,
            content_type: "application/octet-stream".into(),
            application_id: None,
            owner: None,
            created_at_ms: now,
        })
        .map_err(|_| STORAGE)?;
    artifacts
        .put_revision(PutRevisionRequest {
            artifact_id,
            expected_head_revision: 0,
            bytes: &entry.payload,
            created_at_ms: now,
            provenance: ProvenanceSourceTriple {
                source_a: entry.artifact_id,
                source_b: *PACKAGE_ID.as_bytes(),
                source_digest: ContentDigest::from_bytes(entry.digest),
            },
        })
        .map_err(|_| STORAGE)?;
    let verified = artifacts
        .verify_package(
            &identity,
            VerifyPackageRequest {
                signed: &envelope,
                idempotency_key: key()?,
                verified_at_ms: now,
            },
        )
        .map_err(|_| REFUSED)?;
    let apps = ApplicationAuthority::open(root.join("applications")).map_err(|_| STORAGE)?;
    apps.install_application(
        &artifacts,
        InstallApplicationRequest {
            package_verification_receipt_id: verified.receipt().receipt_id,
            idempotency_key: key()?,
            installed_at_ms: now,
        },
    )
    .map_err(|_| STORAGE)?;
    Ok(())
}

// Authority open() may create new files. Refuse an incomplete, redirected or
// externally writable installation before opening any database.
fn existing_state(root: &Path, digest: &str, size: u64) -> Result<()> {
    directory(root)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        require(root.metadata().map_err(|_| REFUSED)?.permissions().mode() & 0o077 == 0)?;
    }
    for (sub, db) in [
        ("applications", "application-authority.db"),
        ("identity", "identity-authority.db"),
        ("artifacts", "metadata.db"),
    ] {
        let dir = root.join(sub);
        directory(&dir)?;
        let metadata = dir.join(db).symlink_metadata().map_err(|_| REFUSED)?;
        require(metadata.is_file() && metadata.len() > 0)?;
        for suffix in ["-shm", "-wal", "-journal"] {
            match dir.join(format!("{db}{suffix}")).symlink_metadata() {
                Ok(info) => require(info.is_file())?,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(REFUSED),
            }
        }
    }
    let artifacts = root.join("artifacts");
    for domain in ["cache", "artifacts"] {
        let dir = artifacts.join(domain);
        directory(&dir)?;
        directory(&dir.join("blobs"))?;
        directory(&dir.join("tmp"))?;
    }
    let shard = artifacts.join("artifacts/blobs").join(&digest[..2]);
    directory(&shard)?;
    let blob = shard.join(digest).symlink_metadata().map_err(|_| REFUSED)?;
    require(blob.is_file() && blob.len() == size)
}

pub(super) fn verify(
    root: &Path,
    package: &PackageFile,
    pin: &str,
) -> Result<(Identity, ContentDigest, Vec<u8>)> {
    let entry = &package.entries[0];
    let executable_sha256 = hex::encode(entry.digest);
    existing_state(root, &executable_sha256, entry.payload.len() as u64)?;
    let apps = ApplicationAuthority::open(root.join("applications")).map_err(|_| REFUSED)?;
    let app = apps
        .inspect_application(PACKAGE_ID)
        .map_err(|_| REFUSED)?
        .ok_or(REFUSED)?;
    let digest = ContentDigest::from_bytes(package_manifest_message(&package.manifest()));
    require(
        app.status == ApplicationStatus::Installed
            && app.application_id == derive_application_id(PACKAGE_ID)
            && app.package_manifest_digest == digest,
    )?;
    let installation = apps
        .list_installations(app.application_id)
        .map_err(|_| REFUSED)?
        .into_iter()
        .find(|i| i.installation_generation == app.current_installation_generation)
        .ok_or(REFUSED)?;
    require(
        installation.package_id == PACKAGE_ID
            && installation.package_version == VERSION
            && installation.entry_count == 1
            && installation.application_id == app.application_id
            && installation.installation_id
                == derive_installation_id(
                    installation.idempotency_key,
                    app.application_id,
                    app.current_installation_generation,
                )
            && installation.package_manifest_digest == digest,
    )?;
    let artifacts = ArtifactStore::open(root.join("artifacts")).map_err(|_| REFUSED)?;
    let proof = artifacts
        .inspect_package_verification_receipt(installation.package_verification_receipt_id)
        .map_err(|_| REFUSED)?;
    require(
        proof.package_id == PACKAGE_ID
            && proof.package_version == VERSION
            && proof.entry_count == 1
            && proof.manifest_digest == digest
            && proof.signature == package.signature
            && proof.signer == installation.installer_principal
            && proof.verified_at_ms <= installation.installed_at_ms,
    )?;

    let identity = IdentityAuthority::open(root.join("identity")).map_err(|_| REFUSED)?;
    let binding = identity
        .inspect_current_principal_binding(proof.signer)
        .map_err(|_| REFUSED)?;
    require(
        binding.key_id == proof.key_id
            && binding.key_generation == proof.key_generation
            && binding.key_purpose == KeyPurpose::SemanticSigning
            && binding.key_revoked_at_ms.is_none()
            && binding.public_key == package.descriptor.public_key
            && binding.key_valid_from_ms == package.descriptor.valid_from_ms
            && binding.key_valid_until_ms == package.descriptor.valid_until_ms,
    )?;
    let now = now_ms()?;
    // verify_package can replay old facts after revocation. Use the current
    // identity gate *and* read back the installed bytes at the current head.
    ArtifactStore::precheck_signed_package(&identity, &signed(package, proof.signer), now)
        .map_err(|_| REFUSED)?;
    let artifact = ArtifactId::from_bytes(entry.artifact_id);
    let head = artifacts
        .resolve_head(artifact, now)
        .map_err(|_| REFUSED)?
        .ok_or(REFUSED)?;
    require(head.revision == 1 && head.digest.as_bytes() == &entry.digest)?;
    let payload = artifacts
        .get_revision(artifact, head.revision, now)
        .map_err(|_| REFUSED)?;
    require(payload == entry.payload)?;
    let (package_sha256, publisher_key) = pin.split_once(':').ok_or(REFUSED)?;
    Ok((
        Identity {
            publisher_key: publisher_key.to_owned(),
            package_sha256: package_sha256.to_owned(),
            executable_sha256,
            application_id: hex::encode(app.application_id.as_bytes()),
            installation_id: hex::encode(installation.installation_id.as_bytes()),
            generation: installation.installation_generation.get(),
            principal: hex::encode(installation.installer_principal.as_bytes()),
        },
        proof.manifest_digest,
        payload,
    ))
}
