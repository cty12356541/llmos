//! The report head and its atomic provenance receipt decide the outcome.
//! An immutable command records what the worker actually produced and the
//! original patch, never a parallel current report or a predicted success.
//! Dismissal advances only that command's display marker. Revision 1 survives.
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use nlos_artifact::{
    ArtifactError, ArtifactProvenanceReceipt, ArtifactRecord, ArtifactStore, ContentDigest,
    CreateArtifactSpec, ProvenanceSourceKind, ProvenanceSourceTriple, PutRevisionDecision,
    PutRevisionRequest,
};
use nlos_types::{ApplicationId, ArtifactId, IdempotencyKey};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::guard;
use super::model::{Document, INPUT_LIMIT, Patch, decode, digest, encode, hex_bytes, validate_id};
use super::witness::{self, Kind};
use crate::{Execution, Grant, Identity, Result, Verb};

// This root belongs to one authenticated OS account. A new installer key
// cannot change the owner of already published user reports.
const OWNER: &str = "local-account";
const REPORT: &str = "application/vnd.llmos.survey.document-v1+json";
const COMMAND: &str = "application/vnd.llmos.survey.command-v1+json";
const CANDIDATE: &str = "application/vnd.llmos.survey.candidate-v1+json";
const DISMISSED: &[u8] = br#"{"dismissed":true}"#;
const MAX_COMMAND_BYTES: u64 = 16 * 1024;
const PAGE: usize = 128;
// Internal only. Unlike a grant, DB or I/O error, a bad individual entry
// may be withheld while disclosing healthy siblings. Never surface this code.
pub(super) const BAD_ENTRY: &str = "corrupt_entry";

fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "storage")?
        .as_millis()
        .try_into()
        .map_err(|_| "storage")
}
fn storage(e: ArtifactError) -> &'static str {
    match e {
        ArtifactError::ArtifactNotFound(_) => "not_found",
        ArtifactError::RetentionExpired { .. } => "expired",
        ArtifactError::RevisionNotFound { .. }
        | ArtifactError::ProvenanceIncomplete { .. }
        | ArtifactError::ProvenanceReceiptNotFound(_)
        | ArtifactError::BlobMissing { .. }
        | ArtifactError::DigestMismatch { .. }
        | ArtifactError::CorruptRecord(_) => BAD_ENTRY,
        _ => "storage",
    }
}

// A missing member of a verified reference is corruption, never evidence
// that the requested command itself was not reserved.
fn required(error: &'static str) -> &'static str {
    if error == "not_found" {
        BAD_ENTRY
    } else {
        error
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Command {
    pub command_id: String,
    pub report_id: String,
    pub revision: u64,
    pub sha256: String,
    pub artifact_revision: u64,
    pub execution: Execution,
    pub identity: Identity,
    pub edit: Option<Patch>,
    pub record_count: usize,
    pub issue_count: usize,
}

impl Command {
    fn binding(&self) -> Result<ProvenanceSourceTriple> {
        Ok(ProvenanceSourceTriple {
            source_a: hex_bytes(&self.command_id)?,
            source_b: hex_bytes(&self.identity.application_id)?,
            source_digest: ContentDigest::of_bytes(&encode(self)?),
        })
    }

    fn receipt(&self, proof: &ArtifactProvenanceReceipt) -> Value {
        json!({"commandId":self.command_id,"reportId":self.report_id,"revision":self.revision,
            "sha256":self.sha256,"artifactRevision":self.artifact_revision,"receiptId":hex::encode(proof.receipt_id.as_bytes()),
            "identity":self.identity,"execution":self.execution})
    }

    fn document(&self, bytes: &[u8]) -> Result<Document> {
        let doc = Document::parse(bytes).map_err(|_| BAD_ENTRY)?;
        if doc.report.report_id != self.report_id
            || doc.report_sha256 != self.sha256
            || doc.report.revision != self.revision
            || doc.report.counts() != (self.record_count, self.issue_count)
        {
            return Err(BAD_ENTRY);
        }
        Ok(doc)
    }

    fn draft(&self, state: &str) -> Value {
        let mut result =
            json!({"state":state,"commandId":self.command_id,"reportId":self.report_id});
        if state == "conflict"
            && let Some(edit) = &self.edit
        {
            result["edit"] = json!(edit);
        }
        result
    }
}

pub(super) struct Library {
    store: ArtifactStore,
    app: ApplicationId,
    root: PathBuf,
    database: Metadata,
}

impl Library {
    pub fn open(root: &Path, identity: &Identity, grant: &impl Grant) -> Result<Self> {
        let app = ApplicationId::from_bytes(
            hex_bytes(&identity.application_id).map_err(|_| "not_ready")?,
        );
        std::fs::create_dir_all(root).map_err(|_| "storage")?;
        // Two cold starts must not both observe a pre-migration user_version.
        let _lock = guard::lock(root)?;
        grant.check()?;
        let existing = guard::inspect(root)?;
        let store = ArtifactStore::open(root).map_err(|_| "storage")?;
        let database = guard::confirm(root, existing.as_ref())?;
        if existing.is_none() {
            // Direct host clients can also open a pristine private directory.
            grant.check()?;
            witness::initialize(root)?;
        } else {
            witness::verify(root, &store, grant)?;
        }
        Ok(Self {
            store,
            app,
            root: root.to_owned(),
            database,
        })
    }

    pub fn serialized<T>(&self, grant: &impl Grant, f: impl FnOnce() -> Result<T>) -> Result<T> {
        let _lock = guard::lock(&self.root)?;
        grant.check()?;
        guard::confirm(&self.root, Some(&self.database))?;
        witness::verify(&self.root, &self.store, grant)?;
        f()
    }

    fn key(&self, kind: &str, name: &str) -> ArtifactId {
        let mut hasher = Sha256::new();
        hasher.update(b"llmos/survey-host/artifact/v1\0");
        hasher.update(self.app.as_bytes());
        hasher.update(kind.as_bytes());
        hasher.update([0]);
        hasher.update(name.as_bytes());
        let mut id = [0; 16];
        id.copy_from_slice(&hasher.finalize()[..16]);
        ArtifactId::from_bytes(id)
    }

    fn record(&self, kind: &str, name: &str) -> Result<ArtifactRecord> {
        let id = self.key(kind, name);
        let mut row = self.store.inspect_artifact(id).map_err(storage)?;
        if row.content_type != kind
            || row.application_id != Some(self.app)
            || row.owner.as_deref() != Some(OWNER)
        {
            return Err(BAD_ENTRY);
        }
        // Metadata-only inspections deliberately bypass retention in the
        // authority. Resolve before disclosing any part of that metadata.
        let head = self
            .store
            .resolve_head(id, now()?)
            .map_err(storage)?
            .ok_or("not_found")?;
        if self
            .store
            .inspect_revision(id, head.revision)
            .map_err(storage)?
            .digest
            != head.digest
        {
            return Err(BAD_ENTRY);
        }
        row.head_revision = head.revision;
        row.head_digest = Some(head.digest);
        Ok(row)
    }

    fn create(&self, kind: &str, name: &str) -> Result<ArtifactId> {
        let id = self.key(kind, name);
        self.store
            .create_artifact(CreateArtifactSpec {
                artifact_id: id,
                idempotency_key: IdempotencyKey::from_bytes(id.into_bytes()),
                content_type: kind.into(),
                application_id: Some(self.app),
                owner: Some(OWNER.into()),
                created_at_ms: now()?,
            })
            .map_err(storage)?;
        Ok(id)
    }

    fn bytes(&self, id: ArtifactId, revision: u64, max: u64) -> Result<Vec<u8>> {
        let row = self.store.inspect_revision(id, revision).map_err(storage)?;
        if row.size_bytes > max {
            return Err(BAD_ENTRY);
        }
        guard::blob(&self.root, row.digest, row.size_bytes)?;
        let bytes = self
            .store
            .get_revision(id, revision, now()?)
            .map_err(storage)?;
        if row.size_bytes != bytes.len() as u64 {
            return Err(BAD_ENTRY);
        }
        Ok(bytes)
    }

    pub fn unused(&self, command_id: &str) -> Result<()> {
        hex_bytes::<16>(command_id)?;
        match self.record(COMMAND, command_id) {
            Err("not_found") => Ok(()),
            Ok(_) => Err("id_reused"),
            Err(e) => Err(e),
        }
    }

    pub fn reserve(&self, cmd: &Command, output: &[u8]) -> Result<()> {
        // Recheck under the publication lock. Two workers may have passed the
        // earlier pre-flight check concurrently using the same command ID.
        self.unused(&cmd.command_id)?;
        let bytes = encode(cmd)?;
        if bytes.len() as u64 > MAX_COMMAND_BYTES {
            return Err("invalid_input");
        }
        guard::blob(
            &self.root,
            ContentDigest::of_bytes(&bytes),
            bytes.len() as u64,
        )?;
        if cmd.edit.is_none() {
            guard::blob(
                &self.root,
                ContentDigest::of_bytes(output),
                output.len() as u64,
            )?;
            // A new report has no base from which to reconstruct its inputs.
            // Keep the verified worker bytes before reserving the command.
            // The eventual report shares its content-addressed blob. A crash
            // before reservation leaves no visible draft or report head.
            let provenance = cmd.binding()?;
            let name = provenance.source_digest.to_hex();
            let id = self.create(CANDIDATE, &name)?;
            self.store
                .put_revision(PutRevisionRequest {
                    artifact_id: id,
                    expected_head_revision: 0,
                    bytes: output,
                    created_at_ms: now()?,
                    provenance,
                })
                .map_err(storage)?;
            // Keep an empty report slot distinguishable from a lost row.
            self.create(REPORT, &cmd.report_id)?;
        }
        let id = self.create(COMMAND, &cmd.command_id)?;
        match self.store.put_revision(PutRevisionRequest {
            artifact_id: id,
            expected_head_revision: 0,
            bytes: &bytes,
            created_at_ms: now()?,
            provenance: cmd.binding()?,
        }) {
            Ok(PutRevisionDecision::Committed(row)) => witness::advance(
                &self.root,
                &self.store,
                row,
                Kind::Reserve {
                    report: self.key(REPORT, &cmd.report_id),
                    revision: cmd.artifact_revision,
                    digest: hex_bytes(&cmd.execution.output_sha256)?,
                },
            ),
            Ok(PutRevisionDecision::Replayed(_)) | Err(ArtifactError::HeadConflict { .. }) => {
                Err("id_reused")
            }
            Err(e) => Err(storage(e)),
        }
    }

    pub fn commit(&self, cmd: &Command, bytes: &[u8]) -> Result<()> {
        // Do not advance the report head for an already known loser.
        // A concurrent advance after this check is fenced by put_revision.
        let id = match self.record(REPORT, &cmd.report_id) {
            Ok(row) if row.head_revision >= cmd.artifact_revision => return Ok(()),
            Ok(row) => row.artifact_id,
            Err("not_found") if cmd.artifact_revision == 1 => self.key(REPORT, &cmd.report_id),
            Err(e) => return Err(required(e)),
        };
        guard::blob(
            &self.root,
            ContentDigest::of_bytes(bytes),
            bytes.len() as u64,
        )?;
        // A byte-identical re-put by another command is also a losing
        // contender. All branches are classified from the durable proof.
        match self.store.put_revision(PutRevisionRequest {
            artifact_id: id,
            expected_head_revision: cmd.artifact_revision - 1,
            bytes,
            provenance: cmd.binding()?,
            created_at_ms: now()?,
        }) {
            Ok(PutRevisionDecision::Committed(row)) => {
                witness::advance(&self.root, &self.store, row, Kind::Report)
            }
            Ok(PutRevisionDecision::Replayed(_)) | Err(ArtifactError::HeadConflict { .. }) => {
                Ok(())
            }
            Err(e) => Err(storage(e)),
        }
    }

    fn read_command(&self, id: ArtifactId) -> Result<Command> {
        let bytes = self.bytes(id, 1, MAX_COMMAND_BYTES)?;
        let cmd = decode::<Command>(&bytes).map_err(|_| BAD_ENTRY)?;
        let proof = self.store.inspect_provenance(id, 1).map_err(storage)?;
        let binding = cmd.binding().map_err(|_| BAD_ENTRY)?;
        if self.key(COMMAND, &cmd.command_id) != id
            || binding.source_b != self.app.into_bytes()
            || proof.source_kind != ProvenanceSourceKind::CallerAssertedOpaque
            || proof.source_triple != binding
            || cmd.artifact_revision == 0
            || cmd.revision == 0
            || cmd.artifact_revision > cmd.revision
            || validate_id(&cmd.report_id).is_err()
            || hex_bytes::<32>(&cmd.sha256).is_err()
            || hex_bytes::<32>(&cmd.execution.output_sha256).is_err()
            || !matches!(
                (&cmd.edit, cmd.execution.verb, cmd.artifact_revision),
                (None, Verb::Create | Verb::Open, 1) | (Some(_), Verb::Edit, 2..)
            )
        {
            return Err(BAD_ENTRY);
        }
        Ok(cmd)
    }

    fn check_slot(&self, cmd: &Command, proof: &ArtifactProvenanceReceipt) -> Result<()> {
        let record = self
            .store
            .inspect_revision(proof.artifact_id, proof.revision)
            .map_err(storage)?;
        if self.key(REPORT, &cmd.report_id) != proof.artifact_id
            || cmd.artifact_revision != proof.revision
            || proof.source_kind != ProvenanceSourceKind::CallerAssertedOpaque
            || proof.source_triple != cmd.binding().map_err(|_| BAD_ENTRY)?
            || record.digest.to_hex() != cmd.execution.output_sha256
        {
            return Err(BAD_ENTRY);
        }
        Ok(())
    }

    fn winner(&self, id: ArtifactId, slot: u64) -> Result<(Command, ArtifactProvenanceReceipt)> {
        let proof = self.store.inspect_provenance(id, slot).map_err(storage)?;
        let key = hex::encode(proof.source_triple.source_a);
        let row = self.record(COMMAND, &key).map_err(required)?;
        let cmd = self.read_command(row.artifact_id)?;
        self.check_slot(&cmd, &proof)?;
        Ok((cmd, proof))
    }

    fn draft(&self, cmd: &Command) -> Result<Option<Value>> {
        let row = match self.record(REPORT, &cmd.report_id) {
            Ok(row) => row,
            Err("not_found") if cmd.artifact_revision == 1 => {
                return Ok(Some(cmd.draft("unknown")));
            }
            Err(e) => return Err(required(e)),
        };
        if row.head_revision < cmd.artifact_revision {
            return Ok(Some(cmd.draft("unknown")));
        }
        let proof = self
            .store
            .inspect_provenance(row.artifact_id, cmd.artifact_revision)
            .map_err(storage)?;
        if hex::encode(proof.source_triple.source_a) != cmd.command_id {
            self.winner(row.artifact_id, cmd.artifact_revision)?;
            return Ok(Some(cmd.draft("conflict")));
        }
        self.check_slot(cmd, &proof)?;
        Ok(None)
    }

    // Only an explicit reconciliation can load a creation candidate. A
    // legacy reservation with no candidate stays unknown and query-only.
    fn candidate(&self, cmd: &Command) -> Result<Option<Document>> {
        let binding = cmd.binding()?;
        let name = binding.source_digest.to_hex();
        let row = match self.record(CANDIDATE, &name) {
            Ok(row) => row,
            Err("not_found") => return Ok(None),
            Err(e) => return Err(e),
        };
        let proof = self
            .store
            .inspect_provenance(row.artifact_id, 1)
            .map_err(storage)?;
        if row.head_revision != 1
            || row
                .head_digest
                .is_none_or(|d| d.to_hex() != cmd.execution.output_sha256)
            || proof.source_kind != ProvenanceSourceKind::CallerAssertedOpaque
            || proof.source_triple != binding
        {
            return Err(BAD_ENTRY);
        }
        let bytes = self.bytes(row.artifact_id, 1, INPUT_LIMIT as u64)?;
        Ok(Some(cmd.document(&bytes)?))
    }

    fn reconcile(&self, cmd: &Command, draft: &mut Value) -> Result<()> {
        let unknown = draft["state"] == "unknown";
        if let Some(edit) = &cmd.edit {
            if !unknown {
                return Ok(());
            }
            let (base, _) = self
                .read(&cmd.report_id, cmd.artifact_revision - 1)
                .map_err(required)?;
            let input = base.edit_input(edit).map_err(|_| BAD_ENTRY)?;
            let expected = base.report.edited(edit).map_err(|_| BAD_ENTRY)?;
            if digest(&input) != cmd.execution.input_sha256
                || digest(&encode(&expected)?) != cmd.sha256
                || expected.revision != cmd.revision
                || expected.counts() != (cmd.record_count, cmd.issue_count)
            {
                return Err(BAD_ENTRY);
            }
            draft["edit"] = json!(edit);
        } else if let Some(document) = self.candidate(cmd)? {
            draft["candidate"] = json!(document);
        } else {
            return Ok(());
        }
        if unknown {
            // The directory fence is still held. A missing head alone is
            // insufficient: a published slot beneath a torn pointer is not
            // recoverable as an interrupted proposal.
            let report = self.key(REPORT, &cmd.report_id);
            match self.store.inspect_revision(report, cmd.artifact_revision) {
                Err(ArtifactError::RevisionNotFound { .. }) => draft["canRecover"] = json!(true),
                Ok(_) => return Err(BAD_ENTRY),
                Err(e) => return Err(required(storage(e))),
            }
        }
        Ok(())
    }

    pub fn query(&self, command_id: &str, reconcile: bool) -> Result<Value> {
        hex_bytes::<16>(command_id)?;
        let cmd = self.read_command(self.record(COMMAND, command_id)?.artifact_id)?;
        if let Some(mut draft) = self.draft(&cmd)? {
            if reconcile {
                self.reconcile(&cmd, &mut draft)?;
            }
            return Ok(draft);
        }
        let (document, receipt) = self.read(&cmd.report_id, cmd.artifact_revision)?;
        Ok(
            json!({"state":"committed","reportId":cmd.report_id,"commandId":cmd.command_id,
            "document":document,"receipt":receipt}),
        )
    }

    pub fn dismiss(&self, command_id: &str) -> Result<()> {
        hex_bytes::<16>(command_id)?;
        let row = self.record(COMMAND, command_id)?;
        let cmd = self.read_command(row.artifact_id)?;
        if self
            .draft(&cmd)?
            .as_ref()
            .is_none_or(|draft| draft["state"] != "conflict")
        {
            return Err("conflict");
        }
        guard::blob(
            &self.root,
            ContentDigest::of_bytes(DISMISSED),
            DISMISSED.len() as u64,
        )?;
        let decision = self
            .store
            .put_revision(PutRevisionRequest {
                artifact_id: row.artifact_id,
                expected_head_revision: 1,
                bytes: DISMISSED,
                provenance: cmd.binding()?,
                created_at_ms: now()?,
            })
            .map_err(storage)?;
        if let PutRevisionDecision::Committed(record) = decision {
            witness::advance(&self.root, &self.store, record, Kind::Dismiss)?;
        }
        Ok(())
    }

    pub fn head(&self, report_id: &str) -> Result<u64> {
        validate_id(report_id)?;
        Ok(self.record(REPORT, report_id)?.head_revision)
    }

    pub fn read(&self, report_id: &str, slot: u64) -> Result<(Document, Value)> {
        let id = self.record(REPORT, report_id)?.artifact_id;
        let (cmd, proof) = self.winner(id, slot)?;
        let bytes = self.bytes(id, slot, INPUT_LIMIT as u64)?;
        let doc = cmd.document(&bytes)?;
        if doc.report.report_id != report_id {
            return Err(BAD_ENTRY);
        }
        Ok((doc, cmd.receipt(&proof)))
    }

    pub fn history(&self, report_id: &str, slot: u64) -> Result<(Vec<Value>, bool)> {
        let id = self.key(REPORT, report_id);
        let mut receipts = Vec::new();
        let mut incomplete = false;
        for index in (1..=slot).rev().take(30) {
            match self.winner(id, index) {
                Ok((cmd, proof)) => receipts.push(cmd.receipt(&proof)),
                Err(BAD_ENTRY) if index < slot => incomplete = true,
                Err(e) => return Err(e),
            }
        }
        Ok((receipts, incomplete))
    }

    fn list_entry(
        &self,
        row: &ArtifactRecord,
        reports: &mut Vec<Value>,
        drafts: &mut Vec<Value>,
    ) -> Result<()> {
        if !matches!(row.content_type.as_str(), REPORT | COMMAND) {
            // In particular, never load or expose creation candidates.
            return Ok(());
        }
        let id = row.artifact_id;
        let slot = row.head_revision;
        let revision = self.store.inspect_revision(id, slot).map_err(storage)?;
        if row.head_digest != Some(revision.digest) {
            return Err(BAD_ENTRY);
        }
        if row.content_type == REPORT {
            let (cmd, proof) = self.winner(id, slot)?;
            // The verified command binds both the summary and the output
            // digest. Verify the addressed bytes without parsing or returning
            // photo data in a listing.
            self.bytes(id, slot, INPUT_LIMIT as u64)?;
            reports.push(json!({"reportId":cmd.report_id,"revision":cmd.revision,"sha256":cmd.sha256,
                "updatedAtMs":proof.created_at_ms,"issueCount":cmd.issue_count,"recordCount":cmd.record_count}));
        } else {
            let cmd = self.read_command(id)?;
            if slot == 2 {
                let proof = self.store.inspect_provenance(id, 2).map_err(storage)?;
                if self.bytes(id, 2, MAX_COMMAND_BYTES)? != DISMISSED
                    || proof.source_kind != ProvenanceSourceKind::CallerAssertedOpaque
                    || proof.source_triple != cmd.binding()?
                {
                    return Err(BAD_ENTRY);
                }
            } else if slot != 1 {
                return Err(BAD_ENTRY);
            } else if let Some(draft) = self.draft(&cmd)? {
                // This page does not hold the publication fence. An unknown
                // here might still be in flight; it cannot invite recovery.
                drafts.push(draft);
            }
        }
        Ok(())
    }

    pub fn list(&self, grant: &impl Grant, after: Option<&str>) -> Result<Value> {
        let after = after
            .map(hex_bytes)
            .transpose()?
            .map(ArtifactId::from_bytes);
        let mut reports = Vec::new();
        let mut drafts = Vec::new();
        let mut unreadable = 0;
        grant.check()?;
        let rows = self
            .store
            .list_owned_artifacts(self.app, OWNER, after, PAGE, now()?)
            .map_err(storage)?;
        for row in &rows {
            grant.check()?;
            match self.list_entry(row, &mut reports, &mut drafts) {
                Ok(()) => (),
                Err(BAD_ENTRY) => unreadable += 1,
                Err(e) => return Err(e),
            }
        }
        reports.sort_by_key(|v| std::cmp::Reverse(v["updatedAtMs"].as_u64()));
        let mut result = json!({"reports":reports,"drafts":drafts});
        // Advance by the last *scanned* ID, even on a page containing only
        // hidden candidates, dismissed commands, or damaged entries.
        if rows.len() == PAGE {
            result["nextCursor"] = json!(hex::encode(rows[PAGE - 1].artifact_id.as_bytes()));
        }
        if unreadable > 0 {
            result["unreadable"] = json!(unreadable);
        }
        Ok(result)
    }
}
