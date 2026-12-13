//! DEL-CAP A/B probe. One 10K fixture per arm, real driver cycles, clock
//! receipts and Task admission. Excludes poll sleep and thread startup.
//! The first-grant clock starts after seeding, cancellation clocks just
//! before the peer writes. Both stop when the refill cycle returns.
//!
//! Run separately with the release profile and a single test thread.

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use nlos_clock::WallSource;
use nlos_plan::{
    ApplyPlanRevisionRequest, MaterializationRequest, MaterializationRequestRecord,
    MaterializationRequestStatus, NodeTransitionRequest, PlanNodeDeclaration, PlanNodeKind,
    PlanNodeRecord, PlanNodeState,
};

use super::{
    AuthorityClock, AuthorityClockError, DriverWallClock, IdempotencyKey, MaterializationScheduler,
    Selector, SqlitePlanAuthority, SqliteTaskAuthority, TaskPlanId, boot_seed, run_cycle,
};

// 67 batches yield 201 measured waits for the three neighbouring plans.
const FRESH_TURNS: usize = 268;
const SAMPLES: usize = 200;
const WARMUP: usize = 8;
const NOW: u64 = 50_000;
const WIDTHS: [u64; 4] = [9_250, 250, 250, 250];

struct Root(PathBuf);
impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Keep wall-domain receipts comparable. Measure elapsed time with Instant.
struct FixedWall;
impl WallSource for FixedWall {
    fn now_ms(&self) -> Result<u64, AuthorityClockError> {
        Ok(NOW)
    }
}

fn key(domain: u64, sequence: usize) -> IdempotencyKey {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&domain.to_be_bytes());
    bytes[8..].copy_from_slice(&u64::try_from(sequence).unwrap().to_be_bytes());
    IdempotencyKey::from_bytes(bytes)
}

fn node(index: u64) -> PlanNodeDeclaration {
    PlanNodeDeclaration {
        node_key: u128::from(index).to_be_bytes(),
        kind: PlanNodeKind::AgentRole,
        binding_digest: [1; 32],
        dependency_keys: Vec::new(),
        input_selectors_digest: [2; 32],
        output_contract_digest: [3; 32],
        policy_digest: [4; 32],
        resource_ceiling_digest: [5; 32],
        conditions: None,
    }
}

fn seed(plans: &SqlitePlanAuthority) -> Vec<VecDeque<PlanNodeRecord>> {
    for index in 0..WIDTHS.len() {
        plans
            .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
                plan_id: None,
                nodes: vec![node(0)],
                idempotency_key: key(1, index),
                applied_at_ms: 1_000,
            })
            .unwrap();
    }
    // The large plan comes first regardless of the hash order of plan ids.
    let mut queues = Vec::new();
    for (index, id) in plans.list_plan_ids().unwrap().into_iter().enumerate() {
        plans
            .apply_plan_revision_ungated(ApplyPlanRevisionRequest {
                plan_id: Some(id),
                nodes: (0..WIDTHS[index]).map(node).collect(),
                idempotency_key: key(2, index),
                applied_at_ms: 1_500,
            })
            .unwrap();
        let mut records = plans.list_plan_nodes(id).unwrap();
        records.sort_by_key(|n| (n.first_declared_at_ms, n.node_id));
        queues.push(records.into());
    }
    assert_eq!(plans.inspect_declared_task_node_count().unwrap(), 10_000);
    queues
}

fn cancel(
    peer: &SqlitePlanAuthority,
    node: &PlanNodeRecord,
    from: PlanNodeState,
    key: IdempotencyKey,
) {
    peer.record_node_transition(NodeTransitionRequest {
        plan_id: node.plan_id,
        node_id: node.node_id,
        from_state: from,
        to_state: PlanNodeState::Cancelled,
        expected_declared_revision: node.declared_revision,
        idempotency_key: key,
        transitioned_at_ms: NOW,
    })
    .unwrap();
}

fn request(peer: &SqlitePlanAuthority, node: &PlanNodeRecord, key: IdempotencyKey) {
    peer.request_materialization(MaterializationRequest {
        plan_id: node.plan_id,
        node_id: node.node_id,
        idempotency_key: key,
        requested_at_ms: NOW,
    })
    .unwrap();
}

#[derive(Default)]
struct Results {
    first_us: Vec<u128>,
    timing: BTreeMap<&'static str, Vec<u128>>,
    trace: Vec<MaterializationRequestRecord>,
}

impl Results {
    fn push(&mut self, name: &'static str, us: u128) {
        self.timing.entry(name).or_default().push(us);
    }

    fn check_approval(&mut self, db: &SqlitePlanAuthority, expected: &PlanNodeRecord) {
        let mut history = db
            .inspect_node_materialization_requests(expected.plan_id, expected.node_id)
            .unwrap();
        assert_eq!(history.len(), 1);
        let row = history.pop().unwrap();
        assert_eq!(row.status, MaterializationRequestStatus::Approved);
        assert!(row.approved_voucher_id.is_some());
        self.trace.push(row);
    }
}

struct Driver<'a> {
    plans: &'a SqlitePlanAuthority,
    tasks: &'a SqliteTaskAuthority,
    scheduler: MaterializationScheduler,
    wall: DriverWallClock<'a>,
    last: Option<TaskPlanId>,
    select: Selector,
}

impl Driver<'_> {
    fn cycle(&mut self, grants: u64) -> (Instant, u128) {
        let start = Instant::now();
        let out = run_cycle(
            self.plans,
            self.tasks,
            &mut self.scheduler,
            &mut self.wall,
            &mut self.last,
            self.select,
        )
        .unwrap();
        let end = Instant::now();
        assert_eq!((out.passes, out.plans), (4, 4));
        assert_eq!(
            (out.selected, out.approved, out.rejected),
            (grants, grants, 0)
        );
        assert_eq!((out.seats_in_use, out.window), (1, 1));
        (end, (end - start).as_micros())
    }
}

fn fresh_turns(
    driver: &mut Driver<'_>,
    peer: &SqlitePlanAuthority,
    queues: &mut [VecDeque<PlanNodeRecord>],
    result: &mut Results,
) -> PlanNodeRecord {
    let mut held = None;
    let mut batch = Instant::now();
    // The four plans are continuously ready. Each batch starts with the
    // large plan, and each neighbour must receive releases 2, 3 and 4 in
    // order. Their elapsed wait includes the earlier plans' turns.
    for i in 0..WARMUP + FRESH_TURNS {
        let turn = i % WIDTHS.len();
        let next = queues[turn].pop_front().unwrap();
        let trigger = Instant::now();
        if turn == 0 {
            batch = trigger;
        }
        if let Some(previous) = held.take() {
            cancel(peer, &previous, PlanNodeState::Materializing, key(3, i));
        }
        let (end, us) = driver.cycle(1);
        assert_eq!(driver.last, Some(next.plan_id));
        result.check_approval(driver.plans, &next);
        if i < WIDTHS.len() {
            result.first_us.push((end - batch).as_micros());
        }
        if i >= WARMUP {
            result.push("cycle_fresh", us);
            result.push("cancel_to_refill", (end - trigger).as_micros());
            if turn != 0 {
                result.push("neighbour_wait", (end - batch).as_micros());
            }
        }
        held = Some(next);
    }
    held.unwrap()
}

fn measure(select: Selector) -> Results {
    let directory = std::env::temp_dir().join(format!("nlos-cycle-{}", boot_seed()));
    fs::create_dir(&directory).unwrap();
    let root = Root(directory);
    let path = root.0.join("plans.sqlite3");
    let plans = SqlitePlanAuthority::open(&path).unwrap();
    let peer = SqlitePlanAuthority::open(path).unwrap();
    let tasks = SqliteTaskAuthority::open(root.0.join("tasks.sqlite3")).unwrap();
    let clock = AuthorityClock::open_with_wall_source(root.0.join("clock"), FixedWall).unwrap();
    let mut queues = seed(&plans);
    let mut driver = Driver {
        plans: &plans,
        tasks: &tasks,
        scheduler: MaterializationScheduler::new(1),
        wall: DriverWallClock::new(&clock),
        last: None,
        select,
    };
    let mut result = Results::default();
    let mut held = fresh_turns(&mut driver, &peer, &mut queues, &mut result);
    let last_turn = driver.last;
    for i in 0..WARMUP + SAMPLES {
        let (_, us) = driver.cycle(0);
        assert_eq!(driver.last, last_turn);
        if i >= WARMUP {
            result.push("cycle_saturated", us);
        }
    }
    // Cancel a pending tail node via the second connection. The driver
    // must close that exact round, release its seat and refill in one poll.
    for i in 0..WARMUP + SAMPLES {
        cancel(&peer, &held, PlanNodeState::Materializing, key(4, i));
        let tail = queues[0].pop_back().unwrap();
        request(&peer, &tail, key(5, i));
        let next = queues[i % WIDTHS.len()].pop_front().unwrap();
        let trigger = Instant::now();
        cancel(&peer, &tail, PlanNodeState::WaitingResource, key(6, i));
        let (end, us) = driver.cycle(1);
        assert_eq!(driver.last, Some(next.plan_id));
        let closed = plans
            .inspect_materialization_request(key(5, i))
            .unwrap()
            .unwrap();
        assert!(closed.is_cancelled_by_plan());
        result.trace.push(closed);
        result.check_approval(&plans, &next);
        if i >= WARMUP {
            result.push("cycle_pending_cancel", us);
            result.push("pending_cancel_to_refill", (end - trigger).as_micros());
        }
        held = next;
    }
    for i in 0..WARMUP + SAMPLES {
        cancel(&peer, &held, PlanNodeState::Materializing, key(7, i));
        let next = queues[0].pop_front().unwrap();
        request(&peer, &next, key(8, i));
        let (_, us) = driver.cycle(1);
        assert_eq!(driver.last, last_turn);
        result.check_approval(&plans, &next);
        assert_eq!(result.trace.last().unwrap().idempotency_key, key(8, i));
        if i >= WARMUP {
            result.push("cycle_adopt", us);
        }
        held = next;
    }
    result
}

fn tails(values: &[u128]) -> (u128, u128) {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = |p: usize| sorted[(sorted.len() * p).div_ceil(100) - 1];
    (rank(95), rank(99))
}

// Compare each order independently. Whole cycles must improve by 20% at
// p95. All p99 and control p95 limits are 110% of baseline plus 2 ms.
fn within_tail_budget(baseline_us: u128, actual_us: u128) -> bool {
    actual_us * 10 <= baseline_us * 11 + 2_000 * 10
}

fn compare(order: &str, full: &Results, bounded: &Results) -> bool {
    assert_eq!(full.trace.len(), FRESH_TURNS + 3 * SAMPLES + 4 * WARMUP);
    assert_eq!(full.trace.len(), bounded.trace.len());
    for (a, b) in full.trace.iter().zip(&bounded.trace) {
        assert_eq!(a, b);
    }
    eprintln!(
        "{order} trace={} first_us full={:?} bounded={:?}",
        full.trace.len(),
        full.first_us,
        bounded.first_us
    );
    assert_eq!(full.timing.len(), 7);
    let mut passed = true;
    for (&name, values) in &full.timing {
        assert!(values.len() >= SAMPLES);
        let baseline = tails(values);
        let probe = tails(&bounded.timing[name]);
        assert_eq!(values.len(), bounded.timing[name].len());
        let p95_ok = if name.starts_with("cycle_") {
            probe.0 * 5 <= baseline.0 * 4
        } else {
            within_tail_budget(baseline.0, probe.0)
        };
        let p99_ok = within_tail_budget(baseline.1, probe.1);
        passed &= p95_ok && p99_ok;
        eprintln!(
            "{order} {name} n={} p95_p99_us full={baseline:?} bounded={probe:?} pass={}",
            values.len(),
            p95_ok && p99_ok
        );
    }
    passed
}

#[test]
#[ignore = "DEL-CAP 10K full-cycle A/B release probe; run alone with --test-threads=1"]
fn compare_global_window_cycle_latency() {
    eprintln!(
        "w=1 plans={WIDTHS:?} warmup={WARMUP} debug_assertions={}",
        cfg!(debug_assertions)
    );
    let full = MaterializationScheduler::select_with_occupancy;
    let bounded = MaterializationScheduler::select_bounded_with_occupancy;
    let a = measure(full);
    let b = measure(bounded);
    let ab = compare("AB", &a, &b);
    let b = measure(bounded);
    let a = measure(full);
    let ba = compare("BA", &a, &b);
    assert!(ab && ba, "one or more per-order latency budgets exceeded");
}
