//! Process-local CTRL-RECOVERY-001 ownership and execution reservations.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Mutex, MutexGuard};

use nlos_schema::sabi::v1::{
    CallerIdentity, CapabilityHandle, ControlCommandLifecycleState as State, ControlScope,
    RetryDirective, SabiErrorCode, SabiFailure, SabiRequestContext, SubmitControlCommandRequest,
    TaskExecutionBinding,
};
use nlos_schema::{CompatibilityError, encode_submit_control_command_request};
use nlos_types::{ControlDomainId, PrincipalId, ReceiptId};
use sha2::{Digest, Sha256};

use super::{ControlCommandStatusRecord, MAX_COMMAND_STATUS_LEDGER_ENTRIES};
use crate::{SystemControlError, fixed16};

type CommandId = [u8; 16];
type Result<T> = std::result::Result<T, SystemControlError>;

/// Local callers have no verified connection and cannot assume a remote
/// identity by copying its issuer into the envelope. Key rotation does not
/// change the principal within its control domain.
#[derive(PartialEq)]
pub(crate) struct CommandOwner {
    pub(crate) connection: Option<(ControlDomainId, PrincipalId)>,
    pub(crate) caller: CallerIdentity,
}

#[derive(PartialEq)]
struct Binding {
    owner: CommandOwner,
    digest: [u8; 32],
    execution: Option<TaskExecutionBinding>,
    reservation: Option<CapabilityHandle>,
}

struct Entry {
    // Diagnostic imports via the original record() API have no trusted owner.
    binding: Option<Binding>,
    status: ControlCommandStatusRecord,
}

#[derive(Default)]
struct Records {
    detailed: BTreeMap<CommandId, Entry>,
    // FIFO by completion, never by the caller's choice of command ID.
    finished: VecDeque<CommandId>,
    retired: BTreeSet<CommandId>,
}

impl Records {
    fn make_room(&mut self) -> Result<()> {
        if self.detailed.len() >= MAX_COMMAND_STATUS_LEDGER_ENTRIES {
            let id = self.finished.pop_front().ok_or_else(|| {
                refusal(
                    SabiErrorCode::Quota,
                    RetryDirective::DoNotRetry,
                    "command ledger has no free execution slot",
                )
            })?;
            self.detailed.remove(&id);
            self.retired.insert(id);
        }
        Ok(())
    }
}

/// Optional, process-local command reconciliation ledger. Share one instance
/// for the lifetime of the executors it protects. Up to
/// [`MAX_COMMAND_STATUS_LEDGER_ENTRIES`] details (including in-flight entries)
/// are retained. At capacity, the oldest finished execution is retired, or a
/// new ID is refused if all slots are in flight. One 16-byte ID plus set
/// overhead per retirement fences old keys against re-execution for the
/// lifetime of this ledger. Restarting drops **all** bindings and tombstones.
/// This does not supply durable or cross-process idempotency.
#[derive(Default)]
pub struct CommandStatusLedger {
    records: Mutex<Records>,
}

fn refusal(
    code: SabiErrorCode,
    retry: RetryDirective,
    message: &'static str,
) -> SystemControlError {
    SystemControlError::OperationExecution(SabiFailure {
        code: code.into(),
        retry: retry.into(),
        safe_message: message.to_owned(),
    })
}

pub(crate) fn ledger_unavailable() -> SystemControlError {
    refusal(
        SabiErrorCode::Driver,
        RetryDirective::DoNotRetry,
        "command reconciliation ledger is unavailable or inconsistent",
    )
}

impl Entry {
    fn binding_for(&self, owner: &CommandOwner) -> Result<&Binding> {
        self.binding.as_ref().filter(|b| &b.owner == owner).ok_or(
            SystemControlError::AuthorizationDenied("command owner mismatch"),
        )
    }
}

impl CommandStatusLedger {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> Result<MutexGuard<'_, Records>> {
        self.records.lock().map_err(|_| ledger_unavailable())
    }

    /// Trusted local diagnostics only. An unowned import cannot replace,
    /// retire or resurrect a reserved ID and is never returned over SABI.
    pub fn record(&self, status: ControlCommandStatusRecord) {
        let id = status.control_command_id;
        if let Ok(mut rows) = self.lock()
            && rows.detailed.len() < MAX_COMMAND_STATUS_LEDGER_ENTRIES
            && !rows.retired.contains(&id)
            && !rows.detailed.contains_key(&id)
        {
            rows.detailed.insert(
                id,
                Entry {
                    binding: None,
                    status,
                },
            );
            rows.finished.push_back(id);
        }
    }

    /// Trusted local diagnostic view. SABI queries must use the owner's view.
    #[must_use]
    pub fn lookup(&self, id: CommandId) -> Option<ControlCommandStatusRecord> {
        self.lock()
            .ok()?
            .detailed
            .get(&id)
            .map(|entry| entry.status.clone())
    }

    pub(crate) fn lookup_for(
        &self,
        id: CommandId,
        owner: &CommandOwner,
    ) -> Result<Option<ControlCommandStatusRecord>> {
        let rows = self.lock()?;
        let Some(entry) = rows.detailed.get(&id) else {
            return Ok(None);
        };
        entry.binding_for(owner)?;
        Ok(Some(entry.status.clone()))
    }

    /// Reserve atomically, release the lock for the authority call and
    /// publish its bounded result. Unwinding leaves the slot uncertain,
    /// so a second request cannot run an effect whose outcome was lost.
    pub(crate) fn execute(
        &self,
        owner: CommandOwner,
        payload: &SubmitControlCommandRequest,
        context: &SabiRequestContext,
        execute: impl FnOnce() -> Result<ReceiptId>,
    ) -> Result<ReceiptId> {
        let command = payload
            .command
            .as_ref()
            .ok_or(CompatibilityError::MissingSystemControlCommand)?;
        let id = fixed16(&command.control_command_id)?;
        // Canonical encoding covers every typed arm, its arguments, source,
        // scope, target, revision, reason and issuer. Do not retain payloads.
        // Correlation/deadline are per exchange. Handles are authorized anew.
        let binding = Binding {
            owner,
            digest: Sha256::new()
                .chain_update(b"nlos/control-command/v1\0")
                .chain_update(encode_submit_control_command_request(payload)?)
                .chain_update(&context.proposal_or_input_digest_sha256)
                .finalize()
                .into(),
            execution: context.task_execution_binding.clone(),
            reservation: context.reservation_handle,
        };
        let pending = ControlCommandStatusRecord {
            control_command_id: id,
            state: State::Uncertain,
            scope: ControlScope::try_from(command.scope)
                .map_err(|_| CompatibilityError::UnspecifiedControlScope)?,
            target_id: fixed16(&command.target_id)?,
            receipt_id: None,
            failure: None,
        };
        {
            let mut rows = self.lock()?;
            if rows.retired.contains(&id) {
                // No OperationReference exists. A retryable state failure keeps
                // clients in reconciliation without fabricating effect evidence.
                return Err(refusal(
                    SabiErrorCode::State,
                    RetryDirective::RetrySameIdempotencyKey,
                    "command result expired; execution is fenced, reconcile before proceeding",
                ));
            }
            if let Some(entry) = rows.detailed.get(&id) {
                if entry.binding_for(&binding.owner)? != &binding {
                    return Err(SystemControlError::CommandIdempotencyMismatch);
                }
                if let Some(receipt) = entry.status.receipt_id {
                    return Ok(ReceiptId::from_bytes(receipt));
                }
                let Some(failure) = entry.status.failure.as_ref() else {
                    return Err(refusal(
                        SabiErrorCode::Retry,
                        RetryDirective::RetrySameIdempotencyKey,
                        "command is in flight; query command status",
                    ));
                };
                if failure.retry() != RetryDirective::RetrySameIdempotencyKey {
                    return Err(SystemControlError::OperationExecution(failure.clone()));
                }
                // An explicit same-key retry of a retryable rejection must
                // become in-flight again before releasing the lock.
                rows.finished.retain(|finished| *finished != id);
            } else {
                rows.make_room()?;
            }
            rows.detailed.insert(
                id,
                Entry {
                    binding: Some(binding),
                    status: pending,
                },
            );
        }
        let result = execute();
        let mut rows = self.lock()?;
        let entry = rows.detailed.get_mut(&id).ok_or_else(ledger_unavailable)?;
        match &result {
            Ok(receipt) => {
                entry.status.state = State::Completed;
                entry.status.receipt_id = Some(receipt.into_bytes());
            }
            Err(error) => {
                let failure = error.to_sabi_failure();
                if failure.retry() == RetryDirective::DoNotRetry
                    && !matches!(
                        failure.code(),
                        SabiErrorCode::Uncertain
                            | SabiErrorCode::EffectUnknown
                            | SabiErrorCode::HostLost
                            | SabiErrorCode::Deadline
                    )
                {
                    entry.status.state = State::Rejected;
                }
                entry.status.failure = Some(failure);
            }
        }
        rows.finished.push_back(id);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_in_flight_never_evicts_a_reservation() {
        let mut rows = Records::default();
        for number in 0..MAX_COMMAND_STATUS_LEDGER_ENTRIES {
            let id = (number as u128).to_be_bytes();
            let status = ControlCommandStatusRecord {
                control_command_id: id,
                state: State::Uncertain,
                scope: ControlScope::Operation,
                target_id: [2; 16],
                receipt_id: None,
                failure: None,
            };
            rows.detailed.insert(
                id,
                Entry {
                    binding: None,
                    status,
                },
            );
        }
        let denied = rows.make_room().unwrap_err().to_sabi_failure();
        assert_eq!(denied.code(), SabiErrorCode::Quota);
        assert_eq!(rows.detailed.len(), MAX_COMMAND_STATUS_LEDGER_ENTRIES);
        assert!(rows.retired.is_empty());
        let released = 12_u128.to_be_bytes();
        rows.finished.push_back(released);
        rows.make_room().unwrap();
        assert!(rows.retired.contains(&released));
        assert!(rows.detailed.contains_key(&[0; 16]));
    }
}
