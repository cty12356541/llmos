//! A host owns each mutation ID independently of the natural-language target.

use nlos_commit_coordinator::RecoveryWorkerHealth;
use nlos_schema::decode_submit_control_command_request;
use nlos_schema::sabi::v1::{
    ControlCommandLifecycleState, ControlScope, GetSystemControlRequest, SabiErrorCode,
    SabiRequestContext, TaskGroupLifecycleState, envelope::CommonContext,
};
use nlos_system_control::control::{
    CONTROL_CAPABILITY_GENERATION, CONTROL_CAPABILITY_SLOT, ControlCommand, ControlError,
    ControlOutcome, ScopedControlAction, build_request_envelope, dispatch_in_process,
};
use nlos_system_control::desktop_enum::{
    DesktopEnumerationSource, InMemoryDesktopControlSurface, TaskGroupSummaryRecord,
};
use nlos_system_control::nl::{
    NL_PAUSE_REASON, NL_RESUME_REASON, parse_nl_command, parse_nl_command_with_id,
};
use nlos_system_control::{RecoveryHealthSource, RecoverySystemControl, SystemControlAuthorizer};
use nlos_task::SqliteTaskAuthority;

struct Policy;

impl RecoveryHealthSource for Policy {
    fn recovery_health(&self) -> RecoveryWorkerHealth {
        unreachable!()
    }
}

impl SystemControlAuthorizer for Policy {
    fn authorize_get(
        &self,
        context: &SabiRequestContext,
        _: &GetSystemControlRequest,
    ) -> Result<(), &'static str> {
        authorize(context)
    }

    fn authorize_submit(
        &self,
        context: &SabiRequestContext,
        _: &nlos_schema::sabi::v1::ControlCommand,
    ) -> Result<(), &'static str> {
        authorize(context)
    }
}

fn authorize(context: &SabiRequestContext) -> Result<(), &'static str> {
    if context.capability_handles
        == [nlos_schema::sabi::v1::CapabilityHandle {
            slot: CONTROL_CAPABILITY_SLOT,
            generation: CONTROL_CAPABILITY_GENERATION,
        }]
    {
        Ok(())
    } else {
        Err("expected control capability")
    }
}

fn seeded_group(target_id: [u8; 16]) -> InMemoryDesktopControlSurface {
    let surface = InMemoryDesktopControlSurface::new_empty();
    surface.upsert_task_group(TaskGroupSummaryRecord {
        group_id: target_id,
        task_id: [0x11; 16],
        parent_group_id: None,
        state: TaskGroupLifecycleState::Open,
        membership_generation: 2,
        state_seq: 1,
        depth: 0,
        cancel_epoch: 0,
        created_at_ms: 1,
        updated_at_ms: 1,
    });
    surface
}

#[test]
fn one_ledger_can_pause_then_resume_the_same_target_without_reapplying_either() {
    let root = std::env::temp_dir().join(format!("nlos-nl-id-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let tasks = SqliteTaskAuthority::open(root.join("tasks.sqlite")).unwrap();
    let target_id = [0x21; 16];
    let target = "21".repeat(16);
    let surface = seeded_group(target_id);
    let handler = RecoverySystemControl::new(&tasks, &Policy, &Policy)
        .with_operation_executor(&surface)
        .with_command_status_ledger(surface.command_ledger());
    let dispatch = |command: &ControlCommand| {
        dispatch_in_process(&handler, command, 10, 1234, None, None, None).unwrap()
    };
    let generation =
        || surface.list_task_groups(None, None, 1).unwrap().groups[0].membership_generation;
    let pause_text = format!("pause scope task-group {target} expecting 2");
    let pause_id = [0xa1; 16];
    let resume_id = [0xa2; 16];

    let pause = parse_nl_command_with_id(&pause_text, pause_id).unwrap();
    let paused = dispatch(&pause);
    assert!(matches!(
        paused.outcome,
        Ok(ControlOutcome::OperationPaused { .. })
    ));
    assert_eq!(generation(), 3);
    let resume_text = format!("恢复 作用域 任务组 {target} 期望 {}", generation());
    let resume = parse_nl_command_with_id(&resume_text, resume_id).unwrap();
    let conflicting = parse_nl_command_with_id(&resume_text, pause_id).unwrap();
    assert_eq!(
        dispatch(&conflicting).outcome.unwrap_err().code(),
        SabiErrorCode::Conflict
    );
    assert_eq!(generation(), 3);
    let resumed = dispatch(&resume);
    assert!(matches!(
        resumed.outcome,
        Ok(ControlOutcome::OperationResumed { .. })
    ));
    assert_eq!(generation(), 4);

    for (command, action, command_id, revision, reason, expected, hex) in [
        (
            pause,
            ScopedControlAction::Pause,
            pause_id,
            2,
            NL_PAUSE_REASON,
            paused,
            "a1",
        ),
        (
            resume,
            ScopedControlAction::Resume,
            resume_id,
            3,
            NL_RESUME_REASON,
            resumed,
            "a2",
        ),
    ] {
        let structured = ControlCommand::ScopedOperation {
            scope: ControlScope::TaskGroup,
            action,
            control_command_id: command_id,
            target_id,
            expected_generation_or_revision: revision,
            reason: reason.to_owned(),
        };
        assert_eq!(command, structured);
        assert_eq!(dispatch(&structured).to_bytes(), expected.to_bytes());
        let en = format!("query command status {}", hex.repeat(16));
        let zh = format!("查询命令状态 {}", hex.repeat(16));
        let query = parse_nl_command_with_id(&en, [0xee; 16]).unwrap();
        assert_eq!(query, parse_nl_command(&zh).unwrap());
        assert_eq!(
            dispatch(&query),
            dispatch(&parse_nl_command_with_id(&zh, [0xab; 16]).unwrap())
        );
        assert_eq!(
            query,
            ControlCommand::QueryControlCommandStatus {
                target_command_id: command_id
            }
        );
        let ControlOutcome::CommandStatusQueried(status) = dispatch(&query).outcome.unwrap() else {
            panic!("expected command status")
        };
        let (ControlOutcome::OperationPaused { receipt_id }
        | ControlOutcome::OperationResumed { receipt_id }) = expected.outcome.unwrap()
        else {
            unreachable!()
        };
        assert_eq!(status.state, ControlCommandLifecycleState::Completed);
        assert_eq!(status.scope, ControlScope::TaskGroup);
        assert_eq!(status.control_command_id, command_id);
        assert_eq!(status.target_id, target_id);
        assert_eq!(status.receipt_id.unwrap().as_slice(), receipt_id);
    }
    assert_eq!(generation(), 4);
    drop(tasks);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn explicit_id_changes_only_the_write_identity_across_the_restricted_grammar() {
    let target = "21".repeat(16);
    let other = "39".repeat(16);
    let id = [0x4a; 16];
    for pattern in [
        "ack alert T expecting 2",
        "ack resource alert T expecting 2",
        "resume resource recovery T expecting 2",
        "pause operation T expecting 2",
        "resume operation T expecting 2",
        "cancel operation T expecting 2",
        "kill operation T expecting 2",
        "throttle operation T to 31 percent expecting 2",
        "reclaim operation T expecting 2",
        "disable application T expecting 2",
        "uninstall application T expecting 2",
        "pause scope task-group T expecting 2",
        "throttle scope process T to 31 percent expecting 2",
        "migrate process T to cell X expecting 2",
        "purge topic T confirmed expecting 2",
        "update settings workspace workspace T key value expecting 2",
        "set association T text/plain to X expecting 2",
        "issue chooser T X 1 X expecting 2",
        "undo receipt task T reversible expecting 2",
        "mutate search candidate T XX expecting 2",
        "mutate node topology X T active expecting 2",
        "override attempt commit T expecting 2",
        "override unknown operation T as succeeded expecting 2",
    ] {
        let sentence = pattern.replace('T', &target).replace('X', &other);
        let legacy =
            parse_nl_command(&sentence).unwrap_or_else(|error| panic!("{pattern}: {error}"));
        let new = parse_nl_command_with_id(&sentence, id).unwrap();
        assert_eq!(legacy.control_command_id(), [0x21; 16], "{pattern}");
        assert_eq!(new.control_command_id(), id, "{pattern}");
        let base = build_request_envelope(&legacy).unwrap();
        let updated = build_request_envelope(&new).unwrap();
        let Some(CommonContext::RequestContext(context)) = updated.common_context else {
            unreachable!()
        };
        assert_eq!(context.correlation_id, id);
        assert_eq!(context.idempotency_key, id);
        let mut payload = decode_submit_control_command_request(&base.payload).unwrap();
        payload.command.as_mut().unwrap().control_command_id = id.to_vec();
        assert_eq!(
            decode_submit_control_command_request(&updated.payload).unwrap(),
            payload,
            "{pattern}"
        );
    }
}

#[test]
fn reads_keep_their_original_identity_and_extra_sentence_tokens_are_rejected() {
    for text in ["inspect health", "系统状态", "list tasks limit 2"] {
        assert_eq!(
            parse_nl_command_with_id(text, [9; 16]).unwrap(),
            parse_nl_command(text).unwrap()
        );
    }
    for text in [
        format!(
            "pause operation {} expecting 2 id {}",
            "21".repeat(16),
            "a1".repeat(16)
        ),
        format!("pause operation {}", "21".repeat(16)),
        "create task".to_owned(),
    ] {
        assert!(matches!(
            parse_nl_command_with_id(&text, [9; 16]),
            Err(ControlError::InvalidCommand(_))
        ));
    }
}
