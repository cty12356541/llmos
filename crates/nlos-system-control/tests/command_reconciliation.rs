//! CTRL-RECOVERY-001. Exercise the real request decoder and response validator.
//! Each fixture uses one ledger across handlers with independent lifetimes.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use nlos_commit_coordinator::RecoveryWorkerHealth;
use nlos_schema::sabi::v1::{
    ControlCommand, ControlCommandLifecycleState, ControlCommandSource,
    ControlCommandStatusSnapshot, ControlScope, Envelope, GetSystemControlRequest, PauseCommand,
    RetryDirective, SabiErrorCode, SabiFailure, SabiRequestContext, TaskGroupLifecycleState,
    ThrottleCommand, control_command::Command, envelope::CommonContext,
};
use nlos_schema::{
    MethodSemantics, decode_control_command_status_snapshot, decode_submit_control_command_request,
    encode_submit_control_command_request, validate_sabi_response_context,
};
use nlos_system_control::control::{ControlCommand as TypedCommand, build_request_envelope};
use nlos_system_control::desktop_enum::{
    CommandStatusLedger, InMemoryDesktopControlSurface, MAX_COMMAND_STATUS_LEDGER_ENTRIES,
    TaskGroupSummaryRecord,
};
use nlos_system_control::{
    ApplicationCommandExecutor, ApplicationControlRequest, RecoveryHealthSource,
    RecoverySystemControl, SystemControlAuthorizer,
};
use nlos_task::SqliteTaskAuthority;
use nlos_types::ReceiptId;

struct Policy;

impl SystemControlAuthorizer for Policy {
    fn authorize_get(
        &self,
        context: &SabiRequestContext,
        _: &GetSystemControlRequest,
    ) -> Result<(), &'static str> {
        if context.capability_handles.is_empty() {
            Err("missing capability")
        } else {
            Ok(())
        }
    }

    fn authorize_submit(
        &self,
        context: &SabiRequestContext,
        command: &ControlCommand,
    ) -> Result<(), &'static str> {
        if command.target_id == [0x23; 16] || context.capability_handles.is_empty() {
            Err("denied by policy")
        } else {
            Ok(())
        }
    }
}

impl RecoveryHealthSource for Policy {
    fn recovery_health(&self) -> RecoveryWorkerHealth {
        unreachable!()
    }
}

type Handler<'a> = RecoverySystemControl<'a, Policy, Policy>;

fn with_tasks(run: impl FnOnce(&SqliteTaskAuthority)) {
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "nlos-reconcile-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&root).unwrap();
    let tasks = SqliteTaskAuthority::open(root.join("tasks.sqlite")).unwrap();
    run(&tasks);
    drop(tasks);
    std::fs::remove_dir_all(root).unwrap();
}

fn handler(tasks: &SqliteTaskAuthority) -> Handler<'_> {
    RecoverySystemControl::new(tasks, &Policy, &Policy)
}

fn context(request: &mut Envelope) -> &mut SabiRequestContext {
    let Some(CommonContext::RequestContext(context)) = &mut request.common_context else {
        unreachable!()
    };
    context
}

fn edit(base: &Envelope, change: impl FnOnce(&mut ControlCommand)) -> Envelope {
    let mut request = base.clone();
    let mut payload = decode_submit_control_command_request(&request.payload).unwrap();
    change(payload.command.as_mut().unwrap());
    request.payload = encode_submit_control_command_request(&payload).unwrap();
    request
}

fn query(id: [u8; 16]) -> Envelope {
    build_request_envelope(&TypedCommand::QueryControlCommandStatus {
        target_command_id: id,
    })
    .unwrap()
}

fn status(handler: &Handler<'_>, id: [u8; 16]) -> ControlCommandStatusSnapshot {
    let response = handler.handle(&query(id), 10, 1234).unwrap();
    decode_control_command_status_snapshot(&response.payload).unwrap()
}

fn denied(handler: &Handler<'_>, request: &Envelope, expected: SabiErrorCode) {
    let response = handler.handle_for_ipc(request, 10, 1234);
    let semantics = if request.method == "get" {
        MethodSemantics::QUERY
    } else {
        MethodSemantics::MUTATION
    };
    let result = validate_sabi_response_context(&response, semantics).unwrap();
    let failure = result.failure.as_ref().expect("must refuse");
    assert_eq!(failure.code(), expected);
    assert_eq!(
        failure.retry(),
        if matches!(expected, SabiErrorCode::Retry | SabiErrorCode::State) {
            RetryDirective::RetrySameIdempotencyKey
        } else {
            RetryDirective::DoNotRetry
        }
    );
    assert!(response.payload.is_empty() && result.receipts.is_empty());
}

fn disable(id: [u8; 16]) -> Envelope {
    build_request_envelope(&TypedCommand::DisableApplication {
        control_command_id: id,
        package_id: [0x21; 16],
        expected_generation_or_revision: 2,
        reason: "hold".into(),
    })
    .unwrap()
}

#[test]
fn surface_rebuild_binds_caller_and_every_decoded_command_field_after_authorization() {
    with_tasks(|tasks| {
        let surface = InMemoryDesktopControlSurface::new_empty();
        surface.upsert_task_group(TaskGroupSummaryRecord {
            group_id: [0x21; 16],
            task_id: [1; 16],
            parent_group_id: None,
            state: TaskGroupLifecycleState::Open,
            membership_generation: 2,
            state_seq: 1,
            depth: 0,
            cancel_epoch: 0,
            created_at_ms: 1,
            updated_at_ms: 1,
        });
        let id = [0x91; 16];
        let request = build_request_envelope(&TypedCommand::ThrottleOperation {
            control_command_id: id,
            target_id: [0x21; 16],
            expected_generation_or_revision: 2,
            throttle_percent: 12,
            reason: "hold".into(),
        })
        .unwrap();
        let first = handler(tasks)
            .with_operation_executor(&surface)
            .with_command_status_ledger(surface.command_ledger());
        let original = first.handle(&request, 10, 1234).unwrap();
        let initial = status(&first, id);
        assert_eq!(initial.state(), ControlCommandLifecycleState::Completed);
        // Rebuilding without the explicit ledger must not bypass the surface's binding.
        let next = handler(tasks).with_operation_executor(&surface);
        denied(
            &next,
            &edit(&request, |c| c.target_id = vec![0x23; 16]),
            SabiErrorCode::Rights,
        );
        for changed in [
            edit(&request, |c| c.target_id = vec![0x22; 16]),
            edit(&request, |c| c.expected_generation_or_revision += 1),
            edit(&request, |c| c.scope = ControlScope::TaskGroup.into()),
            edit(&request, |c| c.reason.push('!')),
            edit(&request, |c| {
                c.source = ControlCommandSource::Automation.into();
            }),
            edit(&request, |c| {
                c.command = Some(Command::PauseOperation(PauseCommand {}));
            }),
            edit(&request, |c| {
                c.command = Some(Command::ThrottleOperation(ThrottleCommand {
                    throttle_percent: 13,
                }));
            }),
        ] {
            denied(&next, &changed, SabiErrorCode::Conflict);
        }
        let mut other = edit(&request, |c| c.issuer_principal_id = vec![0x52; 16]);
        context(&mut other).caller.as_mut().unwrap().principal_id = vec![0x52; 16];
        denied(&next, &other, SabiErrorCode::Rights);
        let mut other_query = query(id);
        context(&mut other_query)
            .caller
            .as_mut()
            .unwrap()
            .principal_id = vec![0x52; 16];
        denied(&next, &other_query, SabiErrorCode::Rights);
        assert_eq!(next.handle(&request, 11, 1235).unwrap(), original);
        assert_eq!(status(&next, id), initial);
        let mut unauthorized = request.clone();
        context(&mut unauthorized).capability_handles.clear();
        denied(&next, &unauthorized, SabiErrorCode::Rights);
        let mut unauthorized = query(id);
        context(&mut unauthorized).capability_handles.clear();
        denied(&next, &unauthorized, SabiErrorCode::Rights);
        assert_eq!(
            status(&handler(tasks).with_reconciliation_source(&surface), id),
            initial
        );
    });
}

struct Backend<F>(F);
impl<F: Fn(ApplicationControlRequest) -> Result<ReceiptId, SabiFailure> + Send + Sync>
    ApplicationCommandExecutor for Backend<F>
{
    fn disable_application(
        &self,
        request: ApplicationControlRequest,
    ) -> Result<ReceiptId, SabiFailure> {
        self.0(request)
    }
    fn uninstall_application(
        &self,
        _: ApplicationControlRequest,
    ) -> Result<ReceiptId, SabiFailure> {
        unreachable!()
    }
}

#[test]
fn in_flight_reservation_is_observable_and_exclusive_across_handlers() {
    with_tasks(|tasks| {
        let ledger = CommandStatusLedger::new();
        let calls = AtomicUsize::new(0);
        let (started, entered) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let wait = Mutex::new(wait);
        let backend = Backend(|_: ApplicationControlRequest| {
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                started.send(()).unwrap();
                wait.lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap();
            }
            Ok(ReceiptId::from_bytes([9; 16]))
        });
        let make = || {
            handler(tasks)
                .with_application_executor(&backend)
                .with_command_status_ledger(&ledger)
        };
        let id = [4; 16];
        let request = disable(id);
        std::thread::scope(|scope| {
            let first = scope.spawn(|| make().handle(&request, 10, 1234).unwrap());
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let pending = status(&make(), id);
            assert_eq!(pending.state(), ControlCommandLifecycleState::Uncertain);
            assert!(pending.receipt.is_none() && pending.failure.is_none());
            denied(&make(), &request, SabiErrorCode::Retry);
            denied(
                &make(),
                &edit(&request, |c| c.reason.push('!')),
                SabiErrorCode::Conflict,
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            release.send(()).unwrap();
            let result = first.join().unwrap();
            assert_eq!(make().handle(&request, 10, 9999).unwrap(), result);
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert_eq!(
                status(&make(), id).state(),
                ControlCommandLifecycleState::Completed
            );
        });
    });
}

#[test]
fn capacity_retires_completed_ids_without_reopening_their_execution() {
    with_tasks(|tasks| {
        let ledger = CommandStatusLedger::new();
        let calls = AtomicUsize::new(0);
        let backend = Backend(|req: ApplicationControlRequest| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(ReceiptId::from_bytes(req.idempotency_key))
        });
        let h = handler(tasks)
            .with_application_executor(&backend)
            .with_command_status_ledger(&ledger);
        let id = 1u128.to_be_bytes();
        h.handle(&disable(id), 10, 1234).unwrap();
        let initial = status(&h, id);
        for number in 2..=MAX_COMMAND_STATUS_LEDGER_ENTRIES {
            h.handle(&disable((number as u128).to_be_bytes()), 10, 1234)
                .unwrap();
        }
        assert_eq!(status(&h, id), initial);
        let latest = disable([0xff; 16]);
        let replay = h.handle(&latest, 10, 1234).unwrap();
        assert_eq!(h.handle(&latest, 10, 5678).unwrap(), replay);
        assert_eq!(
            status(&h, [0xff; 16]).state(),
            ControlCommandLifecycleState::Completed
        );
        denied(&h, &query(id), SabiErrorCode::NotFound);
        denied(&h, &disable(id), SabiErrorCode::State);
        denied(
            &h,
            &edit(&disable(id), |c| c.reason.push('!')),
            SabiErrorCode::State,
        );
        assert_eq!(
            calls.load(Ordering::SeqCst),
            MAX_COMMAND_STATUS_LEDGER_ENTRIES + 1
        );
    });
}

#[test]
fn retryable_failure_reserves_the_key_and_terminal_failure_replays_once() {
    with_tasks(|tasks| {
        let ledger = CommandStatusLedger::new();
        let calls = AtomicUsize::new(0);
        let backend = Backend(|_: ApplicationControlRequest| {
            let (code, retry) = match calls.fetch_add(1, Ordering::SeqCst) {
                0 => (
                    SabiErrorCode::Retry,
                    RetryDirective::RetrySameIdempotencyKey,
                ),
                1 => (SabiErrorCode::Conflict, RetryDirective::DoNotRetry),
                _ => panic!("terminal outcome must be replayed"),
            };
            Err(SabiFailure {
                code: code.into(),
                retry: retry.into(),
                safe_message: "executor".to_owned(),
            })
        });
        let h = handler(tasks)
            .with_command_status_ledger(&ledger)
            .with_application_executor(&backend);
        let id = [4; 16];
        let request = disable(id);
        denied(&h, &request, SabiErrorCode::Retry);
        let uncertain = status(&h, id);
        assert_eq!(uncertain.state(), ControlCommandLifecycleState::Uncertain);
        let mut changed = request.clone();
        context(&mut changed).proposal_or_input_digest_sha256 = vec![0x61; 32];
        denied(&h, &changed, SabiErrorCode::Conflict);
        assert_eq!(status(&h, id), uncertain);
        let terminal = h.handle_for_ipc(&request, 10, 1234);
        let rejected = status(&h, id);
        assert_eq!(rejected.state(), ControlCommandLifecycleState::Rejected);
        assert_eq!(
            rejected.failure.as_ref().unwrap().code(),
            SabiErrorCode::Conflict
        );
        assert_eq!(h.handle_for_ipc(&request, 11, 9876), terminal);
        denied(&h, &changed, SabiErrorCode::Conflict);
        assert_eq!(status(&h, id), rejected);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    });
}

#[test]
fn absence_unowned_imports_and_conflicting_ledgers_never_supply_a_receipt() {
    use nlos_system_control::desktop_enum::{
        ControlBlastRadiusPreviewResult, ControlCommandStatusRecord, ControlReconciliationSource,
    };
    struct Legacy;
    impl ControlReconciliationSource for Legacy {
        fn preview_blast_radius(
            &self,
            _: ControlScope,
            _: [u8; 16],
            _: Option<[u8; 16]>,
            _: u32,
            _: usize,
        ) -> Result<ControlBlastRadiusPreviewResult, SabiFailure> {
            unreachable!()
        }
        fn query_command_status(
            &self,
            _: [u8; 16],
        ) -> Result<Option<ControlCommandStatusRecord>, SabiFailure> {
            panic!("an unscoped query cannot establish ownership")
        }
    }

    with_tasks(|tasks| {
        let id = [5; 16];
        let ledger = CommandStatusLedger::new();
        let backend = Backend(|_: ApplicationControlRequest| Ok(ReceiptId::from_bytes([4; 16])));
        let without = handler(tasks)
            .with_application_executor(&backend)
            .with_reconciliation_source(&Legacy);
        without.handle(&disable(id), 10, 1234).unwrap();
        denied(&without, &query(id), SabiErrorCode::NotFound);
        let h = without.with_command_status_ledger(&ledger);
        denied(&h, &query(id), SabiErrorCode::NotFound);
        let diagnostic = ControlCommandStatusRecord {
            control_command_id: id,
            state: ControlCommandLifecycleState::Completed,
            scope: ControlScope::Operation,
            target_id: [9; 16],
            receipt_id: Some([8; 16]),
            failure: None,
        };
        ledger.record(diagnostic.clone());
        assert_eq!(ledger.lookup(id), Some(diagnostic.clone()));
        denied(&h, &query(id), SabiErrorCode::Rights);
        denied(&h, &disable(id), SabiErrorCode::Rights);

        let live = [6; 16];
        h.handle(&disable(live), 10, 1234).unwrap();
        let original = status(&h, live);
        ledger.record(ControlCommandStatusRecord {
            control_command_id: live,
            ..diagnostic
        });
        assert_eq!(status(&h, live), original);
        let other = InMemoryDesktopControlSurface::new_empty();
        let inconsistent = h.with_reconciliation_source(&other);
        denied(&inconsistent, &query(live), SabiErrorCode::Driver);
        denied(&inconsistent, &disable(live), SabiErrorCode::Driver);
    });
}
