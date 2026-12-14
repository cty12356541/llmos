//! A bounded rollback check for an accidentally restored metadata.db. The
//! ArtifactStore remains the only report authority. Never choose a head,
//! manufacture a receipt, or attempt recovery from this file. An account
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

use crate::Result;

const FILE: &str = "publication-v1";
const MAGIC: &[u8; 8] = b"NLOSPUB1";
const SIZE: usize = 16 + 8 + 32;
const LENGTH: usize = MAGIC.len() + 2 * SIZE + 32;
const BAD: &str = "storage";
type Point = [u8; SIZE];

pub(super) enum Kind {
    Report,
    Command,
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
    let mut bytes = [0; SIZE];
    bytes[..16].copy_from_slice(id.as_bytes());
    bytes[16..24].copy_from_slice(&revision.to_be_bytes());
    let origin = proof.source_triple;
    let digest = Sha256::new()
        .chain_update(b"llmos/survey/publication/v1")
        .chain_update(row.digest.as_bytes())
        .chain_update(proof.receipt_id.as_bytes())
        .chain_update(origin.source_a)
        .chain_update(origin.source_b)
        .chain_update(origin.source_digest.as_bytes())
        .finalize();
    bytes[24..].copy_from_slice(&digest);
    Ok(bytes)
}

struct Witness {
    report: Point,
    command: Point,
}

impl Witness {
    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(LENGTH);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&self.report);
        bytes.extend_from_slice(&self.command);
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
            command: fields[SIZE..].try_into().map_err(|_| BAD)?,
        };
        if witness.encode() != bytes {
            return Err(BAD);
        }
        for saved in [witness.report, witness.command] {
            if saved == [0; SIZE] {
                continue;
            }
            let id = ArtifactId::from_bytes(saved[..16].try_into().map_err(|_| BAD)?);
            let revision = u64::from_be_bytes(saved[16..24].try_into().map_err(|_| BAD)?);
            if point(store, id, revision)? != saved {
                return Err(BAD);
            }
        }
        Ok(witness)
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
    }
    .save(root, true)
}

pub(super) fn verify(root: &Path, store: &ArtifactStore) -> Result<()> {
    Witness::verified(root, store).map(drop)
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
    match kind {
        Kind::Command => witness.command = saved,
        Kind::Report => witness.report = saved,
    }
    witness.save(root, false)
}
