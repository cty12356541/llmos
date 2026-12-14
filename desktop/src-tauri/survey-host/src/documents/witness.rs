//! A bounded rollback check for an accidentally restored metadata.db. The
//! ArtifactStore remains the only report authority. Never choose a head,
//! manufacture a receipt, or replay a command from this file. An account
//! owner restoring the whole library including this file is out of scope.
//!
//! Access only under the publication lock. A reservation (including an
//! eventual conflict) cannot replace the last confirmed report checkpoint.
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use nlos_artifact::{ArtifactStore, ProvenanceSourceKind, RevisionRecord};
use nlos_types::ArtifactId;
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::{Grant, Result};

const FILE: &str = "publication-v1";
// Unreleased trial format. Refuse older, shorter files without rewriting them.
const MAGIC: &[u8; 8] = b"NLOSPUB2";
const SIZE: usize = 16 + 8 + 32;
const LENGTH: usize = MAGIC.len() + 3 * SIZE + 32;
const BAD: &str = "storage";
type Point = [u8; SIZE];

pub(super) enum Kind {
    Report,
    Reserve {
        report: ArtifactId,
        revision: u64,
        digest: [u8; 32],
    },
    Dismiss,
}

fn pack(id: ArtifactId, revision: u64, digest: &[u8; 32]) -> Point {
    let mut bytes = [0; SIZE];
    bytes[..16].copy_from_slice(id.as_bytes());
    bytes[16..24].copy_from_slice(&revision.to_be_bytes());
    bytes[24..].copy_from_slice(digest);
    bytes
}

fn slot(saved: &Point) -> Result<(ArtifactId, u64)> {
    let id = ArtifactId::from_bytes(saved[..16].try_into().map_err(|_| BAD)?);
    let revision = u64::from_be_bytes(saved[16..24].try_into().map_err(|_| BAD)?);
    Ok((id, revision))
}

// Bind the immutable revision and its origin without reading any blob.
// An isolated broken attachment must not block unrelated healthy reports.
fn point(store: &ArtifactStore, id: ArtifactId, revision: u64) -> Result<Point> {
    let head = store.inspect_artifact(id).map_err(|_| BAD)?;
    let row = store.inspect_revision(id, revision).map_err(|_| BAD)?;
    let proof = store.inspect_provenance(id, revision).map_err(|_| BAD)?;
    if head.head_revision < revision
        || (head.head_revision == revision && head.head_digest != Some(row.digest))
        || proof.source_kind != ProvenanceSourceKind::CallerAssertedOpaque
    {
        return Err(BAD);
    }
    let origin = proof.source_triple;
    let digest = Sha256::new()
        .chain_update(b"llmos/survey/publication/v1")
        .chain_update(row.digest.as_bytes())
        .chain_update(proof.receipt_id.as_bytes())
        .chain_update(origin.source_a)
        .chain_update(origin.source_b)
        .chain_update(origin.source_digest.as_bytes())
        .finalize();
    Ok(pack(id, revision, &digest.into()))
}

struct Witness {
    report: Point,
    command: Point,
    // The expected output digest is not evidence of a successful commit.
    target: Point,
}

impl Witness {
    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(LENGTH);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&self.report);
        bytes.extend_from_slice(&self.command);
        bytes.extend_from_slice(&self.target);
        bytes.extend_from_slice(&Sha256::digest(&bytes));
        bytes
    }

    fn verified(root: &Path, store: &ArtifactStore) -> Result<Self> {
        let path = root.join(FILE);
        let meta = path.symlink_metadata().map_err(|_| BAD)?;
        if !meta.is_file() || meta.len() != LENGTH as u64 {
            return Err(BAD);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() != 1
                || meta.mode() & 0o077 != 0
                || meta.uid() != root.metadata().map_err(|_| BAD)?.uid()
            {
                return Err(BAD);
            }
        }
        let mut bytes = [0; LENGTH];
        File::open(path)
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|_| BAD)?;
        let fields = &bytes[MAGIC.len()..LENGTH - 32];
        let witness = Self {
            report: fields[..SIZE].try_into().map_err(|_| BAD)?,
            command: fields[SIZE..2 * SIZE].try_into().map_err(|_| BAD)?,
            target: fields[2 * SIZE..].try_into().map_err(|_| BAD)?,
        };
        if witness.encode() != bytes {
            return Err(BAD);
        }
        for saved in [witness.report, witness.command] {
            if saved == [0; SIZE] {
                continue;
            }
            let (id, revision) = slot(&saved)?;
            if point(store, id, revision)? != saved {
                return Err(BAD);
            }
        }
        Ok(witness)
    }

    // A crash can leave the last reservation in place after the report CAS.
    // Only the same command's immutable source triple and exact output at
    // the intended head can close that gap. Unknown and conflict stay put.
    fn committed_target(&self, store: &ArtifactStore) -> Result<Option<Point>> {
        if self.target == [0; SIZE] {
            return Ok(None);
        }
        let (id, revision) = slot(&self.target)?;
        let head = store.inspect_artifact(id).map_err(|_| BAD)?;
        if head.head_revision != revision {
            return Ok(None);
        }
        let (command, origin) = slot(&self.command)?;
        let reservation = store.inspect_provenance(command, origin).map_err(|_| BAD)?;
        let report = store.inspect_provenance(id, revision).map_err(|_| BAD)?;
        if reservation.source_triple != report.source_triple {
            return Ok(None);
        }
        if origin != 1 || head.head_digest.ok_or(BAD)?.as_bytes()[..] != self.target[24..] {
            return Err(BAD);
        }
        point(store, id, revision).map(Some)
    }

    fn save(&self, root: &Path, first: bool) -> Result<()> {
        let mut temp = NamedTempFile::new_in(root).map_err(|_| BAD)?;
        temp.write_all(&self.encode())
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|_| BAD)?;
        let path = root.join(FILE);
        if first {
            temp.persist_noclobber(path).map_err(|_| BAD)?;
        } else {
            temp.persist(path).map_err(|_| BAD)?;
        }
        #[cfg(unix)]
        File::open(root)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| BAD)?;
        Ok(())
    }
}

// Only a newly created, previously pristine library can start without proof.
pub(super) fn initialize(root: &Path) -> Result<()> {
    Witness {
        report: [0; SIZE],
        command: [0; SIZE],
        target: [0; SIZE],
    }
    .save(root, true)
}

pub(super) fn verify(root: &Path, store: &ArtifactStore, grant: &impl Grant) -> Result<()> {
    let mut witness = Witness::verified(root, store)?;
    if let Some(report) = witness.committed_target(store)? {
        witness.report = report;
        witness.target = [0; SIZE];
        grant.publish(|| witness.save(root, false))?;
    }
    Ok(())
}

// Call only for a newly committed revision, inside the same grant publication.
// If persistence fails, never acknowledge success. A later explicit query
// still resolves solely from the actual immutable store records.
pub(super) fn advance(
    root: &Path,
    store: &ArtifactStore,
    row: RevisionRecord,
    kind: Kind,
) -> Result<()> {
    let mut witness = Witness::verified(root, store)?;
    let saved = point(store, row.artifact_id, row.revision)?;
    witness.target = match kind {
        Kind::Reserve {
            report,
            revision,
            digest,
        } => {
            witness.command = saved;
            pack(report, revision, &digest)
        }
        Kind::Report => {
            witness.report = saved;
            [0; SIZE]
        }
        Kind::Dismiss => {
            witness.command = saved;
            [0; SIZE]
        }
    };
    witness.save(root, false)
}
