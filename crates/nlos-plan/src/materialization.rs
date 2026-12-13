//! Lazy materialization gate for plan nodes (W31-A, B4-4; ADR-0016 G3;
//! v0.5 行 3650 `[PLAN-LAZY-001]`、行 4503 `[SCALE-MATERIALIZE-001]`).
//!
//! The gate is the bridge between the logical declaration surface
//! (`plan_nodes`, W28-A) and physical execution: a node may enter
//! `MATERIALIZING` only through a gate-approved materialization request.
//! The protocol is the ADR-0013 verify-then-commit shape across the
//! plan/task authorities:
//!
//! 1.  **Request** (readiness fact, plan authority):
//!     [`SqlitePlanAuthority::request_materialization`] verifies
//!     dependency readiness (every declared dependency of the node's
//!     pinned declared-revision shape must be `COMPLETED`), drives the
//!     node through the legal §25.2.1 edges
//!     (`DECLARED/BLOCKED_DEPENDENCY → ELIGIBLE → WAITING_RESOURCE`) as
//!     dense vouchers, and records one durable `PENDING` request,
//!     idempotent by key. Unmet dependencies fail typed
//!     ([`PlanStoreError::DependenciesNotReady`]); a `DECLARED` node is
//!     durably advanced to `BLOCKED_DEPENDENCY` on that path.
//! 2.  **Consult** (Task authority, `nlos-task` W31-A wiring): the
//!     consumption path
//!     (`SqliteTaskAuthority::answer_plan_materialization`) consults the
//!     existing `ScaleProfile` admission APIs (declared-TaskNode
//!     dimension + working-set dimension) and returns the admission
//!     facts or the typed denial.
//! 3.  **Resolve** (commit, plan authority):
//!     [`SqlitePlanAuthority::resolve_materialization`] commits the
//!     verdict. Readiness facts gate the approval commit, never the
//!     closure of the round: a rejection always records its typed
//!     reason and leaves the node `WAITING_*` — the materialization
//!     window shrinks, the plan does not fail (G3 falsification #2).
//!     An approval re-verifies the declared-revision fence and
//!     dependency readiness inside the commit transaction, then flips
//!     the node `WAITING_* → MATERIALIZING` and the request to
//!     `APPROVED` (admission facts recorded) in **one** transaction; a
//!     fenced approval — the node was reshaped in flight — closes the
//!     round as an explicit typed reshaped-revision rejection instead
//!     of erroring, so the `one_pending` gate face releases and the
//!     caller may open a fresh round against the new revision (the
//!     fence rides the DDL's fixed rejected-row shape as the
//!     `RESHAPED_REVISION_FENCE_PROFILE` rejection profile carrying
//!     the observed and current revisions).
//!
//! G3 falsification #1 (a node with unmet dependencies materializing
//! through any face) is closed at three layers: the typed request
//! refusal, the resolution-time re-verification, and the storage-layer
//! `plan_node_transitions_materializing_gated` trigger, which refuses
//! every `→ MATERIALIZING` voucher without an `APPROVED` request — the
//! raw `record_node_transition` face included.
//!
//! Honest scope (deferred, see the lane evidence): of the five G3
//! conditions only dependency readiness and Task admission are enforced
//! here; Namespace/ResourceContract/fanout remain declared digests until
//! their authorities land. The materialization controller policy
//! (priority/deadline/locality window shaping) is W31-F.

use nlos_types::{IdempotencyKey, ReceiptId, TaskNodeId, TaskPlanId};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::PlanStoreError;
use crate::model::{
    MATERIALIZATION_APPROVAL_KEY_DOMAIN, MATERIALIZATION_DRIVE_KEY_DOMAIN,
    MATERIALIZATION_REQUEST_ID_DOMAIN, MaterializationAdmission, MaterializationAdmissionVerdict,
    MaterializationApproval, MaterializationRejection, MaterializationRequest,
    MaterializationRequestDecision, MaterializationRequestRecord, MaterializationRequestStatus,
    MaterializationResolution, MaterializationResolutionDecision, NodeTransitionVoucher,
    PlanNodeRecord, PlanNodeState,
};
use crate::store::{
    SqlitePlanAuthority, decode_u64, derive_voucher_id, digest16, encode_u64, fixed16,
    load_plan_node,
};

/// One SQLite snapshot across *all* plans. Drive the covering state index
/// from the plan ids so an idle window need not scan the declared population.
/// The partial `one_pending` index excludes completed request history.
fn materialization_seats(connection: &Connection) -> Result<u64, PlanStoreError> {
    let seats = connection
        .prepare_cached(
            "SELECT (SELECT COUNT(*) FROM plans p CROSS JOIN plan_nodes n
                 WHERE n.plan_id = p.plan_id AND n.node_state IN (6, 7, 8, 10))
              + (SELECT COUNT(*) FROM plan_materialization_requests r
                 WHERE r.status = 1 AND NOT EXISTS (
                    SELECT 1 FROM plan_nodes n WHERE n.plan_id = r.plan_id
                    AND n.task_node_id = r.task_node_id AND n.node_state IN (6, 7, 8, 10)))",
        )?
        .query_row([], |row| row.get(0))?;
    decode_u64(seats)
}

const CANCELLED_PENDING: &str = "FROM plan_materialization_requests r
    WHERE r.status = 1 AND EXISTS (
        SELECT 1 FROM plan_nodes n
        WHERE n.plan_id = r.plan_id AND n.task_node_id = r.task_node_id AND n.node_state = 13
    )";

const CANCELLED_PROFILE: &str = "plan:cancelled";

impl MaterializationRequestRecord {
    /// The plan cancelled this gate round. The durable rejection layout
    /// has only two kinds, so this fence uses the reserved `plan:cancelled`
    /// profile, pinned revision and zero cap. It carries no capacity signal.
    #[must_use]
    pub fn is_cancelled_by_plan(&self) -> bool {
        matches!(
            &self.rejection,
            Some(MaterializationRejection::TaskNodeCapExceeded {
                profile_id, task_count, max_task_nodes: 0,
            }) if profile_id == CANCELLED_PROFILE && *task_count == self.observed_declared_revision
        )
    }
}

fn cancel_gate_round(
    transaction: &rusqlite::Transaction<'_>,
    record: &mut MaterializationRequestRecord,
    at_ms: u64,
) -> Result<bool, PlanStoreError> {
    // Read the immutable cancellation voucher. Residency and pin changes
    // can subsequently overwrite the node's generic updated_at_ms.
    let cancelled_at = transaction.query_row(
        "SELECT transitioned_at_ms FROM plan_node_transitions
         WHERE plan_id = ?1 AND task_node_id = ?2 AND to_state = 13
         ORDER BY transition_seq DESC LIMIT 1",
        params![
            record.plan_id.as_bytes().as_slice(),
            record.node_id.as_bytes().as_slice()
        ],
        |row| row.get(0),
    )?;
    if at_ms < record.requested_at_ms.max(decode_u64(cancelled_at)?) {
        // Retain the seat until an issued wall reading covers both facts.
        return Ok(false);
    }
    let reason = MaterializationRejection::TaskNodeCapExceeded {
        profile_id: CANCELLED_PROFILE.to_owned(),
        task_count: record.observed_declared_revision,
        max_task_nodes: 0,
    };
    apply_rejection(transaction, record, &reason, at_ms)?;
    Ok(true)
}

impl SqlitePlanAuthority {
    /// Counts distinct nodes holding a window seat in this store. A
    /// rehydrating node keeps the same seat while its gate is pending.
    ///
    /// # Errors
    ///
    /// Fails on storage failure.
    pub fn inspect_materialization_seats(&self) -> Result<u64, PlanStoreError> {
        let connection = self.lock()?;
        materialization_seats(&connection)
    }

    /// A selection report can outlive the round it names. Revalidate
    /// the pending identity before invoking the external Task consult.
    /// Resolution rechecks cancellation under the writer transaction.
    pub(crate) fn can_adopt_materialization(
        &self,
        plan_id: TaskPlanId,
        node_id: TaskNodeId,
        key: IdempotencyKey,
        at_ms: u64,
    ) -> Result<bool, PlanStoreError> {
        let state = {
            // Decode both durable records in one read snapshot. A stale
            // report is harmless, but corrupt rows must not reach Task.
            let mut connection = self.lock()?;
            let snapshot = connection.transaction()?;
            let pending = load_pending_request_for_node(&snapshot, plan_id, node_id)?;
            if pending.is_none_or(|record| record.idempotency_key != key) {
                return Ok(false);
            }
            let node = load_plan_node(&snapshot, plan_id, node_id)?
                .ok_or(PlanStoreError::CorruptRecord("pending node missing"))?;
            snapshot.commit()?;
            node.state
        };
        if state == PlanNodeState::Cancelled {
            self.close_cancelled_materializations(at_ms)?;
            return Ok(false);
        }
        Ok(true)
    }

    /// Whether cancellation overtook any gate round. The driver only issues
    /// a durable wall reading when there is actual reconciliation work.
    ///
    /// # Errors
    ///
    /// Fails on storage failure.
    pub fn has_cancelled_materializations(&self) -> Result<bool, PlanStoreError> {
        let connection = self.lock()?;
        Ok(connection
            .prepare_cached(&format!("SELECT EXISTS(SELECT 1 {CANCELLED_PENDING})"))?
            .query_row([], |row| row.get(0))?)
    }

    /// Closes pending rounds on cancelled nodes, including those left by
    /// an earlier driver. Recheck under the write transaction. Like the
    /// revision fence, cancellation uses a reserved plan profile in the
    /// existing rejection shape. No Task denial or window shrink occurred.
    ///
    /// # Errors
    ///
    /// Fails on storage failure or corrupt durable rows.
    pub fn close_cancelled_materializations(&self, at_ms: u64) -> Result<(), PlanStoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rows = transaction
            .prepare(&format!("SELECT {REQUEST_COLUMNS} {CANCELLED_PENDING}"))?
            .query_map([], raw_request_row)?
            .collect::<Result<Vec<_>, _>>()?;
        for row in rows {
            let mut record = decode_request_row(row)?;
            cancel_gate_round(&transaction, &mut record, at_ms)?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Opens one materialization gate round for a node (ADR-0013
    /// readiness half). See the [module documentation](self) for the
    /// full protocol.
    ///
    /// # Errors
    ///
    /// Fails typed on unknown nodes, unmet dependencies
    /// ([`PlanStoreError::DependenciesNotReady`]), nodes that cannot
    /// await materialization (past the boundary or terminal,
    /// [`PlanStoreError::NodeNotAwaitingMaterialization`]), a concurrent
    /// pending request
    /// ([`PlanStoreError::MaterializationRequestAlreadyPending`]),
    /// idempotency rebinding, or storage failure.
    #[allow(clippy::needless_pass_by_value)] // The owned request is the caller's exactly-once intent (house API shape).
    pub fn request_materialization(
        &self,
        request: MaterializationRequest,
    ) -> Result<MaterializationRequestDecision, PlanStoreError> {
        self.request_materialization_in_window(&request, None)?
            .ok_or(PlanStoreError::CorruptRecord(
                "unbounded gate refused a window seat",
            ))
    }

    /// A scheduler's selection can race a second driver, a restarted
    /// worker or a window change. Check the live bound inside the very
    /// transaction which reserves a seat, after the replay check. A
    /// full window permits only a rehydrating node reusing its seat.
    pub(crate) fn request_materialization_in_window(
        &self,
        request: &MaterializationRequest,
        window: Option<u64>,
    ) -> Result<Option<MaterializationRequestDecision>, PlanStoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        if let Some(existing) = load_request_by_key(&transaction, request.idempotency_key)? {
            if existing.plan_id != request.plan_id
                || existing.node_id != request.node_id
                || existing.requested_at_ms != request.requested_at_ms
            {
                return Err(PlanStoreError::IdempotencyConflict);
            }
            transaction.commit()?;
            return Ok(Some(MaterializationRequestDecision::Replayed(existing)));
        }
        let node = load_plan_node(&transaction, request.plan_id, request.node_id)?.ok_or(
            PlanStoreError::NodeNotFound {
                plan_id: request.plan_id,
                node_id: request.node_id,
            },
        )?;
        if let Some(window) = window {
            let occupied = materialization_seats(&transaction)?;
            if occupied > window
                || (occupied == window && node.state != PlanNodeState::Rehydrating)
                || window == 0
            {
                return Ok(None);
            }
        }
        if let Some(pending) =
            load_pending_request_for_node(&transaction, request.plan_id, request.node_id)?
        {
            return Err(PlanStoreError::MaterializationRequestAlreadyPending {
                // The in-flight key is part of the diagnostic, not the
                // caller's identity.
                node_id: pending.node_id,
                #[allow(clippy::redundant_field_names)]
                pending_key: pending.idempotency_key,
            });
        }
        if request.requested_at_ms < node.first_declared_at_ms {
            return Err(PlanStoreError::InvalidRequest {
                reason: "materialization request precedes the node's first declaration",
            });
        }

        let unresolved = unresolved_dependencies(&transaction, &node)?;
        if !unresolved.is_empty() {
            // The blocked fact is durable: a DECLARED node advances to
            // BLOCKED_DEPENDENCY before the typed refusal. The blocked
            // voucher consumes a drive step *outside* the readiness
            // ladder: a same-key retry once the dependencies complete
            // must find steps 1 and 2 unconsumed (the original defect
            // consumed step 1 here without recording a request row, so
            // the retry's BLOCKED_DEPENDENCY → ELIGIBLE voucher collided
            // on the global idempotency-key UNIQUE constraint and the
            // node could never materialize under that key again).
            let mut node = node;
            if node.state == PlanNodeState::Declared {
                let key = drive_key(request.idempotency_key, BLOCKED_DEPENDENCY_DRIVE_STEP);
                drive_transition(
                    &transaction,
                    &mut node,
                    PlanNodeState::BlockedDependency,
                    key,
                    request.requested_at_ms,
                )?;
            }
            transaction.commit()?;
            return Err(PlanStoreError::DependenciesNotReady {
                node_id: request.node_id,
                unresolved,
            });
        }

        let mut node = node;
        match node.state {
            PlanNodeState::Declared | PlanNodeState::BlockedDependency => {
                drive_transition(
                    &transaction,
                    &mut node,
                    PlanNodeState::Eligible,
                    drive_key(request.idempotency_key, 1),
                    request.requested_at_ms,
                )?;
                drive_transition(
                    &transaction,
                    &mut node,
                    PlanNodeState::WaitingResource,
                    drive_key(request.idempotency_key, 2),
                    request.requested_at_ms,
                )?;
            }
            PlanNodeState::Eligible => {
                drive_transition(
                    &transaction,
                    &mut node,
                    PlanNodeState::WaitingResource,
                    drive_key(request.idempotency_key, 1),
                    request.requested_at_ms,
                )?;
            }
            PlanNodeState::WaitingAuthorization
            | PlanNodeState::WaitingResource
            | PlanNodeState::Rehydrating => {}
            current => {
                return Err(PlanStoreError::NodeNotAwaitingMaterialization {
                    node_id: request.node_id,
                    current,
                });
            }
        }

        let record = insert_pending_request(&transaction, request, node.declared_revision)?;
        transaction.commit()?;
        Ok(Some(MaterializationRequestDecision::Requested(record)))
    }

    /// Resolves one pending materialization request with the Task-side
    /// admission verdict (ADR-0013 commit half). A durable cancellation
    /// takes precedence over either verdict. An earlier wall stamp leaves
    /// the round pending for later reconciliation. Otherwise a rejection
    /// verdict always commits its typed reason (whatever the node's
    /// declared revision or dependencies look like at commit time), and
    /// an approval verdict whose declared-revision fence mismatches (the
    /// node was reshaped in flight) closes the round as an explicit
    /// typed reshaped-revision rejection — leaving it `PENDING` would
    /// seal the node's gate face forever (`one_pending`) and hold a
    /// scheduler seat. Either way the node stays `WAITING_*` (the
    /// window shrinks, the plan does not fail) and a fresh round may be
    /// requested against the new revision. An un-fenced approval
    /// re-verifies dependency readiness inside the commit transaction
    /// and commits the request row and the `WAITING_* → MATERIALIZING`
    /// voucher in one transaction. Replays return the original outcome;
    /// a different verdict or timestamp on a resolved request is a
    /// typed idempotency conflict.
    ///
    /// # Errors
    ///
    /// Fails typed on unknown request keys
    /// ([`PlanStoreError::MaterializationRequestNotFound`]), unmet
    /// dependencies at approval commit time, nodes no longer awaiting
    /// materialization, idempotency rebinding, or storage failure.
    pub fn resolve_materialization(
        &self,
        resolution: MaterializationResolution,
    ) -> Result<MaterializationResolutionDecision, PlanStoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let existing = load_request_by_key(&transaction, resolution.request_key)?.ok_or(
            PlanStoreError::MaterializationRequestNotFound(resolution.request_key),
        )?;
        if existing.status != MaterializationRequestStatus::Pending {
            if resolution_matches_record(&resolution, &existing) {
                let replayed = replay_resolved(&transaction, existing)?;
                transaction.commit()?;
                return Ok(replayed);
            }
            return Err(PlanStoreError::IdempotencyConflict);
        }
        if resolution.resolved_at_ms < existing.requested_at_ms {
            return Err(PlanStoreError::InvalidRequest {
                reason: "materialization resolution precedes its request",
            });
        }

        let node = load_plan_node(&transaction, existing.plan_id, existing.node_id)?.ok_or(
            PlanStoreError::NodeNotFound {
                plan_id: existing.plan_id,
                node_id: existing.node_id,
            },
        )?;

        if node.state == PlanNodeState::Cancelled {
            let mut record = existing;
            if !cancel_gate_round(&transaction, &mut record, resolution.resolved_at_ms)? {
                return Err(PlanStoreError::InvalidRequest {
                    reason: "materialization resolution precedes cancellation",
                });
            }
            transaction.commit()?;
            return Ok(MaterializationResolutionDecision::Rejected(record));
        }

        match resolution.verdict {
            MaterializationAdmissionVerdict::Approved(admission) => {
                if node.declared_revision != existing.observed_declared_revision {
                    // The fence: the pinned declared-revision shape is
                    // gone, so this approval can never commit. But the
                    // verdict must still close the round — a `PENDING`
                    // row would hold the `one_pending` face (and a
                    // scheduler seat) forever. Resolve it as an
                    // explicit typed rejection: the node stays
                    // `WAITING_*`, the plan does not fail, and a fresh
                    // round may open against the new revision.
                    let reason = reshaped_revision_rejection(
                        existing.observed_declared_revision,
                        node.declared_revision,
                    );
                    let mut record = existing;
                    apply_rejection(
                        &transaction,
                        &mut record,
                        &reason,
                        resolution.resolved_at_ms,
                    )?;
                    transaction.commit()?;
                    return Ok(MaterializationResolutionDecision::Rejected(record));
                }
                let unresolved = unresolved_dependencies(&transaction, &node)?;
                if !unresolved.is_empty() {
                    return Err(PlanStoreError::DependenciesNotReady {
                        node_id: existing.node_id,
                        unresolved,
                    });
                }
                if !matches!(
                    node.state,
                    PlanNodeState::WaitingAuthorization
                        | PlanNodeState::WaitingResource
                        | PlanNodeState::Rehydrating
                ) {
                    return Err(PlanStoreError::NodeNotAwaitingMaterialization {
                        node_id: existing.node_id,
                        current: node.state,
                    });
                }
                // Order matters: the request row must read APPROVED
                // before the voucher insert, because the storage-layer
                // materializing gate consults it.
                let approval_key = approval_key(resolution.request_key);
                let voucher_id =
                    derive_voucher_id(approval_key, node.node_id, PlanNodeState::Materializing);
                let mut record = existing;
                apply_approval(
                    &transaction,
                    &mut record,
                    &admission,
                    voucher_id,
                    resolution.resolved_at_ms,
                )?;
                let mut node = node;
                let voucher = drive_transition(
                    &transaction,
                    &mut node,
                    PlanNodeState::Materializing,
                    approval_key,
                    resolution.resolved_at_ms,
                )?;
                debug_assert_eq!(voucher.voucher_id, voucher_id);
                transaction.commit()?;
                let approval = MaterializationApproval {
                    request: record,
                    voucher,
                };
                Ok(MaterializationResolutionDecision::Approved(approval))
            }
            MaterializationAdmissionVerdict::Rejected(reason) => {
                reject_admission(transaction, existing, &reason, resolution.resolved_at_ms)
            }
        }
    }

    /// Reads one materialization request by its exactly-once key,
    /// `None` when absent.
    ///
    /// # Errors
    ///
    /// Fails on storage failure or a corrupt row.
    pub fn inspect_materialization_request(
        &self,
        idempotency_key: IdempotencyKey,
    ) -> Result<Option<MaterializationRequestRecord>, PlanStoreError> {
        let connection = self.lock()?;
        load_request_by_key(&connection, idempotency_key)
    }

    /// Lists one node's materialization request history in
    /// `(requested_at_ms, rowid)` order.
    ///
    /// # Errors
    ///
    /// Fails typed when the node does not exist, or on storage failure.
    pub fn inspect_node_materialization_requests(
        &self,
        plan_id: TaskPlanId,
        node_id: TaskNodeId,
    ) -> Result<Vec<MaterializationRequestRecord>, PlanStoreError> {
        let connection = self.lock()?;
        if load_plan_node(&connection, plan_id, node_id)?.is_none() {
            return Err(PlanStoreError::NodeNotFound { plan_id, node_id });
        }
        let mut statement = connection.prepare(
            "SELECT request_id, idempotency_key, plan_id, task_node_id,
                    observed_declared_revision, status,
                    admission_profile, admitted_task_nodes, admitted_active_working_set,
                    approved_voucher_id, rejection_kind, rejection_profile,
                    rejection_observed, rejection_cap,
                    requested_at_ms, resolved_at_ms
             FROM plan_materialization_requests
             WHERE plan_id = ?1 AND task_node_id = ?2
             ORDER BY requested_at_ms, rowid",
        )?;
        let rows = statement.query_map(
            params![plan_id.as_bytes().as_slice(), node_id.as_bytes().as_slice()],
            raw_request_row,
        )?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(PlanStoreError::from)?
            .into_iter()
            .map(decode_request_row)
            .collect()
    }

    /// Store-wide persisted declared-TaskNode count (the ADR-0016 决定 4
    /// dimension read face the Task-side materialization consult
    /// consumes; every declared node of every plan), excluding terminal
    /// tombstone rows: `plan_nodes` rows are undeletable lifetime
    /// metadata, and a terminal node (`COMPLETED`/`FAILED`/`CANCELLED`)
    /// has no outgoing §25.2.1 edge, so it can never again await or hold
    /// materialization — counting it would let dead nodes permanently
    /// occupy the declared-TaskNode admission dimension. Non-terminal
    /// rows (including `EVICTED`, which can re-enter
    /// `REHYDRATING → MATERIALIZING`) keep counting; the DDL still
    /// never deletes a row.
    ///
    /// # Errors
    ///
    /// Fails on storage failure.
    pub fn inspect_declared_task_node_count(&self) -> Result<u64, PlanStoreError> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            &format!(
                "SELECT COUNT(*) FROM plan_nodes
                 WHERE node_state NOT IN ({})",
                PlanNodeState::TERMINAL_TOMBSTONE_EXCLUSION
            ),
            [],
            |row| row.get(0),
        )?;
        decode_u64(count)
    }
}

// ---------------------------------------------------------------------------
// in-transaction write helpers
// ---------------------------------------------------------------------------

/// Records one §25.2.1 voucher and advances the node row, mirroring
/// `record_node_transition`'s durable writes inside an already-open
/// gate transaction. `node` is advanced in place so callers can chain
/// driving steps.
fn drive_transition(
    transaction: &rusqlite::Transaction<'_>,
    node: &mut PlanNodeRecord,
    to_state: PlanNodeState,
    voucher_key: IdempotencyKey,
    at_ms: u64,
) -> Result<NodeTransitionVoucher, PlanStoreError> {
    let from_state = node.state;
    debug_assert!(PlanNodeState::transition_is_legal(from_state, to_state));
    let transition_seq = node.transition_count + 1;
    let voucher_id = derive_voucher_id(voucher_key, node.node_id, to_state);
    transaction.execute(
        "INSERT INTO plan_node_transitions (
            voucher_id, idempotency_key, plan_id, task_node_id, transition_seq,
            from_state, to_state, observed_revision, transitioned_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            voucher_id.as_bytes().as_slice(),
            voucher_key.as_bytes().as_slice(),
            node.plan_id.as_bytes().as_slice(),
            node.node_id.as_bytes().as_slice(),
            encode_u64(transition_seq)?,
            crate::model::encode_state(from_state),
            crate::model::encode_state(to_state),
            encode_u64(node.declared_revision)?,
            encode_u64(at_ms)?,
        ],
    )?;
    transaction.execute(
        "UPDATE plan_nodes
         SET node_state = ?3, transition_count = ?4, updated_at_ms = ?5
         WHERE plan_id = ?1 AND task_node_id = ?2",
        params![
            node.plan_id.as_bytes().as_slice(),
            node.node_id.as_bytes().as_slice(),
            crate::model::encode_state(to_state),
            encode_u64(transition_seq)?,
            encode_u64(at_ms)?,
        ],
    )?;
    node.state = to_state;
    node.transition_count = transition_seq;
    node.updated_at_ms = at_ms;
    Ok(NodeTransitionVoucher {
        voucher_id,
        plan_id: node.plan_id,
        node_id: node.node_id,
        transition_seq,
        from_state,
        to_state,
        observed_revision: node.declared_revision,
        idempotency_key: voucher_key,
        transitioned_at_ms: at_ms,
    })
}

fn insert_pending_request(
    transaction: &rusqlite::Transaction<'_>,
    request: &MaterializationRequest,
    observed_declared_revision: u64,
) -> Result<MaterializationRequestRecord, PlanStoreError> {
    let request_id = ReceiptId::from_bytes(digest16(
        MATERIALIZATION_REQUEST_ID_DOMAIN,
        &[request.idempotency_key.as_bytes()],
    ));
    transaction.execute(
        "INSERT INTO plan_materialization_requests (
            request_id, idempotency_key, plan_id, task_node_id,
            observed_declared_revision, status,
            requested_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
        params![
            request_id.as_bytes().as_slice(),
            request.idempotency_key.as_bytes().as_slice(),
            request.plan_id.as_bytes().as_slice(),
            request.node_id.as_bytes().as_slice(),
            encode_u64(observed_declared_revision)?,
            encode_u64(request.requested_at_ms)?,
        ],
    )?;
    Ok(MaterializationRequestRecord {
        request_id,
        plan_id: request.plan_id,
        node_id: request.node_id,
        idempotency_key: request.idempotency_key,
        observed_declared_revision,
        status: MaterializationRequestStatus::Pending,
        admission: None,
        rejection: None,
        approved_voucher_id: None,
        requested_at_ms: request.requested_at_ms,
        resolved_at_ms: None,
    })
}

/// Writes the `APPROVED` resolution columns. Called before the voucher
/// insert so the storage-layer materializing gate observes the approved
/// row.
fn apply_approval(
    transaction: &rusqlite::Transaction<'_>,
    record: &mut MaterializationRequestRecord,
    admission: &MaterializationAdmission,
    voucher_id: ReceiptId,
    resolved_at_ms: u64,
) -> Result<(), PlanStoreError> {
    transaction.execute(
        "UPDATE plan_materialization_requests
         SET status = 2, admission_profile = ?3, admitted_task_nodes = ?4,
             admitted_active_working_set = ?5, approved_voucher_id = ?6,
             resolved_at_ms = ?7
         WHERE request_id = ?1 AND idempotency_key = ?2",
        params![
            record.request_id.as_bytes().as_slice(),
            record.idempotency_key.as_bytes().as_slice(),
            admission.profile_id,
            encode_u64(admission.projected_task_nodes)?,
            encode_u64(admission.projected_active_working_set)?,
            voucher_id.as_bytes().as_slice(),
            encode_u64(resolved_at_ms)?,
        ],
    )?;
    record.status = MaterializationRequestStatus::Approved;
    record.admission = Some(admission.clone());
    record.approved_voucher_id = Some(voucher_id);
    record.resolved_at_ms = Some(resolved_at_ms);
    Ok(())
}

/// A Task denial always closes a live round, even across a reshape.
/// The cancellation marker is reserved for the plan's own durable fence.
fn reject_admission(
    transaction: rusqlite::Transaction<'_>,
    mut record: MaterializationRequestRecord,
    reason: &MaterializationRejection,
    at_ms: u64,
) -> Result<MaterializationResolutionDecision, PlanStoreError> {
    if matches!(reason, MaterializationRejection::TaskNodeCapExceeded { profile_id, .. }
        if profile_id == CANCELLED_PROFILE)
    {
        return Err(PlanStoreError::InvalidRequest {
            reason: "only plan cancellation can close a round as cancelled",
        });
    }
    apply_rejection(&transaction, &mut record, reason, at_ms)?;
    transaction.commit()?;
    Ok(MaterializationResolutionDecision::Rejected(record))
}

fn apply_rejection(
    transaction: &rusqlite::Transaction<'_>,
    record: &mut MaterializationRequestRecord,
    reason: &MaterializationRejection,
    resolved_at_ms: u64,
) -> Result<(), PlanStoreError> {
    let (kind, profile, observed, cap) = match reason {
        MaterializationRejection::WorkingSetFull {
            profile_id,
            active_count,
            max_active_working_set,
        } => (
            1_i64,
            profile_id.clone(),
            *active_count,
            *max_active_working_set,
        ),
        MaterializationRejection::TaskNodeCapExceeded {
            profile_id,
            task_count,
            max_task_nodes,
        } => (2_i64, profile_id.clone(), *task_count, *max_task_nodes),
    };
    transaction.execute(
        "UPDATE plan_materialization_requests
         SET status = 3, rejection_kind = ?3, rejection_profile = ?4,
             rejection_observed = ?5, rejection_cap = ?6, resolved_at_ms = ?7
         WHERE request_id = ?1 AND idempotency_key = ?2",
        params![
            record.request_id.as_bytes().as_slice(),
            record.idempotency_key.as_bytes().as_slice(),
            kind,
            profile,
            encode_u64(observed)?,
            encode_u64(cap)?,
            encode_u64(resolved_at_ms)?,
        ],
    )?;
    record.status = MaterializationRequestStatus::Rejected;
    record.rejection = Some(reason.clone());
    record.resolved_at_ms = Some(resolved_at_ms);
    Ok(())
}

// ---------------------------------------------------------------------------
// reshaped-revision fence rejection (verdict-order fix, deep-audit/30)
// ---------------------------------------------------------------------------

/// The rejection-profile marker for a round closed by the
/// declared-revision fence rather than by a Task-side admission denial.
///
/// The `plan_materialization_requests` DDL fixes the rejected-row shape
/// to the two admission kinds (`rejection_kind IN (1, 2)` with
/// profile/observed/cap), and the write set of this lane may not change
/// the schema or the model — so the fence rides that shape: the profile
/// marks the cause, the observed slot carries the request's pinned
/// `observed_declared_revision`, and the cap slot carries the node's
/// current `declared_revision` (the `expected`/`current` pair of the
/// fence fact).
const RESHAPED_REVISION_FENCE_PROFILE: &str = "plan:reshaped-declared-revision";

/// The typed rejection a fenced approval resolves as: the round is
/// closed (releasing `one_pending` and the scheduler seat), the node
/// stays `WAITING_*`, and the revision pair survives the durable
/// readback.
fn reshaped_revision_rejection(observed: u64, current: u64) -> MaterializationRejection {
    MaterializationRejection::TaskNodeCapExceeded {
        profile_id: RESHAPED_REVISION_FENCE_PROFILE.to_string(),
        task_count: observed,
        max_task_nodes: current,
    }
}

/// Whether a resolved record's rejection is the reshaped-revision fence
/// (the deterministic conversion an approval verdict undergoes on a
/// fenced round), so the very same approval replays as that committed
/// outcome instead of an idempotency conflict.
fn is_reshaped_revision_fence(record: &MaterializationRequestRecord) -> bool {
    matches!(
        &record.rejection,
        Some(MaterializationRejection::TaskNodeCapExceeded { profile_id, .. })
            if profile_id == RESHAPED_REVISION_FENCE_PROFILE
    )
}

// ---------------------------------------------------------------------------
// readiness verification (pure over the durable rows)
// ---------------------------------------------------------------------------

/// The node's declared dependencies (from its pinned declared-revision
/// shape) whose durable state is not `COMPLETED`.
///
/// One joined query fetches every dependency's durable state (the
/// per-dependency `load_plan_node` round-trips were an N+1 the
/// scheduler's select scan multiplied per candidate per pass); a
/// dependency row missing from `plan_nodes` fails closed exactly like
/// the per-node loads did.
pub(crate) fn unresolved_dependencies(
    connection: &Connection,
    node: &PlanNodeRecord,
) -> Result<Vec<TaskNodeId>, PlanStoreError> {
    let mut statement = connection.prepare(
        "SELECT edges.dependency_node_id, nodes.node_state
         FROM plan_revision_edges AS edges
         LEFT JOIN plan_nodes AS nodes
           ON nodes.plan_id = edges.plan_id
          AND nodes.task_node_id = edges.dependency_node_id
         WHERE edges.plan_id = ?1 AND edges.revision = ?2
           AND edges.dependent_node_id = ?3
         ORDER BY edges.dependency_node_id",
    )?;
    let rows = statement
        .query_map(
            params![
                node.plan_id.as_bytes().as_slice(),
                encode_u64(node.declared_revision)?,
                node.node_id.as_bytes().as_slice(),
            ],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, Option<i64>>(1)?)),
        )?
        .collect::<Result<Vec<_>, _>>()
        .map_err(PlanStoreError::from)?;
    let mut unresolved = Vec::new();
    for (bytes, state) in rows {
        let dependency_id = TaskNodeId::from_bytes(fixed16(bytes, "dependency node id")?);
        let state = state.ok_or(PlanStoreError::CorruptRecord("dependency node row missing"))?;
        if crate::model::decode_state(state)? != PlanNodeState::Completed {
            unresolved.push(dependency_id);
        }
    }
    Ok(unresolved)
}

// ---------------------------------------------------------------------------
// key derivation and replay matching (pure)
// ---------------------------------------------------------------------------

/// The drive-key step the blocked-dependency fact consumes. Steps 1
/// and 2 are the readiness ladder (`DECLARED/BLOCKED_DEPENDENCY →
/// ELIGIBLE → WAITING_RESOURCE`, at most one voucher per step — the
/// state machine guards re-entry); step 3 sits *outside* that ladder
/// so the blocked voucher can never collide with a later same-key
/// readiness drive.
const BLOCKED_DEPENDENCY_DRIVE_STEP: u8 = 3;

fn drive_key(request_key: IdempotencyKey, step: u8) -> IdempotencyKey {
    IdempotencyKey::from_bytes(digest16(
        MATERIALIZATION_DRIVE_KEY_DOMAIN,
        &[request_key.as_bytes(), &[step]],
    ))
}

fn approval_key(request_key: IdempotencyKey) -> IdempotencyKey {
    IdempotencyKey::from_bytes(digest16(
        MATERIALIZATION_APPROVAL_KEY_DOMAIN,
        &[request_key.as_bytes()],
    ))
}

/// Whether a presented resolution byte-matches a resolved record's
/// durable outcome (the replay predicate).
fn resolution_matches_record(
    resolution: &MaterializationResolution,
    record: &MaterializationRequestRecord,
) -> bool {
    if resolution.resolved_at_ms != record.resolved_at_ms.unwrap_or(0) {
        return false;
    }
    if record.is_cancelled_by_plan() {
        // Both original verdicts would hit the same cancellation fence.
        return true;
    }
    match &resolution.verdict {
        MaterializationAdmissionVerdict::Approved(admission) => {
            (record.status == MaterializationRequestStatus::Approved
                && record.admission.as_ref() == Some(admission))
                // An approval that landed as a fence conversion replays
                // as that conversion's committed outcome.
                || is_reshaped_revision_fence(record)
        }
        MaterializationAdmissionVerdict::Rejected(reason) => {
            record.status == MaterializationRequestStatus::Rejected
                && record.rejection.as_ref() == Some(reason)
        }
    }
}

fn replay_resolved(
    connection: &Connection,
    record: MaterializationRequestRecord,
) -> Result<MaterializationResolutionDecision, PlanStoreError> {
    match record.status {
        MaterializationRequestStatus::Approved => {
            let voucher_id = record
                .approved_voucher_id
                .ok_or(PlanStoreError::CorruptRecord(
                    "approved materialization request has no voucher",
                ))?;
            let voucher = load_voucher_by_id(connection, voucher_id)?.ok_or(
                PlanStoreError::CorruptRecord("approved materialization voucher missing"),
            )?;
            Ok(MaterializationResolutionDecision::ReplayedApproved(
                MaterializationApproval {
                    request: record,
                    voucher,
                },
            ))
        }
        MaterializationRequestStatus::Rejected => {
            Ok(MaterializationResolutionDecision::ReplayedRejected(record))
        }
        MaterializationRequestStatus::Pending => Err(PlanStoreError::CorruptRecord(
            "replay of a pending materialization request",
        )),
    }
}

// ---------------------------------------------------------------------------
// durable row helpers
// ---------------------------------------------------------------------------

type RequestRow = (
    Vec<u8>,
    Vec<u8>,
    Vec<u8>,
    Vec<u8>,
    i64,
    i64,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<Vec<u8>>,
    i64,
    Option<String>,
    Option<i64>,
    Option<i64>,
    i64,
    Option<i64>,
);

pub(crate) fn raw_request_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RequestRow> {
    Ok((
        row.get::<_, Vec<u8>>(0)?,
        row.get::<_, Vec<u8>>(1)?,
        row.get::<_, Vec<u8>>(2)?,
        row.get::<_, Vec<u8>>(3)?,
        row.get::<_, i64>(4)?,
        row.get::<_, i64>(5)?,
        row.get::<_, Option<String>>(6)?,
        row.get::<_, Option<i64>>(7)?,
        row.get::<_, Option<i64>>(8)?,
        row.get::<_, Option<Vec<u8>>>(9)?,
        row.get::<_, i64>(10)?,
        row.get::<_, Option<String>>(11)?,
        row.get::<_, Option<i64>>(12)?,
        row.get::<_, Option<i64>>(13)?,
        row.get::<_, i64>(14)?,
        row.get::<_, Option<i64>>(15)?,
    ))
}

pub(crate) fn decode_request_row(
    row: RequestRow,
) -> Result<MaterializationRequestRecord, PlanStoreError> {
    let status = MaterializationRequestStatus::decode(row.5)?;
    let admission = match (&row.6, row.7, row.8) {
        (Some(profile), Some(task_nodes), Some(working_set)) => Some(MaterializationAdmission {
            profile_id: profile.clone(),
            projected_task_nodes: decode_u64(task_nodes)?,
            projected_active_working_set: decode_u64(working_set)?,
        }),
        (None, None, None) => None,
        _ => {
            return Err(PlanStoreError::CorruptRecord(
                "materialization admission facts shape",
            ));
        }
    };
    let rejection = match (row.10, &row.11, row.12, row.13) {
        (0, None, None, None) => None,
        (1, Some(profile), Some(observed), Some(cap)) => {
            Some(MaterializationRejection::WorkingSetFull {
                profile_id: profile.clone(),
                active_count: decode_u64(observed)?,
                max_active_working_set: decode_u64(cap)?,
            })
        }
        (2, Some(profile), Some(observed), Some(cap)) => {
            Some(MaterializationRejection::TaskNodeCapExceeded {
                profile_id: profile.clone(),
                task_count: decode_u64(observed)?,
                max_task_nodes: decode_u64(cap)?,
            })
        }
        _ => {
            return Err(PlanStoreError::CorruptRecord(
                "materialization rejection shape",
            ));
        }
    };
    Ok(MaterializationRequestRecord {
        request_id: ReceiptId::from_bytes(fixed16(row.0, "materialization request id")?),
        plan_id: TaskPlanId::from_bytes(fixed16(row.2, "materialization plan id")?),
        node_id: TaskNodeId::from_bytes(fixed16(row.3, "materialization node id")?),
        idempotency_key: IdempotencyKey::from_bytes(fixed16(
            row.1,
            "materialization idempotency key",
        )?),
        observed_declared_revision: decode_u64(row.4)?,
        status,
        admission,
        rejection,
        approved_voucher_id: match row.9 {
            Some(bytes) => Some(ReceiptId::from_bytes(fixed16(
                bytes,
                "approval voucher id",
            )?)),
            None => None,
        },
        requested_at_ms: decode_u64(row.14)?,
        resolved_at_ms: row.15.map(decode_u64).transpose()?,
    })
}

pub(crate) const REQUEST_COLUMNS: &str = "request_id, idempotency_key, plan_id, task_node_id,
        observed_declared_revision, status,
        admission_profile, admitted_task_nodes, admitted_active_working_set,
        approved_voucher_id, rejection_kind, rejection_profile,
        rejection_observed, rejection_cap,
        requested_at_ms, resolved_at_ms";

fn load_request_by_key(
    connection: &Connection,
    key: IdempotencyKey,
) -> Result<Option<MaterializationRequestRecord>, PlanStoreError> {
    connection
        .query_row(
            &format!(
                "SELECT {REQUEST_COLUMNS} FROM plan_materialization_requests
                 WHERE idempotency_key = ?1"
            ),
            [key.as_bytes().as_slice()],
            raw_request_row,
        )
        .optional()?
        .map(decode_request_row)
        .transpose()
}

fn load_pending_request_for_node(
    connection: &Connection,
    plan_id: TaskPlanId,
    node_id: TaskNodeId,
) -> Result<Option<MaterializationRequestRecord>, PlanStoreError> {
    connection
        .query_row(
            &format!(
                "SELECT {REQUEST_COLUMNS} FROM plan_materialization_requests
                 WHERE plan_id = ?1 AND task_node_id = ?2 AND status = 1"
            ),
            params![plan_id.as_bytes().as_slice(), node_id.as_bytes().as_slice()],
            raw_request_row,
        )
        .optional()?
        .map(decode_request_row)
        .transpose()
}

fn load_voucher_by_id(
    connection: &Connection,
    voucher_id: ReceiptId,
) -> Result<Option<NodeTransitionVoucher>, PlanStoreError> {
    connection
        .query_row(
            "SELECT voucher_id, plan_id, task_node_id, transition_seq, from_state,
                    to_state, observed_revision, idempotency_key, transitioned_at_ms
             FROM plan_node_transitions WHERE voucher_id = ?1",
            [voucher_id.as_bytes().as_slice()],
            raw_voucher_row,
        )
        .optional()?
        .map(decode_voucher_row)
        .transpose()
}

type VoucherRow = (Vec<u8>, Vec<u8>, Vec<u8>, i64, i64, i64, i64, Vec<u8>, i64);

fn raw_voucher_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<VoucherRow> {
    Ok((
        row.get::<_, Vec<u8>>(0)?,
        row.get::<_, Vec<u8>>(1)?,
        row.get::<_, Vec<u8>>(2)?,
        row.get::<_, i64>(3)?,
        row.get::<_, i64>(4)?,
        row.get::<_, i64>(5)?,
        row.get::<_, i64>(6)?,
        row.get::<_, Vec<u8>>(7)?,
        row.get::<_, i64>(8)?,
    ))
}

fn decode_voucher_row(row: VoucherRow) -> Result<NodeTransitionVoucher, PlanStoreError> {
    Ok(NodeTransitionVoucher {
        voucher_id: ReceiptId::from_bytes(fixed16(row.0, "voucher id")?),
        plan_id: TaskPlanId::from_bytes(fixed16(row.1, "voucher plan id")?),
        node_id: TaskNodeId::from_bytes(fixed16(row.2, "voucher node id")?),
        transition_seq: decode_u64(row.3)?,
        from_state: crate::model::decode_state(row.4)?,
        to_state: crate::model::decode_state(row.5)?,
        observed_revision: decode_u64(row.6)?,
        idempotency_key: IdempotencyKey::from_bytes(fixed16(row.7, "voucher idempotency key")?),
        transitioned_at_ms: decode_u64(row.8)?,
    })
}
