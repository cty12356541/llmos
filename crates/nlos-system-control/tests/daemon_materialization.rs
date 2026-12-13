//! Production materialization-drive tests (`daemon` feature, W54-2): the
//! daemon's [`MaterializationDriver`] powers the W31-F scheduler under the
//! real assembly — declared nodes advance through the W31-A gate
//! (`ELIGIBLE` → `WAITING_RESOURCE` → `MATERIALIZING`) with the Task
//! authority's admission consult wired in, capacity pressure denies
//! without mischief (nodes durably `WAITING_RESOURCE`, window shrunk to
//! the probe floor, the driver still Running), sustained storage failures
//! back off and then fault the thread terminally, and stop/join is
//! idempotent.
//!
//! Platform note: the tests are portable (the daemon derives endpoint
//! paths per OS; the driver-level tests open authorities directly), and
//! the fault-injection test confines the process-global VFS shim to the
//! one authority it opens through it.

#![cfg(feature = "daemon")]

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

use nlos_clock::{AuthorityClock, AuthorityClockError, WallSource};
use nlos_plan::{
    ApplyPlanRevisionRequest, MaterializationAdmission, MaterializationAdmissionVerdict,
    MaterializationRequest, MaterializationRequestStatus, MaterializationResolution,
    NodeTransitionRequest, PlanNodeDeclaration, PlanNodeKind, PlanNodeState, SqlitePlanAuthority,
};
use nlos_system_control::daemon::{DaemonOptions, assemble};
use nlos_system_control::materialization_driver::{
    MaterializationDriver, MaterializationDriverConfig, MaterializationDriverHealth,
    MaterializationDriverState,
};
use nlos_task::{ScaleProfile, SqliteTaskAuthority, TASK_PROFILE_10K};
use nlos_types::{IdempotencyKey, TaskNodeId, TaskPlanId};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Tier whose working-set dimension is zero: every consult projects
/// `active + 1 > 0` and denies (the capacity-pressure posture).
static ZERO_WORKING_SET: ScaleProfile = ScaleProfile {
    profile_id: "task-matdrive-zero-working-set",
    max_task_nodes: 100_000,
    max_task_registrations: 100_000,
    max_active_working_set: 0,
    reclaim_threshold_ratio: None,
};

/// The one authority the fault-injection test opens through the shim VFS.
static VFS_NAME: &str = "nlos-matdrive-fault-vfs";

struct TempRoot(PathBuf);

impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = now_nanos();
        let path = std::env::temp_dir().join(format!(
            "nlos-matdrive-{label}-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir_all(&path).expect("create fixture directory");
        Self(path)
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn now_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos()
}

/// Deterministic wall source for the clock fixtures (the same seam
/// `control_ipc_auth.rs` uses): the clock store is the real WAL/FULL
/// authority; only the wall source is pinned so the gate-round markers'
/// clock reading is assertable.
struct FixedWall(u64);

impl WallSource for FixedWall {
    fn now_ms(&self) -> Result<u64, AuthorityClockError> {
        Ok(self.0)
    }
}

/// Opens the driver's clock authority under a pinned wall source at
/// `<root>/clock`.
fn fixed_clock(root: &TempRoot, wall_ms: u64) -> Arc<AuthorityClock> {
    Arc::new(
        AuthorityClock::open_with_wall_source(root.0.join("clock"), FixedWall(wall_ms))
            .expect("open clock authority"),
    )
}

/// Endpoint path in the host OS form (Unix socket file on Unix, local
/// pipe name on Windows), mirroring the daemon-assembly harness. Prefers
/// `/tmp` on Unix when present so macOS's long per-user `TMPDIR` never
/// pushes socket paths near the 104-byte `SUN_LEN` ceiling.
fn endpoint_path(label: &str, role: &str) -> PathBuf {
    let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
    if cfg!(unix) {
        let short_tmp = PathBuf::from("/tmp");
        let dir = if short_tmp.is_dir() {
            short_tmp
        } else {
            std::env::temp_dir()
        };
        dir.join(format!(
            "nlos-md-{label}-{role}-{}-{sequence}.sock",
            std::process::id(),
        ))
    } else {
        PathBuf::from(format!(
            r"\\.\pipe\nlos-matdrive-{label}-{role}-{}-{sequence}",
            std::process::id(),
        ))
    }
}

fn node(key: u8, payload: u8, dependency: Option<u8>) -> PlanNodeDeclaration {
    PlanNodeDeclaration {
        node_key: [key; 16],
        kind: PlanNodeKind::AgentRole,
        binding_digest: [payload; 32],
        dependency_keys: dependency
            .map(|dependency| vec![[dependency; 16]])
            .unwrap_or_default(),
        input_selectors_digest: [payload; 32],
        output_contract_digest: [payload; 32],
        policy_digest: [payload; 32],
        resource_ceiling_digest: [payload; 32],
        conditions: None,
    }
}

/// Seeds one plan under the daemon-root-shaped `<root>/plans.sqlite3`
/// (node `0x0a` independent, node `0x0b` depending on it) and drops the
/// handle so the daemon reopens the durable state, mirroring a restart
/// between declaration and drive.
fn seed_plan(root: &TempRoot) -> TaskPlanId {
    let authority =
        SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).expect("open plan authority");
    let plan_id = authority
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: None,
            nodes: vec![node(0x0a, 0x01, None), node(0x0b, 0x02, Some(0x0a))],
            idempotency_key: IdempotencyKey::from_bytes([0x11; 16]),
            applied_at_ms: 1_000,
        })
        .expect("apply revision")
        .receipt()
        .plan_id;
    drop(authority);
    plan_id
}

fn node_id_of(authority: &SqlitePlanAuthority, plan_id: TaskPlanId, key: u8) -> TaskNodeId {
    authority
        .list_plan_nodes(plan_id)
        .expect("list nodes")
        .into_iter()
        .find(|record| record.node_key == [key; 16])
        .expect("declared node exists")
        .node_id
}

fn node_state(authority: &SqlitePlanAuthority, plan_id: TaskPlanId, key: u8) -> PlanNodeState {
    authority
        .inspect_node(plan_id, node_id_of(authority, plan_id, key))
        .expect("inspect node")
        .expect("node exists")
        .state
}

fn wait_until(description: &str, mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !predicate() {
        assert!(
            Instant::now() < deadline,
            "condition did not become true: {description}"
        );
        sleep(Duration::from_millis(5));
    }
}

/// The daemon-assembled driver turns the plan→materialization→admission
/// chain by itself: the independent node walks the full gate path
/// (`ELIGIBLE` → `WAITING_RESOURCE` → `MATERIALIZING`, proven by the
/// dense voucher sequence), the Task-side consult's answer is durable in
/// the approved request row, the dependent node stays unselected until
/// its dependency completes, later passes never open a second round, and
/// stop/join is idempotent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn daemon_driver_materializes_declared_nodes_through_the_task_consult() {
    let root = TempRoot::new("progression");
    let plan_id = seed_plan(&root);
    let auth_socket = endpoint_path("progression", "auth");
    let plain_socket = endpoint_path("progression", "plain");
    let (daemon, endpoints) = assemble(
        DaemonOptions::new(&root.0)
            .with_auth_socket(&auth_socket)
            .with_plain_socket(&plain_socket)
            .with_driver_config(MaterializationDriverConfig {
                poll_interval: Duration::from_millis(20),
                ..MaterializationDriverConfig::default()
            }),
        tokio::runtime::Handle::current(),
    )
    .expect("assemble daemon");

    // Read-only verification handle beside the daemon (WAL allows the
    // concurrent reader; the daemon keeps driving).
    let verify = SqlitePlanAuthority::open(root.0.join("plans.sqlite3"))
        .expect("reopen plan authority beside the daemon");

    // The independent node materializes; the dependent one cannot (its
    // dependency is not COMPLETED).
    wait_until("node a materializes", || {
        node_state(&verify, plan_id, 0x0a) == PlanNodeState::Materializing
    });
    assert_eq!(node_state(&verify, plan_id, 0x0b), PlanNodeState::Declared);

    // The full gate path is the dense voucher sequence.
    let node_a = node_id_of(&verify, plan_id, 0x0a);
    let vouchers = verify
        .inspect_node_vouchers(plan_id, node_a)
        .expect("node a vouchers");
    let path: Vec<PlanNodeState> = vouchers.iter().map(|v| v.to_state).collect();
    assert_eq!(
        path,
        vec![
            PlanNodeState::Eligible,
            PlanNodeState::WaitingResource,
            PlanNodeState::Materializing,
        ],
        "the gate drove ELIGIBLE -> WAITING_RESOURCE -> MATERIALIZING"
    );

    // The Task-side consult answered: the approved round carries the
    // admission facts only the consult supplies (task-10k profile with
    // the projected counts).
    let history = verify
        .inspect_node_materialization_requests(plan_id, node_a)
        .expect("node a request history");
    assert_eq!(history.len(), 1, "exactly one gate round");
    assert_eq!(history[0].status, MaterializationRequestStatus::Approved);
    let admission = history[0]
        .admission
        .as_ref()
        .expect("approved round carries admission facts");
    assert_eq!(admission.profile_id, TASK_PROFILE_10K.profile_id);
    assert!(admission.projected_task_nodes >= 1);
    assert!(admission.projected_active_working_set >= 1);
    assert!(history[0].approved_voucher_id.is_some());

    // Later passes never open a second round for the materialized node,
    // and the dependent node stays declaratively blocked.
    sleep(Duration::from_millis(100));
    assert_eq!(
        verify
            .inspect_node_materialization_requests(plan_id, node_a)
            .expect("history again")
            .len(),
        1,
        "no second gate round for a materialized node"
    );
    assert_eq!(node_state(&verify, plan_id, 0x0b), PlanNodeState::Declared);

    // The health face reports the live drive (the approval is visible in
    // the same cycle's snapshot; nothing else can approve afterwards).
    wait_until("health reports the approval", || {
        daemon.materialization_health().total_approved == 1
    });
    let health = daemon.materialization_health();
    assert_eq!(health.state, MaterializationDriverState::Running);
    assert_eq!(health.plans_driven, 1);
    assert_eq!(health.total_approved, 1);
    assert_eq!(health.total_rejected, 0);
    assert_eq!(health.consecutive_failed_cycles, 0);
    assert_eq!(
        health.seats_in_use, 1,
        "the materialized node holds its seat"
    );
    assert_eq!(health.window, MaterializationDriverConfig::default().window);

    // Stop/join is idempotent; the recovery worker retires the same way.
    daemon.stop_materialization();
    assert_eq!(
        daemon.materialization_health().state,
        MaterializationDriverState::Stopped
    );
    daemon.stop_materialization();
    daemon.stop_worker();
    drop(endpoints);
    drop(daemon);
    if cfg!(unix) {
        let _ = fs::remove_file(&auth_socket);
        let _ = fs::remove_file(&plain_socket);
    }
}

/// Capacity pressure denies without mischief: under a Task tier whose
/// working-set dimension is full, every consult denies, every node lands
/// durably `WAITING_RESOURCE` with a rejected probe round (the durable
/// pressure trail), the window shrinks to the floor, and the driver keeps
/// Running — denials are decisions, not failures.
#[test]
fn capacity_pressure_denies_without_mischief() {
    let root = TempRoot::new("capacity");
    let plans = Arc::new(
        SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).expect("open plan authority"),
    );
    let plan_id = plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: None,
            nodes: vec![node(0x0a, 0x01, None), node(0x0b, 0x02, None)],
            idempotency_key: IdempotencyKey::from_bytes([0x11; 16]),
            applied_at_ms: 1_000,
        })
        .expect("apply revision")
        .receipt()
        .plan_id;
    let tasks = Arc::new(
        SqliteTaskAuthority::open_with_scale_profile(
            root.0.join("tasks.sqlite3"),
            &ZERO_WORKING_SET,
        )
        .expect("open task authority"),
    );
    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::clone(&tasks),
        fixed_clock(&root, 50_000),
        MaterializationDriverConfig {
            window: 4,
            poll_interval: Duration::from_millis(20),
            max_backoff: Duration::from_millis(80),
            failure_threshold: 8,
        },
    )
    .expect("start driver");

    wait_until("both nodes durably rejected", || {
        node_state(&plans, plan_id, 0x0a) == PlanNodeState::WaitingResource
            && node_state(&plans, plan_id, 0x0b) == PlanNodeState::WaitingResource
    });
    wait_until("window shrank to the probe floor", || {
        driver.health().window == 1
    });

    // The durable probe trail: every rejected round stays readable (the
    // floor keeps one probe per pass, so the trail grows), and every
    // round carries the typed working-set denial of the zero tier.
    for key in [0x0a_u8, 0x0b] {
        let node_id = node_id_of(&plans, plan_id, key);
        let history = plans
            .inspect_node_materialization_requests(plan_id, node_id)
            .expect("history");
        assert!(!history.is_empty(), "the pressure is a durable probe");
        assert!(history.iter().all(|record| {
            record.status == MaterializationRequestStatus::Rejected
                && matches!(
                    record.rejection.as_ref(),
                    Some(nlos_plan::MaterializationRejection::WorkingSetFull { profile_id, .. })
                        if profile_id == ZERO_WORKING_SET.profile_id
                )
        }));
    }

    let health = driver.health();
    assert_eq!(health.state, MaterializationDriverState::Running);
    assert!(health.total_rejected >= 2, "both initial selections denied");
    assert_eq!(health.total_approved, 0);
    assert_eq!(
        health.consecutive_failed_cycles, 0,
        "denials are not failures"
    );

    driver.stop();
    assert_eq!(driver.health().state, MaterializationDriverState::Stopped);
}

/// Sustained storage failures back off and then fault the thread
/// terminally (never a panic): every write fails through the fault VFS,
/// the consecutive-failure budget exhausts, and the health face reports
/// `Faulted` with the last failure recorded. Reads still pass, so the
/// failure posture is attributed to the write path the gate needs.
#[test]
fn sustained_storage_failures_fault_the_driver() {
    let root = TempRoot::new("fault");
    nlos_store_fault::register(VFS_NAME).expect("register fault vfs");
    let plans = Arc::new(
        SqlitePlanAuthority::open_with_vfs(root.0.join("plans.sqlite3"), Some(VFS_NAME))
            .expect("open plan authority under fault vfs"),
    );
    plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: None,
            nodes: vec![node(0x0a, 0x01, None)],
            idempotency_key: IdempotencyKey::from_bytes([0x11; 16]),
            applied_at_ms: 1_000,
        })
        .expect("seed one node with faults disarmed");
    let tasks = Arc::new(
        SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).expect("open task authority"),
    );

    nlos_store_fault::arm(nlos_store_fault::FaultMode::FailWritesAfter {
        remaining: 0,
        code: nlos_store_fault::FaultCode::IoErr,
    });
    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::clone(&tasks),
        fixed_clock(&root, 50_000),
        MaterializationDriverConfig {
            window: 2,
            poll_interval: Duration::from_millis(5),
            max_backoff: Duration::from_millis(20),
            failure_threshold: 3,
        },
    )
    .expect("start driver under faults");

    wait_until("driver faults after the exhausted budget", || {
        driver.health().state == MaterializationDriverState::Faulted
    });
    let health = driver.health();
    assert_eq!(health.consecutive_failed_cycles, 3);
    assert!(health.last_failure.is_some(), "the fault is diagnosable");
    assert_eq!(health.retry_delay, None);
    // Nothing materialized: the node stays declaratively un-gated.
    let plan_id = plans.list_plan_ids().expect("list plans")[0];
    assert_eq!(node_state(&plans, plan_id, 0x0a), PlanNodeState::Declared);

    nlos_store_fault::disarm();
    driver.stop();
    assert_eq!(
        driver.health().state,
        MaterializationDriverState::Faulted,
        "Faulted is terminal; only a fresh driver restarts the drive"
    );
}

/// F10/W61-A: gate-round markers carry the `AuthorityClock`'s durable wall
/// reading, never the bare system clock. The wall source is injectable
/// (pinned to `50_000`, and the approved round's `requested_at_ms` /
/// `resolved_at_ms` carry exactly it), and the reading is persistent: after
/// a driver restart with the system wall rolled back to `1_000` — below
/// the committed `50_000` watermark — a fresh gate round is still stamped
/// at or after the earlier reading (the wall high-water never regresses).
#[test]
fn gate_rounds_stamp_the_authority_clock_wall_reading() {
    let root = TempRoot::new("wall-clock");
    let plans = Arc::new(
        SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).expect("open plan authority"),
    );
    let plan_id = plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: None,
            nodes: vec![node(0x0a, 0x01, None)],
            idempotency_key: IdempotencyKey::from_bytes([0x11; 16]),
            applied_at_ms: 1_000,
        })
        .expect("apply revision")
        .receipt()
        .plan_id;
    let tasks = Arc::new(
        SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).expect("open task authority"),
    );
    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::clone(&tasks),
        fixed_clock(&root, 50_000),
        MaterializationDriverConfig {
            window: 4,
            poll_interval: Duration::from_millis(20),
            max_backoff: Duration::from_millis(80),
            failure_threshold: 8,
        },
    )
    .expect("start driver");

    wait_until("node a materializes", || {
        node_state(&plans, plan_id, 0x0a) == PlanNodeState::Materializing
    });
    let node_a = node_id_of(&plans, plan_id, 0x0a);
    let first = plans
        .inspect_node_materialization_requests(plan_id, node_a)
        .expect("node a history")
        .remove(0);
    assert_eq!(
        first.requested_at_ms, 50_000,
        "the gate round was stamped by the injected clock wall reading"
    );
    assert_eq!(first.resolved_at_ms, Some(50_000));
    driver.stop();

    // System-clock rollback below the durable watermark plus a driver
    // restart: a new independent node's gate round must still be stamped
    // at or after the committed reading. (The reshaping revision restates
    // the frozen node 0x0a alongside the new 0x0c — frozen nodes cannot
    // be omitted from a revision.)
    plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: Some(plan_id),
            nodes: vec![node(0x0a, 0x01, None), node(0x0c, 0x03, None)],
            idempotency_key: IdempotencyKey::from_bytes([0x12; 16]),
            applied_at_ms: 2_000,
        })
        .expect("append a second independent node");
    let rolled_back = fixed_clock(&root, 1_000);
    let mut restarted = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::clone(&tasks),
        rolled_back,
        MaterializationDriverConfig {
            window: 4,
            poll_interval: Duration::from_millis(20),
            max_backoff: Duration::from_millis(80),
            failure_threshold: 8,
        },
    )
    .expect("restart driver under a rolled-back wall");
    wait_until("node c materializes", || {
        node_state(&plans, plan_id, 0x0c) == PlanNodeState::Materializing
    });
    let node_c = node_id_of(&plans, plan_id, 0x0c);
    let second = plans
        .inspect_node_materialization_requests(plan_id, node_c)
        .expect("node c history")
        .remove(0);
    assert!(
        second.requested_at_ms >= 50_000,
        "the durable wall high-water held across the rollback: {}",
        second.requested_at_ms
    );
    assert!(second.resolved_at_ms.is_some_and(|ms| ms >= 50_000));
    restarted.stop();
}

/// W77-1-B regression: `MaterializationDriverHealth::seats_in_use` promises
/// the window seats held *after* the last cycle. When the first cycle
/// approves an independent node into `MATERIALIZING` under a multi-second
/// `poll_interval` (so no second cycle can mask a pre-drive reading), the
/// first cycle's health snapshot immediately reports `completed_cycles == 1`
/// and `seats_in_use == 1`.
#[test]
fn first_productive_cycle_snapshot_immediately_reflects_held_seats() {
    let root = TempRoot::new("first-cycle-seats");
    let plans = Arc::new(
        SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).expect("open plan authority"),
    );
    let plan_id = plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: None,
            nodes: vec![node(0x0a, 0x01, None)],
            idempotency_key: IdempotencyKey::from_bytes([0x11; 16]),
            applied_at_ms: 1_000,
        })
        .expect("apply revision")
        .receipt()
        .plan_id;
    let tasks = Arc::new(
        SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).expect("open task authority"),
    );
    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::clone(&tasks),
        fixed_clock(&root, 50_000),
        MaterializationDriverConfig {
            window: 4,
            poll_interval: Duration::from_secs(5),
            max_backoff: Duration::from_secs(5),
            failure_threshold: 8,
        },
    )
    .expect("start driver");

    wait_until("first cycle approves node a", || {
        driver.health().total_approved == 1
    });
    let health = driver.health();
    assert_eq!(
        health.completed_cycles, 1,
        "poll_interval keeps the observation strictly on cycle 1"
    );
    assert_eq!(
        node_state(&plans, plan_id, 0x0a),
        PlanNodeState::Materializing
    );
    assert_eq!(
        health.seats_in_use, 1,
        "the materialized node holds its seat"
    );

    driver.stop();
    assert_eq!(driver.health().state, MaterializationDriverState::Stopped);
}

fn ready_plan(plans: &SqlitePlanAuthority, key: u8, count: u8) -> TaskPlanId {
    plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: None,
            nodes: (1..=count).map(|n| node(n, key, None)).collect(),
            idempotency_key: IdempotencyKey::from_bytes([key; 16]),
            applied_at_ms: 1_000,
        })
        .expect("declare independent nodes")
        .receipt()
        .plan_id
}

fn one_cycle(root: &TempRoot, window: u64) -> MaterializationDriverHealth {
    // Reopen all three stores. No in-memory result from a previous cycle
    // is available to reconstruct the window or identify pending rounds.
    let mut driver = MaterializationDriver::start(
        Arc::new(SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap()),
        Arc::new(SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).unwrap()),
        fixed_clock(root, 50_000),
        MaterializationDriverConfig {
            window,
            poll_interval: Duration::from_secs(5),
            ..Default::default()
        },
    )
    .unwrap();
    wait_until("one materialization cycle", || {
        driver.health().completed_cycles == 1
    });
    driver.stop();
    let health = driver.health();
    assert_eq!(health.completed_cycles, 1);
    assert_eq!(health.window, window);
    health
}

fn cancel(plans: &SqlitePlanAuthority, plan_id: TaskPlanId, node_id: TaskNodeId, key: u8) {
    let at_ms = plans
        .inspect_node(plan_id, node_id)
        .unwrap()
        .unwrap()
        .updated_at_ms
        + 1;
    transition(
        plans,
        plan_id,
        node_id,
        PlanNodeState::Cancelled,
        key,
        at_ms,
    );
}

fn transition(
    plans: &SqlitePlanAuthority,
    plan_id: TaskPlanId,
    node_id: TaskNodeId,
    to_state: PlanNodeState,
    key: u8,
    at_ms: u64,
) {
    let current = plans.inspect_node(plan_id, node_id).unwrap().unwrap();
    plans
        .record_node_transition(NodeTransitionRequest {
            plan_id,
            node_id,
            from_state: current.state,
            to_state,
            expected_declared_revision: current.declared_revision,
            idempotency_key: IdempotencyKey::from_bytes([key; 16]),
            transitioned_at_ms: at_ms,
        })
        .unwrap();
}

#[test]
fn global_window_rehydration_reuses_one_seat_and_still_requires_admission() {
    let root = TempRoot::new("rehydrate");
    let plans = SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap();
    let plan = ready_plan(&plans, 1, 1);
    let id = node_id_of(&plans, plan, 1);
    assert_eq!(one_cycle(&root, 1).total_approved, 1);
    for (key, to) in (0x60..).zip([
        PlanNodeState::Active,
        PlanNodeState::Checkpointed,
        PlanNodeState::Evicted,
    ]) {
        transition(&plans, plan, id, to, key, 50_000);
    }
    let other = ready_plan(&plans, 2, 1);
    assert_eq!(one_cycle(&root, 1).total_approved, 1);
    // A controller outside the scheduler can move an evicted node into
    // the band. It cannot authorize a new gate while over capacity.
    transition(&plans, plan, id, PlanNodeState::Rehydrating, 0x63, 50_000);
    let over = one_cycle(&root, 1);
    assert_eq!((over.seats_in_use, over.total_selected), (2, 0));
    cancel(&plans, other, node_id_of(&plans, other, 1), 0x64);
    let stopped = one_cycle(&root, 0);
    assert_eq!((stopped.seats_in_use, stopped.total_selected), (1, 0));
    let recovered = one_cycle(&root, 1);
    assert_eq!((recovered.seats_in_use, recovered.total_approved), (1, 1));
    assert_eq!(one_cycle(&root, 1).total_selected, 0);
    let history = plans
        .inspect_node_materialization_requests(plan, id)
        .unwrap();
    assert_eq!(history.len(), 2);
    assert_ne!(history[0].idempotency_key, history[1].idempotency_key);
    assert!(
        history
            .iter()
            .all(|record| record.admission.is_some() && record.approved_voucher_id.is_some())
    );
}

#[test]
fn global_window_does_not_release_a_cancelled_round_ahead_of_the_driver_clock() {
    let root = TempRoot::new("cancel-clock");
    let plans = SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap();
    let plan = ready_plan(&plans, 1, 1);
    let waiting = ready_plan(&plans, 2, 1);
    let id = node_id_of(&plans, plan, 1);
    let key = IdempotencyKey::from_bytes([0x78; 16]);
    plans
        .request_materialization(MaterializationRequest {
            plan_id: plan,
            node_id: id,
            idempotency_key: key,
            requested_at_ms: 2_000,
        })
        .unwrap();
    transition(&plans, plan, id, PlanNodeState::Cancelled, 0x79, 70_000);
    let held = one_cycle(&root, 1);
    assert_eq!((held.seats_in_use, held.total_approved), (1, 0));
    let record = plans.inspect_materialization_request(key).unwrap().unwrap();
    assert_eq!(record.status, MaterializationRequestStatus::Pending);
    assert_eq!(record.resolved_at_ms, None);
    assert_eq!(node_state(&plans, waiting, 1), PlanNodeState::Declared);
}

#[test]
fn global_window_first_cycle_is_independent_of_plan_partition() {
    for (sizes, window, expected) in [(&[2][..], 1, 1), (&[1, 1], 1, 1), (&[1, 1], 2, 2)] {
        let root = TempRoot::new("partition");
        let plans = SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap();
        for (key, &size) in (1_u8..).zip(sizes) {
            ready_plan(&plans, key, size);
        }
        let health = one_cycle(&root, window);
        assert_eq!(health.plans_driven, sizes.len() as u64);
        assert_eq!(health.total_approved, expected);
        assert_eq!(health.total_selected, expected);
        assert_eq!(health.seats_in_use, expected);
        let held = plans
            .list_plan_ids()
            .unwrap()
            .into_iter()
            .flat_map(|plan| plans.list_plan_nodes(plan).unwrap())
            .filter(|node| node.state == PlanNodeState::Materializing)
            .count();
        assert_eq!(held as u64, expected);
    }
}

#[test]
fn global_window_counts_a_pending_or_materialized_seat_on_either_side_of_the_scan() {
    for holder in [0, 1] {
        let root = TempRoot::new("occupied");
        let plans = SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap();
        ready_plan(&plans, 1, 1);
        ready_plan(&plans, 2, 1);
        let ids = plans.list_plan_ids().unwrap();
        let occupied = ids[holder];
        let waiting = ids[1 - holder];
        let id = node_id_of(&plans, occupied, 1);
        let key = IdempotencyKey::from_bytes([0x61; 16]);
        plans
            .request_materialization(MaterializationRequest {
                plan_id: occupied,
                node_id: id,
                idempotency_key: key,
                requested_at_ms: 2_000,
            })
            .unwrap();

        let adopted = one_cycle(&root, 1);
        assert_eq!((adopted.total_approved, adopted.seats_in_use), (1, 1));
        let held = one_cycle(&root, 1);
        assert_eq!((held.total_selected, held.seats_in_use), (0, 1));
        assert_eq!(node_state(&plans, waiting, 1), PlanNodeState::Declared);
        let history = plans
            .inspect_node_materialization_requests(occupied, id)
            .unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].idempotency_key, key);
        assert_eq!(history[0].status, MaterializationRequestStatus::Approved);

        cancel(&plans, occupied, id, 0x62);
        let released = one_cycle(&root, 1);
        assert_eq!((released.total_approved, released.seats_in_use), (1, 1));
        assert_eq!(node_state(&plans, waiting, 1), PlanNodeState::Materializing);
    }
}

#[test]
fn global_window_restart_closes_cancelled_pending_and_drains_overcommit_at_zero() {
    let root = TempRoot::new("shrink");
    let plans = SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap();
    for key in 1..=4 {
        ready_plan(&plans, key, 1);
    }
    let ids = plans.list_plan_ids().unwrap();
    for (key, &plan_id) in (0x60_u8..).zip(&ids[1..]) {
        plans
            .request_materialization(MaterializationRequest {
                plan_id,
                node_id: node_id_of(&plans, plan_id, 1),
                idempotency_key: IdempotencyKey::from_bytes([key; 16]),
                requested_at_ms: 2_000,
            })
            .unwrap();
    }
    cancel(&plans, ids[3], node_id_of(&plans, ids[3], 1), 0x70);
    let stopped = one_cycle(&root, 0);
    assert_eq!((stopped.total_approved, stopped.seats_in_use), (2, 2));
    assert_eq!(
        stopped.total_rejected, 0,
        "cancellation is not admission pressure"
    );
    let cancelled = plans
        .inspect_materialization_request(IdempotencyKey::from_bytes([0x62; 16]))
        .unwrap()
        .unwrap();
    assert_eq!(cancelled.status, MaterializationRequestStatus::Rejected);
    assert!(cancelled.approved_voucher_id.is_none());
    assert_eq!(node_state(&plans, ids[3], 1), PlanNodeState::Cancelled);
    for &window in &[0, 1, 2] {
        let held = one_cycle(&root, window);
        assert_eq!((held.total_selected, held.seats_in_use), (0, 2));
        assert_eq!(node_state(&plans, ids[0], 1), PlanNodeState::Declared);
    }
    let resumed = one_cycle(&root, 3);
    assert_eq!((resumed.total_approved, resumed.seats_in_use), (1, 3));
    assert_eq!(node_state(&plans, ids[0], 1), PlanNodeState::Materializing);
}

// The first wall issuance falls between selection and drive. Complete
// the adoption on another connection while the report is in flight.
struct FinishOnIssue {
    peer: SqlitePlanAuthority,
    tasks: Arc<SqliteTaskAuthority>,
    key: IdempotencyKey,
}

impl WallSource for FinishOnIssue {
    fn now_ms(&self) -> Result<u64, AuthorityClockError> {
        let request = self
            .peer
            .inspect_materialization_request(self.key)
            .unwrap()
            .unwrap();
        if request.status == MaterializationRequestStatus::Pending {
            let count = self.peer.inspect_declared_task_node_count().unwrap();
            let facts = self.tasks.answer_plan_materialization(count - 1).unwrap();
            self.peer
                .resolve_materialization(MaterializationResolution {
                    request_key: self.key,
                    resolved_at_ms: 3_000,
                    verdict: MaterializationAdmissionVerdict::Approved(MaterializationAdmission {
                        profile_id: facts.profile_id.to_owned(),
                        projected_task_nodes: facts.projected_task_nodes,
                        projected_active_working_set: facts.projected_active_working_set,
                    }),
                })
                .unwrap();
        }
        Ok(50_000)
    }
}

#[test]
fn global_window_rotates_after_a_fresh_round_beside_a_stale_adoption() {
    let root = TempRoot::new("stale-adoption-rotation");
    let path = root.0.join("plans.sqlite3");
    let plans = Arc::new(SqlitePlanAuthority::open(&path).unwrap());
    for key in [1, 2] {
        ready_plan(&plans, key, 3);
    }
    let ids = plans.list_plan_ids().unwrap();
    let node_id = node_id_of(&plans, ids[0], 1);
    let key = IdempotencyKey::from_bytes([0x61; 16]);
    plans
        .request_materialization(MaterializationRequest {
            plan_id: ids[0],
            node_id,
            idempotency_key: key,
            requested_at_ms: 2_000,
        })
        .unwrap();
    let tasks = Arc::new(SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).unwrap());
    let wall = FinishOnIssue {
        peer: SqlitePlanAuthority::open(path).unwrap(),
        tasks: Arc::clone(&tasks),
        key,
    };
    let clock = AuthorityClock::open_with_wall_source(root.0.join("clock"), wall).unwrap();
    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        tasks,
        Arc::new(clock),
        MaterializationDriverConfig {
            window: 2,
            poll_interval: Duration::from_millis(10),
            ..Default::default()
        },
    )
    .unwrap();
    wait_until("one peer approval and one fresh driver round", || {
        driver.health().completed_cycles > 0
    });
    let first = driver.health();
    assert_eq!(
        (
            first.seats_in_use,
            first.total_selected,
            first.total_approved
        ),
        (2, 1, 1)
    );
    assert_eq!(
        plans
            .inspect_materialization_request(key)
            .unwrap()
            .unwrap()
            .resolved_at_ms,
        Some(3_000)
    );
    cancel(&plans, ids[0], node_id, 0x62);
    wait_until("the next seat is taken", || {
        driver.health().total_approved >= 2
    });
    driver.stop();
    for id in ids {
        let held = plans
            .list_plan_nodes(id)
            .unwrap()
            .into_iter()
            .filter(|node| node.state == PlanNodeState::Materializing)
            .count();
        assert_eq!(held, 1, "the second plan must take the first released seat");
    }
}

#[test]
fn global_window_rotates_under_pressure_without_advancing_on_full_polls() {
    let root = TempRoot::new("fairness");
    let plans = Arc::new(SqlitePlanAuthority::open(root.0.join("plans.sqlite3")).unwrap());
    for key in 1..=8 {
        ready_plan(&plans, key, 1);
    }
    // The first plan has enough independent work to monopolize every
    // release. The other seven have one continuously ready node each.
    let ids = plans.list_plan_ids().unwrap();
    plans
        .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
            plan_id: Some(ids[0]),
            nodes: (1..=64).map(|n| node(n, n, None)).collect(),
            idempotency_key: IdempotencyKey::from_bytes([0x80; 16]),
            applied_at_ms: 1_500,
        })
        .unwrap();
    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::new(SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).unwrap()),
        fixed_clock(&root, 50_000),
        MaterializationDriverConfig {
            window: 4,
            poll_interval: Duration::from_millis(10),
            ..Default::default()
        },
    )
    .unwrap();
    wait_until("busy plan fills the window and holds it", || {
        driver.health().completed_cycles >= 3
    });
    let initial = driver.health();
    assert_eq!((initial.seats_in_use, initial.total_approved), (4, 4));
    let mut holder = ids[0];
    for (turn, &waiting) in (1_u8..).zip(&ids[1..]) {
        let held = plans
            .list_plan_nodes(holder)
            .unwrap()
            .into_iter()
            .find(|n| n.state == PlanNodeState::Materializing)
            .unwrap();
        cancel(&plans, holder, held.node_id, 0x90 + turn);
        let expected = 4 + u64::from(turn);
        wait_until("refill a released seat", || {
            driver.health().total_approved >= expected
        });
        let health = driver.health();
        assert_eq!((health.seats_in_use, health.total_approved), (4, expected));
        assert_eq!(
            node_state(&plans, waiting, 1),
            PlanNodeState::Materializing,
            "the small plan must take release {turn} despite the first plan's backlog"
        );
        eprintln!(
            "small plan {turn} received release {turn} in cycle {}",
            health.completed_cycles
        );
        holder = waiting;
    }
    driver.stop();
}
