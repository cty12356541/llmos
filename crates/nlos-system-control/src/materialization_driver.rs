//! Production materialization drive for the resident daemon (W54-2:
//! the "built but not powered" registry item — `MaterializationScheduler`
//! had zero production references, so the plan→materialization→task
//! admission chain never turned under a real assembly).
//!
//! [`crate::materialization_driver::MaterializationDriver`] is the daemon's materialization worker
//! thread, lifecycle-shaped exactly like
//! [`nlos_commit_coordinator::TaskAuthorityCommitRecoveryWorker`]: a
//! named dedicated thread, idempotent start/stop with join, a read-only
//! health face, per-failure exponential backoff, and a terminal `Faulted`
//! state after a configurable run of consecutive failed cycles — never a
//! panic.
//!
//! Each cycle enumerates **every** durable plan and takes a store-wide
//! occupancy snapshot. The [bounded selector](nlos_plan::MaterializationScheduler::select_bounded_with_occupancy)
//! uses the indexed ready queues and revisits outstanding reservations
//! even when the window is full. The [worker](nlos_plan::MaterializationScheduler::drive_with_new_round_count)
//! rechecks the bound when reserving a seat, consults Task admission and
//! resolves the gate. A fresh request advances the plan rotation.
//!
//! The bounded scan records skips only for nodes it visits. Driver health
//! counts passes and gate activity independently of that diagnostic list.
//! Use the [full selector](nlos_plan::MaterializationScheduler::select_with_occupancy)
//! for the per-node skip inventory under the same store-wide snapshot.
//!
//! **Consult boundary**: the Task-side consumption path
//! (`SqliteTaskAuthority::answer_plan_materialization`) is mapped 1:1
//! onto [`nlos_plan::AdmissionConsult`] by the private adapter in this
//! module — the assembler wiring the scheduler's contract assigns to
//! slice-k; denials map to typed rejections (the window-shrink facts),
//! other Task errors stay `Err` (a failed consult leaves the round
//! `PENDING` for the next pass to adopt).
//!
//! **Error policy**: typed gate refusals and admission denials are
//! per-node scheduler decisions, not failures — the driver keeps
//! running. Only storage failures (plan enumeration or a pass aborting
//! with [`nlos_plan::PlanStoreError`]) fail a cycle: each failure
//! consumes one unit of the consecutive-failure budget with exponential
//! backoff, and an exhausted budget faults the thread terminally
//! (the daemon's service owner restarts it by reassembling). Nothing
//! here panics; a panicking pass is caught and surfaced as `Faulted`.
//!
//! **Wall timing (F10/W61-A)**: every `at_ms` the scheduler stamps into
//! durable gate-round markers (`requested_at_ms`, `resolved_at_ms`) is
//! issued by the caller's [`nlos_clock::AuthorityClock`] wall domain, never the bare
//! system clock — a read-only [`nlos_clock::AuthorityClock::inspect_wall`] high-water
//! for passes that stamp nothing durable, and a fresh domain-separated
//! [`nlos_clock::AuthorityClock::wall_now`] issuance for productive passes (the dense
//! durable semantics those markers record), so a system-clock rollback or
//! driver restart cannot stamp a marker earlier than any previously issued
//! reading.
//!
//! **Ecosystem selector: deliberately not wired this lane.** The gate
//! the driver turns enforces dependency readiness and Task admission;
//! nodes whose structured conditions need ecosystem resolution are left
//! to the later lane that owns selector wiring — the scheduler battery's
//! selection semantics are unchanged by this module.

use std::error::Error;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use nlos_clock::{AuthorityClock, AuthorityClockError, NowRequest};
use nlos_plan::{
    AdmissionConsult, AdmissionConsultOutcome, MaterializationAdmission, MaterializationRejection,
    MaterializationScheduler, PlanStoreError, SchedulerPassSummary, SqlitePlanAuthority,
};
use nlos_task::{MaterializationAdmissionFacts, SqliteTaskAuthority, TaskStoreError};
use nlos_types::{IdempotencyKey, TaskPlanId};
use sha2::{Digest, Sha256};

/// Lifecycle tuning for the daemon's materialization driver.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MaterializationDriverConfig {
    /// Global window for distinct nodes with a pending gate round or
    /// a window-band state. Rehydration retains the node's existing seat.
    /// The driver never exercises the controller growth lever (`set_window`).
    pub window: u64,
    /// Delay after a completely successful cycle, including an empty one.
    pub poll_interval: Duration,
    /// Maximum delay after consecutive failed cycles.
    pub max_backoff: Duration,
    /// Consecutive failed cycles before the driver faults terminally.
    pub failure_threshold: usize,
}

impl Default for MaterializationDriverConfig {
    fn default() -> Self {
        Self {
            window: 8,
            poll_interval: Duration::from_millis(200),
            max_backoff: Duration::from_secs(5),
            failure_threshold: 8,
        }
    }
}

/// Observable driver lifecycle. `Faulted` and `Stopped` are terminal for
/// one driver instance; durable plans remain available to a newly started
/// driver.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MaterializationDriverState {
    Starting,
    Running,
    BackingOff,
    Faulted,
    Stopped,
}

/// Read-only snapshot for daemon health and supervision. The counters
/// aggregate every plan the driver has driven. The window is in-memory
/// policy; seats are read from durable rows, including after a restart.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterializationDriverHealth {
    pub state: MaterializationDriverState,
    /// Driver cycles completed (pass attempts over the whole plan set).
    pub completed_cycles: u64,
    /// Plans enumerated by the last cycle.
    pub plans_driven: u64,
    /// Cumulative scheduler passes (one per plan per cycle).
    pub passes: u64,
    /// Requests sent for consultation, including live adoptions.
    pub total_selected: u64,
    /// Newly approved rounds, excluding replays.
    pub total_approved: u64,
    /// Newly rejected rounds, excluding plan cancellations and replays.
    pub total_rejected: u64,
    /// The scheduler's window after the last completed pass.
    pub window: u64,
    /// Distinct occupied nodes across all plans after the last cycle.
    pub seats_in_use: u64,
    pub consecutive_failed_cycles: usize,
    pub retry_delay: Option<Duration>,
    /// Health-safe diagnostic for the last failed cycle (typed plan
    /// failures live in the scheduler decision trail and the plan
    /// authority's durable rows).
    pub last_failure: Option<String>,
}

impl Default for MaterializationDriverHealth {
    fn default() -> Self {
        Self {
            state: MaterializationDriverState::Starting,
            completed_cycles: 0,
            plans_driven: 0,
            passes: 0,
            total_selected: 0,
            total_approved: 0,
            total_rejected: 0,
            window: 0,
            seats_in_use: 0,
            consecutive_failed_cycles: 0,
            retry_delay: None,
            last_failure: None,
        }
    }
}

/// Failure to create the driver. No durable state has been changed solely
/// by constructing the handle.
#[derive(Debug)]
pub enum MaterializationDriverStartError {
    InvalidConfig(&'static str),
    Spawn(std::io::Error),
}

impl fmt::Display for MaterializationDriverStartError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(reason) => {
                write!(formatter, "invalid materialization driver config: {reason}")
            }
            Self::Spawn(error) => {
                write!(formatter, "could not spawn materialization driver: {error}")
            }
        }
    }
}

impl Error for MaterializationDriverStartError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidConfig(_) => None,
            Self::Spawn(error) => Some(error),
        }
    }
}

/// Daemon-owned lifecycle handle for the materialization drive.
///
/// The driver owns no canonical state: its thread drives the shared plan
/// authority through the W31-A gate faces and the shared task authority
/// through the read-only consult, so it can always be replaced after a
/// crash or fault from their durable prefix (pending gate rounds are
/// adopted by the next pass of a fresh driver).
pub struct MaterializationDriver {
    stop_tx: SyncSender<()>,
    join: Option<JoinHandle<()>>,
    health: Arc<Mutex<MaterializationDriverHealth>>,
}

impl MaterializationDriver {
    /// Starts the dedicated driver thread: one scheduler instance over
    /// the whole plan set, the Task authority's consumption path as the
    /// admission consult, the daemon's durable clock as the wall-time
    /// source for gate-round markers (see the module docs), and the
    /// config's window and cadence. The first cycle runs immediately;
    /// `poll_interval` applies only after it.
    ///
    /// # Errors
    ///
    /// Returns before spawning for an invalid config, or when the OS
    /// cannot create the driver thread.
    pub fn start(
        plans: Arc<SqlitePlanAuthority>,
        tasks: Arc<SqliteTaskAuthority>,
        clock: Arc<AuthorityClock>,
        config: MaterializationDriverConfig,
    ) -> Result<Self, MaterializationDriverStartError> {
        validate_config(config)?;
        let (stop_tx, stop_rx) = sync_channel(1);
        let health = Arc::new(Mutex::new(MaterializationDriverHealth::default()));
        let thread_health = Arc::clone(&health);
        let join = thread::Builder::new()
            .name("plan-materialization-driver".to_string())
            .spawn(move || {
                let outcome = catch_unwind(AssertUnwindSafe(|| {
                    run_driver(&plans, &tasks, &clock, config, &stop_rx, &thread_health);
                }));
                if outcome.is_err() {
                    let mut current = lock(&thread_health);
                    current.state = MaterializationDriverState::Faulted;
                    current.retry_delay = None;
                    current.last_failure = Some("materialization driver panicked".to_string());
                }
            })
            .map_err(MaterializationDriverStartError::Spawn)?;
        Ok(Self {
            stop_tx,
            join: Some(join),
            health,
        })
    }

    #[must_use]
    pub fn health(&self) -> MaterializationDriverHealth {
        lock(&self.health).clone()
    }

    /// Requests shutdown and joins the dedicated thread. Repeated calls
    /// are harmless.
    pub fn stop(&mut self) {
        let _ = self.stop_tx.try_send(());
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for MaterializationDriver {
    fn drop(&mut self) {
        self.stop();
    }
}

fn validate_config(
    config: MaterializationDriverConfig,
) -> Result<(), MaterializationDriverStartError> {
    if config.poll_interval.is_zero() {
        return Err(MaterializationDriverStartError::InvalidConfig(
            "poll_interval must be non-zero",
        ));
    }
    if config.max_backoff < config.poll_interval {
        return Err(MaterializationDriverStartError::InvalidConfig(
            "max_backoff must be at least poll_interval",
        ));
    }
    if config.failure_threshold == 0 {
        return Err(MaterializationDriverStartError::InvalidConfig(
            "failure_threshold must be non-zero",
        ));
    }
    Ok(())
}

/// One cycle's aggregate, folded into the health snapshot.
struct CycleOutcome {
    plans: u64,
    passes: u64,
    selected: u64,
    approved: u64,
    rejected: u64,
    window: u64,
    seats_in_use: u64,
}

fn run_driver(
    plans: &SqlitePlanAuthority,
    tasks: &SqliteTaskAuthority,
    clock: &AuthorityClock,
    config: MaterializationDriverConfig,
    stop_rx: &Receiver<()>,
    health: &Mutex<MaterializationDriverHealth>,
) {
    lock(health).state = MaterializationDriverState::Running;
    let mut scheduler = MaterializationScheduler::new(config.window);
    let mut wall = DriverWallClock::new(clock);
    let mut last_served = None;
    loop {
        let next_delay = match run_cycle(
            plans,
            tasks,
            &mut scheduler,
            &mut wall,
            &mut last_served,
            MaterializationScheduler::select_bounded_with_occupancy,
        ) {
            Ok(outcome) => {
                let mut current = lock(health);
                current.state = MaterializationDriverState::Running;
                current.completed_cycles = current.completed_cycles.saturating_add(1);
                current.plans_driven = outcome.plans;
                current.passes = current.passes.saturating_add(outcome.passes);
                current.total_selected = current.total_selected.saturating_add(outcome.selected);
                current.total_approved = current.total_approved.saturating_add(outcome.approved);
                current.total_rejected = current.total_rejected.saturating_add(outcome.rejected);
                current.window = outcome.window;
                current.seats_in_use = outcome.seats_in_use;
                current.consecutive_failed_cycles = 0;
                current.retry_delay = None;
                current.last_failure = None;
                config.poll_interval
            }
            Err(error) => {
                let consecutive = {
                    let mut current = lock(health);
                    current.consecutive_failed_cycles =
                        current.consecutive_failed_cycles.saturating_add(1);
                    current.last_failure = Some(error.to_string());
                    current.consecutive_failed_cycles
                };
                if consecutive >= config.failure_threshold {
                    let mut current = lock(health);
                    current.state = MaterializationDriverState::Faulted;
                    current.retry_delay = None;
                    return;
                }
                let delay = retry_delay(config, consecutive);
                let mut current = lock(health);
                current.state = MaterializationDriverState::BackingOff;
                current.retry_delay = Some(delay);
                delay
            }
        };

        match stop_rx.recv_timeout(next_delay) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => {
                let mut current = lock(health);
                current.state = MaterializationDriverState::Stopped;
                current.retry_delay = None;
                return;
            }
        }
    }
}

/// One cycle's storage failure: a plan-authority failure, or the clock
/// authority refusing the durable wall read. The clock is storage too —
/// both variants consume one unit of the consecutive-failure budget; the
/// driver must never fall back to guessing a wall time.
#[derive(Debug)]
enum CycleError {
    Plan(PlanStoreError),
    Clock(AuthorityClockError),
}

impl fmt::Display for CycleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plan(error) => write!(formatter, "{error}"),
            Self::Clock(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for CycleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Plan(error) => Some(error),
            Self::Clock(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod scale_probe;

// The full-scan control in the release probe shares this exact cycle,
// including occupancy checks, clock issuance, admission and error handling.
type Selector = fn(
    &MaterializationScheduler,
    &SqlitePlanAuthority,
    TaskPlanId,
    u64,
) -> Result<nlos_plan::SelectionReport, PlanStoreError>;

/// One cycle: enumerate the plan set and drive one scheduler pass per
/// plan. The scheduler (and therefore the window) is shared across the
/// whole store — the designed global tier.
///
/// # Errors
///
/// Fails with the first storage failure (enumeration, the clock's wall
/// read, or a pass abort); per-node gate refusals and admission denials
/// are scheduler decisions, not errors.
fn run_cycle(
    plans: &SqlitePlanAuthority,
    tasks: &SqliteTaskAuthority,
    scheduler: &mut MaterializationScheduler,
    wall: &mut DriverWallClock<'_>,
    last_served: &mut Option<TaskPlanId>,
    select: Selector,
) -> Result<CycleOutcome, CycleError> {
    let mut plan_ids = plans.list_plan_ids().map_err(CycleError::Plan)?;
    // Start after the last plan that took a fresh turn. An idle poll or
    // adoption must not consume a waiting plan's turn. Keying by id
    // rather than index tolerates new plans inserted between cycles.
    if let Some(previous) = *last_served {
        let next = plan_ids.partition_point(|id| *id <= previous);
        plan_ids.rotate_left(next);
    }
    if plans
        .has_cancelled_materializations()
        .map_err(CycleError::Plan)?
    {
        let at_ms = wall.issued_ms().map_err(CycleError::Clock)?;
        plans
            .close_cancelled_materializations(at_ms)
            .map_err(CycleError::Plan)?;
    }
    let mut occupied = plans
        .inspect_materialization_seats()
        .map_err(CycleError::Plan)?;
    let consult = TaskAuthorityMaterializationConsult { tasks };
    let mut outcome = CycleOutcome {
        plans: u64::try_from(plan_ids.len()).unwrap_or(u64::MAX),
        passes: 0,
        selected: 0,
        approved: 0,
        rejected: 0,
        window: scheduler.window(),
        seats_in_use: 0,
    };
    for plan_id in plan_ids {
        let report = select(scheduler, plans, plan_id, occupied).map_err(CycleError::Plan)?;
        // Lazy durable issuance: only a pass that drives selections can
        // stamp durable gate-round markers, so only that pass advances the
        // clock's wall domain (an idle daemon issues no wall receipts at
        // all); skip-only passes observe the read-only durable high-water
        // for their in-memory decision trail instead.
        let at_ms = if report.selections.is_empty() {
            wall.passive_ms().map_err(CycleError::Clock)?
        } else {
            wall.issued_ms().map_err(CycleError::Clock)?
        };
        let (summary, new_rounds) = scheduler
            .drive_with_new_round_count(plans, &report, &consult, at_ms)
            .map_err(CycleError::Plan)?;
        if !report.selections.is_empty() {
            if new_rounds > 0 {
                *last_served = Some(plan_id);
            }
            // A failed consult keeps a pending seat; a rejected adoption
            // releases one. Read the rows instead of inferring a delta.
            occupied = plans
                .inspect_materialization_seats()
                .map_err(CycleError::Plan)?;
        }
        fold_pass(&mut outcome, &summary);
    }
    outcome.seats_in_use = plans
        .inspect_materialization_seats()
        .map_err(CycleError::Plan)?;
    Ok(outcome)
}

fn fold_pass(outcome: &mut CycleOutcome, summary: &SchedulerPassSummary) {
    outcome.passes = outcome.passes.saturating_add(1);
    outcome.selected = outcome.selected.saturating_add(summary.selected);
    outcome.approved = outcome.approved.saturating_add(summary.approved);
    outcome.rejected = outcome.rejected.saturating_add(summary.rejected);
    outcome.window = summary.window_after;
}

/// The production-shaped Worker-tier consult boundary: the Task
/// authority's consumption path (`answer_plan_materialization`, W31-A)
/// mapped onto the scheduler's typed consult outcome — the same wiring
/// the scheduler battery and the G3 battery drive inline. A typed
/// admission denial is a `Denied` answer (the window-shrink fact);
/// every other Task error stays `Err` (a failed consult leaves the
/// round `PENDING` for the next pass to adopt).
struct TaskAuthorityMaterializationConsult<'a> {
    tasks: &'a SqliteTaskAuthority,
}

impl AdmissionConsult for TaskAuthorityMaterializationConsult<'_> {
    type Error = TaskStoreError;

    fn consult_materialization(
        &self,
        other_declared_task_nodes: u64,
    ) -> Result<AdmissionConsultOutcome, TaskStoreError> {
        match self
            .tasks
            .answer_plan_materialization(other_declared_task_nodes)
        {
            Ok(MaterializationAdmissionFacts {
                profile_id,
                projected_task_nodes,
                projected_active_working_set,
            }) => Ok(AdmissionConsultOutcome::Admitted(
                MaterializationAdmission {
                    profile_id: profile_id.to_string(),
                    projected_task_nodes,
                    projected_active_working_set,
                },
            )),
            Err(TaskStoreError::WorkingSetAdmissionDenied {
                profile_id,
                active_count,
                max_active_working_set,
            }) => Ok(AdmissionConsultOutcome::Denied(
                MaterializationRejection::WorkingSetFull {
                    profile_id: profile_id.to_string(),
                    active_count,
                    max_active_working_set,
                },
            )),
            Err(TaskStoreError::TaskNodeAdmissionDenied {
                profile_id,
                task_count,
                max_task_nodes,
            }) => Ok(AdmissionConsultOutcome::Denied(
                MaterializationRejection::TaskNodeCapExceeded {
                    profile_id: profile_id.to_string(),
                    task_count,
                    max_task_nodes,
                },
            )),
            Err(other) => Err(other),
        }
    }
}

fn retry_delay(config: MaterializationDriverConfig, consecutive_failures: usize) -> Duration {
    let exponent = u32::try_from(consecutive_failures.saturating_sub(1))
        .unwrap_or(u32::MAX)
        .min(31);
    config
        .poll_interval
        .checked_mul(1_u32 << exponent)
        .unwrap_or(config.max_backoff)
        .min(config.max_backoff)
}

/// Domain separator keeping the driver's per-issuance wall keys distinct
/// from every other `AuthorityClock` idempotency domain (the command-wall
/// and handshake-wall keys of the control endpoints).
const DRIVER_WALL_DOMAIN: &[u8] = b"llmos/materialization-driver/wall/v1";

/// Derives the wall-issuance key for one driver instance's Nth durable
/// wall read. The boot seed only has to make keys unique across driver
/// instances — a restarted driver must never replay an earlier instance's
/// key (that would return its stale recorded reading and stamp old times
/// onto new gate rounds); it is never itself a timestamp.
fn driver_wall_key(boot_seed: u64, issuance: u64) -> IdempotencyKey {
    let mut hasher = Sha256::new();
    hasher.update(DRIVER_WALL_DOMAIN);
    hasher.update(boot_seed.to_le_bytes());
    hasher.update(issuance.to_le_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    let mut key = [0; 16];
    key.copy_from_slice(&digest[..16]);
    IdempotencyKey::from_bytes(key)
}

/// One-time per-instance seed for wall-key uniqueness only (F10/W61-A
/// classification: pure operational use — never a timestamp): the
/// OS-seeded std hasher finish mixed with the pid.
fn boot_seed() -> u64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher as _, Hasher as _};

    RandomState::new().build_hasher().finish() ^ u64::from(std::process::id())
}

/// Durable wall timing for the scheduler's gate rounds (F10/W61-A): the
/// `at_ms` handed to `drive` becomes durable plan markers
/// (`requested_at_ms`, `resolved_at_ms`), so it comes from the
/// [`AuthorityClock`]'s wall domain — `max(durable watermark, system
/// clock)` under a fresh idempotency key per productive pass — never from
/// the bare system clock. A system-clock rollback or driver restart
/// therefore cannot stamp a marker earlier than any previously issued
/// reading.
struct DriverWallClock<'a> {
    clock: &'a AuthorityClock,
    boot_seed: u64,
    issuance: u64,
}

impl<'a> DriverWallClock<'a> {
    fn new(clock: &'a AuthorityClock) -> Self {
        Self {
            clock,
            boot_seed: boot_seed(),
            issuance: 0,
        }
    }

    /// Read-only durable wall high-water ([`AuthorityClock::inspect_wall`]:
    /// no durable side effect) for passes that stamp nothing durable —
    /// the honest "last known" instant for in-memory decision-trail
    /// markers, without minting a receipt per idle pass.
    fn passive_ms(&self) -> Result<u64, AuthorityClockError> {
        Ok(self.clock.inspect_wall()?.as_u64())
    }

    /// Durable dense wall issuance for passes that drive gate rounds: a
    /// fresh domain-separated key per issuance, so every productive pass
    /// observes the monotone `max(watermark, system)` reading and records
    /// its receipt durably (replays across a crash re-read the original
    /// reading, never a double jump).
    fn issued_ms(&mut self) -> Result<u64, AuthorityClockError> {
        self.issuance = self.issuance.saturating_add(1);
        Ok(self
            .clock
            .wall_now(NowRequest {
                idempotency_key: driver_wall_key(self.boot_seed, self.issuance),
            })?
            .reading()
            .as_u64())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
