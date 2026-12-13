//! Reproduce the daemon's first materialization cycle with two eligible nodes.
//! Compare a single plan and two plans while holding the node inputs fixed.

use nlos_clock::{AuthorityClock, AuthorityClockError, WallSource};
use nlos_plan::{
    ApplyPlanRevisionRequest, NodeTransitionRequest, PlanNodeDeclaration, PlanNodeKind,
    PlanNodeState, SqlitePlanAuthority,
};
use nlos_system_control::materialization_driver::{
    MaterializationDriver, MaterializationDriverConfig,
};
use nlos_task::SqliteTaskAuthority;
use nlos_types::IdempotencyKey;
use std::{
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

struct FixedWall;

impl WallSource for FixedWall {
    fn now_ms(&self) -> Result<u64, AuthorityClockError> {
        Ok(50_000)
    }
}

fn node(key: u8) -> PlanNodeDeclaration {
    PlanNodeDeclaration {
        node_key: [key; 16],
        kind: PlanNodeKind::AgentRole,
        binding_digest: [key; 32],
        dependency_keys: vec![],
        input_selectors_digest: [key; 32],
        output_contract_digest: [key; 32],
        policy_digest: [key; 32],
        resource_ceiling_digest: [key; 32],
        conditions: None,
    }
}

fn run(label: &str, per_plan: usize, window: u64) -> u64 {
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("{label}-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let plans = Arc::new(SqlitePlanAuthority::open(root.join("plans.sqlite3")).unwrap());
    let mut nodes = Vec::new();
    for (index, keys) in [10, 11].chunks(per_plan).enumerate() {
        let plan_id = plans
            .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
                plan_id: None,
                nodes: keys.iter().copied().map(node).collect(),
                idempotency_key: IdempotencyKey::from_bytes([0x11 + index as u8; 16]),
                applied_at_ms: 1_000,
            })
            .unwrap()
            .receipt()
            .plan_id;
        for record in plans.list_plan_nodes(plan_id).unwrap() {
            let key = record.node_key[0];
            plans
                .record_node_transition(NodeTransitionRequest {
                    plan_id,
                    node_id: record.node_id,
                    from_state: PlanNodeState::Declared,
                    to_state: PlanNodeState::Eligible,
                    expected_declared_revision: 1,
                    idempotency_key: IdempotencyKey::from_bytes([0x80 + key; 16]),
                    transitioned_at_ms: 2_000,
                })
                .unwrap();
            nodes.push((key, plan_id, record.node_id));
        }
    }
    nodes.sort_by_key(|row| row.0);
    let states = || {
        nodes
            .iter()
            .map(|&(_, plan, id)| plans.inspect_node(plan, id).unwrap().unwrap().state)
            .collect::<Vec<_>>()
    };
    let before = states();
    assert_eq!(before, [PlanNodeState::Eligible; 2]);

    let mut driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::new(SqliteTaskAuthority::open(root.join("tasks.sqlite3")).unwrap()),
        Arc::new(AuthorityClock::open_with_wall_source(root.join("clock"), FixedWall).unwrap()),
        MaterializationDriverConfig {
            window,
            poll_interval: Duration::from_secs(5),
            ..Default::default()
        },
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(4);
    while driver.health().completed_cycles == 0 {
        assert!(Instant::now() < deadline, "first cycle timed out");
        thread::sleep(Duration::from_millis(2));
    }
    driver.stop();
    let h = driver.health();
    let after = states();
    let held = after
        .iter()
        .filter(|&&state| state == PlanNodeState::Materializing)
        .count() as u64;
    assert_eq!(h.completed_cycles, 1);
    assert_eq!(h.plans_driven, (2 / per_plan) as u64);
    assert_eq!(h.window, window);
    assert_eq!(h.seats_in_use, held);
    assert_eq!(h.total_approved, held);
    println!(
        "{label} plans={} nodes_each={per_plan} cycles={} window={} seats_in_use={} total_approved={} before={before:?} after={after:?}",
        h.plans_driven, h.completed_cycles, h.window, h.seats_in_use, h.total_approved
    );
    held
}

fn main() {
    assert_eq!(run("control", 2, 1), 1);
    let held = run("two-plans", 1, 1);
    assert_eq!(run("control-wide", 1, 2), 2);
    assert_eq!(held, 1, "two plans must share the single global seat");
}
