//! Each case gets a new signed batch and isolated installation, never a user profile.
use llmos_survey_host::{Runner, Verb, runtime::Installed};
use nlos_application::{ApplicationAuthority, DisableApplicationRequest};
use nlos_artifact::{ContentDigest, decode_package_file};
use nlos_identity::{IdentityAuthority, RevokeKeyRequest};
use nlos_types::{IdempotencyKey, PrincipalId};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Trial {
    _dir: tempfile::TempDir,
    root: PathBuf,
    resources: PathBuf,
    worker: PathBuf,
    package: PathBuf,
    pin: String,
}

impl Trial {
    fn new(executable: Option<&Path>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("installation");
        let contents = dir.path().join("离线 NLOS.app/Contents");
        let worker = contents.join("MacOS/field-survey-app");
        let resources = contents.join("Resources");
        let package = resources.join("survey.nlos-pkg");
        fs::create_dir_all(worker.parent().unwrap()).unwrap();
        fs::create_dir_all(&resources).unwrap();
        if let Some(path) = executable {
            fs::copy(path, &worker).unwrap();
        } else {
            // For admission-only cases. Disabled/damaged entries never execute.
            fs::write(&worker, b"admission fixture").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&worker, fs::Permissions::from_mode(0o700)).unwrap();
            }
        }
        let sealed = Command::new(env!("CARGO_BIN_EXE_seal-survey"))
            .args([&worker, &package])
            .output()
            .unwrap();
        assert!(sealed.status.success());
        assert!(sealed.stderr.is_empty());
        let pin = String::from_utf8(sealed.stdout).unwrap();
        let pin = pin.strip_suffix('\n').unwrap().to_owned();
        let bytes = fs::read(&package).unwrap();
        let decoded = decode_package_file(&bytes).unwrap();
        assert_eq!(
            pin,
            format!(
                "{}:{}",
                ContentDigest::of_bytes(&bytes).to_hex(),
                hex::encode(decoded.descriptor.public_key)
            )
        );
        Self {
            _dir: dir,
            root,
            resources,
            worker,
            package,
            pin,
        }
    }

    fn install(&self) -> llmos_survey_host::Result<Installed> {
        Installed::install(&self.root, &self.resources, &self.pin)
    }
}

#[test]
fn only_a_fresh_profile_is_installed_and_reopen_preserves_identity() {
    let trial = Trial::new(None);
    assert!(Installed::open(&trial.root, &trial.resources, &trial.pin).is_err());
    assert!(!trial.root.exists());
    let first = trial.install().unwrap();
    assert_eq!(first.identity().generation, 1);
    let second = trial.install().unwrap();
    assert_eq!(first.identity(), second.identity());
    fs::remove_file(trial.root.join("applications/application-authority.db")).unwrap();
    assert!(first.recheck().is_err());
    assert!(trial.install().is_err());
}

#[test]
fn disabled_installation_cannot_be_repaired_by_replaying_the_install() {
    let trial = Trial::new(None);
    let host = trial.install().unwrap();
    let package = decode_package_file(&fs::read(&trial.package).unwrap()).unwrap();
    let apps = ApplicationAuthority::open(trial.root.join("applications")).unwrap();
    let view = apps
        .inspect_application(package.package_id)
        .unwrap()
        .unwrap();
    apps.disable_application(DisableApplicationRequest {
        package_id: package.package_id,
        idempotency_key: IdempotencyKey::from_bytes([42; 16]),
        disabled_at_ms: view.updated_at_ms + 1,
    })
    .unwrap();
    assert!(host.recheck().is_err());
    assert!(trial.install().is_err());
}

#[test]
fn revocation_after_install_blocks_use() {
    let trial = Trial::new(None);
    let host = trial.install().unwrap();
    let authority = IdentityAuthority::open(trial.root.join("identity")).unwrap();
    let principal = PrincipalId::from_bytes(
        hex::decode(&host.identity().principal)
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let binding = authority
        .inspect_current_principal_binding(principal)
        .unwrap();
    authority
        .revoke_key(RevokeKeyRequest {
            key_id: binding.key_id,
            expected_key_generation: binding.key_generation,
            expected_identity_snapshot_id: binding.identity_snapshot_id,
            idempotency_key: IdempotencyKey::from_bytes([9; 16]),
            revoked_at_ms: binding.key_valid_from_ms + 1,
        })
        .unwrap();
    assert!(host.recheck().is_err());
    assert!(trial.install().is_err());
}

#[test]
fn wrong_anchor_and_damage_fail_before_materialization() {
    let trial = Trial::new(None);
    let other = Trial::new(None);
    assert_ne!(trial.pin, other.pin);
    for pin in [
        other.pin.as_str(),
        &trial.pin.to_uppercase(),
        &format!("{}{}", &trial.pin[..65], &other.pin[65..]),
    ] {
        assert!(Installed::install(&trial.root, &trial.resources, pin).is_err());
    }
    let mut bytes = fs::read(&trial.package).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&trial.package, &bytes).unwrap();
    let corrupted = format!(
        "{}{}",
        ContentDigest::of_bytes(&bytes).to_hex(),
        &trial.pin[64..]
    );
    assert!(Installed::install(&trial.root, &trial.resources, &corrupted).is_err());
    assert!(!trial.root.exists());
}

#[test]
fn no_overwrite_and_missing_or_changed_executable_never_runs() {
    let trial = Trial::new(None);
    let host = trial.install().unwrap();
    let second = Command::new(env!("CARGO_BIN_EXE_seal-survey"))
        .args([&trial.worker, &trial.package])
        .output()
        .unwrap();
    assert!(!second.status.success());
    assert!(second.stdout.is_empty());
    host.recheck().unwrap();
    fs::write(&trial.worker, b"changed").unwrap();
    assert_eq!(host.recheck(), Err("unavailable"));
    fs::remove_file(&trial.worker).unwrap();
    assert_eq!(host.run(Verb::Open, b"{}"), Err("unavailable"));
    assert!(trial.install().is_err());
}

#[cfg(unix)]
#[test]
fn no_symlinks_for_the_worker_or_authorities() {
    use std::os::unix::fs::symlink;
    let trial = Trial::new(None);
    let host = trial.install().unwrap();
    let target = trial.worker.with_extension("moved");
    fs::rename(&trial.worker, &target).unwrap();
    symlink(&target, &trial.worker).unwrap();
    assert_eq!(host.recheck(), Err("unavailable"));
    fs::remove_file(&trial.worker).unwrap();
    fs::rename(&target, &trial.worker).unwrap();
    host.recheck().unwrap();
    let db = trial.root.join("identity/identity-authority.db");
    let renamed = db.with_extension("moved");
    fs::rename(&db, &renamed).unwrap();
    symlink(renamed, db).unwrap();
    assert_eq!(host.recheck(), Err("unavailable"));
}

#[test]
fn a_new_head_is_not_the_admitted_entry_even_with_the_same_digest() {
    use nlos_artifact::{ArtifactStore, ProvenanceSourceTriple, PutRevisionRequest};
    use nlos_types::ArtifactId;
    let trial = Trial::new(None);
    let host = trial.install().unwrap();
    let package = decode_package_file(&fs::read(&trial.package).unwrap()).unwrap();
    let entry = &package.entries[0];
    let store = ArtifactStore::open(trial.root.join("artifacts")).unwrap();
    store
        .put_revision(PutRevisionRequest {
            artifact_id: ArtifactId::from_bytes(entry.artifact_id),
            expected_head_revision: 1,
            bytes: &entry.payload,
            created_at_ms: 4_000_000_000_000,
            provenance: ProvenanceSourceTriple {
                source_a: entry.artifact_id,
                source_b: *package.package_id.as_bytes(),
                source_digest: ContentDigest::from_bytes(entry.digest),
            },
        })
        .unwrap();
    assert_eq!(host.recheck(), Err("unavailable"));
}

#[test]
fn installation_is_atomic_and_reaps_abandoned_staging_but_not_unknown_files() {
    let trial = Trial::new(None);
    std::thread::scope(|scope| {
        let a = scope.spawn(|| trial.install().unwrap());
        let b = trial.install().unwrap();
        assert_eq!(a.join().unwrap().identity(), b.identity());
    });
    let runs = trial.root.join("runs");
    let orphan = runs.join(format!("field-survey-app-{}", "3".repeat(32)));
    fs::write(&orphan, b"orphan").unwrap();
    trial.install().unwrap();
    assert!(!orphan.exists());
    let unexpected = runs.join("unexpected");
    fs::write(&unexpected, b"unknown").unwrap();
    assert!(trial.install().is_err());
    assert_eq!(fs::read(unexpected).unwrap(), b"unknown");
}

// Run explicitly with a separately built worker; never search PATH or
// silently substitute a mock when the installed application is unavailable.
#[test]
#[ignore = "requires LLMOS_TEST_SURVEY_WORKER pointing to an independently built field-survey-app"]
fn installed_worker_transforms_new_input_and_fails_when_the_entry_is_disabled() {
    let executable =
        std::env::var_os("LLMOS_TEST_SURVEY_WORKER").expect("set LLMOS_TEST_SURVEY_WORKER");
    let trial = Trial::new(Some(Path::new(&executable)));
    let host = trial.install().unwrap();
    let mut nonce = [0; 12];
    getrandom::fill(&mut nonce).unwrap();
    let report_id = hex::encode(nonce);
    let input=json!({"version":1,"report_id":report_id,"revision":2,
        "records":[{"route":"东区","checkpoint":"电表","status":"pending","note":"复核",
            "photo":{"id":"P03","revision":1,
                "png_base64":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP41CcGAAQMAZcDFWkbAAAAAElFTkSuQmCC",
                "sha256":"3b2648c6d98d5c2f541c68e01cbc2648b4e52c1c1680f9a423faf9a020691586"}}]}).to_string();
    let (created, execution) = host.run(Verb::Create, input.as_bytes()).unwrap();
    assert_ne!(execution.pid, 0);
    assert_ne!(execution.pid, std::process::id());
    assert_eq!(execution.verb, Verb::Create);
    assert_eq!(
        execution.input_sha256,
        ContentDigest::of_bytes(input.as_bytes()).to_hex()
    );
    assert_eq!(
        execution.output_sha256,
        ContentDigest::of_bytes(&created).to_hex()
    );
    let doc: Value = serde_json::from_slice(&created).unwrap();
    assert_eq!(doc["report"]["report_id"], report_id);
    let reopened = Installed::open(&trial.root, &trial.resources, &trial.pin).unwrap();
    assert_eq!(reopened.run(Verb::Open, &created).unwrap().0, created);
    let edit = json!({"document":doc,"expected_revision":2,"expected_sha256":doc["report_sha256"],
        "route":"东区","checkpoint":"电表","status":"ok","note":"核对通过"})
    .to_string();
    let (updated, _) = host.run(Verb::Edit, edit.as_bytes()).unwrap();
    let updated_doc: Value = serde_json::from_slice(&updated).unwrap();
    assert_eq!(updated_doc["report"]["revision"], 3);
    let search = json!({"document":updated_doc,"query":"核对通过"}).to_string();
    std::thread::scope(|scope| {
        let q = scope.spawn(|| reopened.run(Verb::Search, search.as_bytes()).unwrap().0);
        let html = String::from_utf8(host.run(Verb::Export, &updated).unwrap().0).unwrap();
        assert!(
            html.contains(&report_id)
                && html.contains("核对通过")
                && html.contains("data:image/png;base64,")
        );
        let matches: Value = serde_json::from_slice(&q.join().unwrap()).unwrap();
        assert_eq!(matches["matches"][0]["photo_id"], "P03");
    });
    assert_eq!(host.run(Verb::Create, b"{}"), Err("invalid_input"));
    assert_eq!(
        host.run(Verb::Create, &vec![b' '; 1024 * 1024 + 1]),
        Err("invalid_input")
    );
    assert_eq!(fs::read_dir(trial.root.join("runs")).unwrap().count(), 0);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&trial.worker, fs::Permissions::from_mode(0o400)).unwrap();
        assert_eq!(host.run(Verb::Open, &created), Err("unavailable"));
    }
    fs::remove_file(&trial.worker).unwrap();
    assert_eq!(host.run(Verb::Open, &created), Err("unavailable"));
}

#[test]
fn signed_but_wrong_role_or_expired_key_is_refused() {
    use ed25519_dalek::{Signer, SigningKey};
    use nlos_artifact::{PackageEntryRole, check_package_file, package_manifest_message};
    let trial = Trial::new(None);
    let mut package = decode_package_file(&fs::read(&trial.package).unwrap()).unwrap();
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).unwrap();
    let signing = SigningKey::from_bytes(&seed);
    package.descriptor.public_key = signing.verifying_key().to_bytes();
    for (role, until) in [
        (PackageEntryRole::Data, i64::MAX as u64),
        (PackageEntryRole::Executable, 1),
    ] {
        package.descriptor.valid_until_ms = until;
        package.entries[0].role = role;
        package.signature = signing
            .sign(&package_manifest_message(&package.manifest()))
            .to_bytes();
        let bytes = package.encode();
        assert!(check_package_file(&bytes).is_conformant());
        fs::write(&trial.package, &bytes).unwrap();
        let pin = format!(
            "{}:{}",
            ContentDigest::of_bytes(&bytes).to_hex(),
            hex::encode(package.descriptor.public_key)
        );
        assert!(Installed::install(&trial.root, &trial.resources, &pin).is_err());
        assert!(!trial.root.exists());
    }
}

#[test]
fn a_new_installation_generation_invalidates_old_activation_even_for_the_same_package() {
    use nlos_application::InstallApplicationRequest;
    use nlos_artifact::ArtifactStore;
    let trial = Trial::new(None);
    let old = trial.install().unwrap();
    let package = decode_package_file(&fs::read(&trial.package).unwrap()).unwrap();
    let apps = ApplicationAuthority::open(trial.root.join("applications")).unwrap();
    let app = apps
        .inspect_application(package.package_id)
        .unwrap()
        .unwrap();
    let first = apps
        .list_installations(app.application_id)
        .unwrap()
        .pop()
        .unwrap();
    let store = ArtifactStore::open(trial.root.join("artifacts")).unwrap();
    let proof = store
        .inspect_package_verification_receipt(first.package_verification_receipt_id)
        .unwrap();
    assert_eq!(old.manifest_digest_hex(), proof.manifest_digest.to_hex());
    assert_eq!(
        old.identity().principal,
        hex::encode(proof.signer.as_bytes())
    );
    let new = apps
        .install_application(
            &store,
            InstallApplicationRequest {
                package_verification_receipt_id: proof.receipt_id,
                idempotency_key: IdempotencyKey::from_bytes([21; 16]),
                installed_at_ms: first.installed_at_ms + 1,
            },
        )
        .unwrap()
        .receipt();
    assert_eq!(old.recheck(), Err("unavailable"));
    let current = trial.install().unwrap();
    assert_eq!(current.identity().generation, 2);
    assert_eq!(
        current.identity().installation_id,
        hex::encode(new.installation_id.as_bytes())
    );
}
