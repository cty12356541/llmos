//! Resident `system_control` daemon (`daemon` feature, cross-platform).
//!
//! Decision D5: this module closes the assembly gap between the desktop GUI
//! authenticated entry and the CLI plain entry when no desktop service
//! process is running. One daemon owns a state root, opens every real
//! authority under it (identity, clock, task, artifact, semantic, process,
//! resource, application, plan, channel+topic, operation store, and a tokio
//! runtime adapter), starts the [`TaskAuthorityCommitRecoveryWorker`] and
//! the [`MaterializationDriver`] (the W54-2 production wiring that powers
//! the W31-F materialization scheduler over the plan authority — periodic
//! select→gate-drive passes per durable plan, Task admission consult
//! included), and serves two local endpoints side by side:
//!
//! - **authenticated entry** — [`authenticated_serve_one_control`] (the GUI's
//!   only wiring shape; every connection answers the ADR-0011
//!   challenge-response handshake);
//! - **plain entry** — `serve_one` + [`RecoverySystemControl::handle_for_ipc`]
//!   for the `system-control-cli` binary.
//!
//! The two endpoints are platform-dispatched exactly like the `nlos-ipc`
//! transport and [`crate::auth`] entries they consume: Unix-domain sockets
//! on Unix, named pipes on Windows (see [`crate::auth::EndpointListener`]
//! and the default-endpoint derivation on [`DaemonOptions`]). Only transport
//! acquisition (bind/accept) and the endpoint-path form differ per platform;
//! handshake and exchange wire bytes are identical on every platform.
//!
//! Both entries share one handler construction path with every
//! `with_*_source` inspector seam wired **and the executor arms powered**
//! (W59-1, the F1/Lane-1 assembly): one daemon-private composite operation
//! executor composes the three landed operation executors — kill through
//! [`crate::process_kill_executor::ProcessAuthorityKillExecutor`] over the
//! daemon's process authority + in-process
//! [`nlos_process::SupervisorPidRegistry`] + the platform kill adapter,
//! throttle through
//! [`crate::resource_throttle_executor::ResourceDemandThrottleExecutor`]
//! over the daemon's resource authority (W44-SC1 durable decision ledger),
//! reclaim through
//! [`crate::working_set_reclaim_executor::WorkingSetReclaimExecutor`] over
//! the real task-authority occupancy face — and
//! [`crate::application_lifecycle_executor::ApplicationAuthorityLifecycleExecutor`]
//! powers the disable/uninstall arms (uninstall through the W27-D
//! task-activity gate over the daemon's own task authority). The arms with
//! no implementation anywhere — pause/resume/cancel — refuse fail-closed
//! with a typed `NOT_FOUND` naming the unwired arm, exactly like the
//! [`crate::UnwiredOperationCommandExecutor`] they replaced.
//!
//! ADR-0022 operator root issuance (fail-closed default): when
//! `DaemonOptions::operator_key_file` is configured, assembly opens the
//! capability authority under `<root>/capability`, bootstraps (or
//! idempotently replays) the operator principal from the checked key file
//! (64-hex Ed25519 seed, owner-only `0600` on Unix), and issues — or
//! deterministically replays, for the same key and parameters — one root
//! capability binding that principal over the root namespace, closing the
//! `issue_root_signed` production-caller gap. Unconfigured, none of this
//! happens: no capability authority is opened, the state root keeps its
//! pre-issuance layout, and the capability face stays exactly as it was.
//! The organizational envelope template (constraining the root to a
//! declared deployment subset) is a registered follow-up, out of scope.
//!
//! Honest registration-surface gap: the daemon owns the
//! [`nlos_process::SupervisorPidRegistry`] as an in-process, daemon-lifetime
//! instance, but no supervisor loop inside this daemon registers pid
//! mappings yet, so a kill against a never-registered target refuses typed
//! `NOT_FOUND` ("no supervisor os pid mapping is registered") — the honest
//! production behavior, not a fabricated signal. Hosts (and tests) seed
//! mappings through [`SystemControlDaemon::register_supervisor_pid`]; the
//! per-exchange platform-kill adapter snapshots the registry's current
//! pid map, mirroring the slice-k teardown usage.
//!
//! The `Process`/`Resource`/`Application` authorities are opened because the
//! daemon is the resident owner of the state root (and the worker drives the
//! resource half through its own `ResourceAuthority` handle, its semantic
//! half through its own `SemanticAuthority` handle); their
//! inspector adapters are composed **client-side** per the
//! `ControlReceipt::compose` contract, exactly like the CLI `--root` path —
//! and [`SystemControlDaemon::dispatch_command`] performs the isomorphic
//! daemon-side composition over the same authorities it owns, so the
//! in-process service-parity face carries the three composed inspections
//! without crossing a socket.
//!
//! Process/resource/application inspection therefore never crosses these
//! sockets as server-side state; the GET envelope still crosses for
//! authorization parity.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nlos_application::ApplicationAuthority;
use nlos_artifact::ArtifactStore;
use nlos_capability::blob_reference::{
    AuthorizedWorkspace, BLOB_REFERENCE_SERVICE, BlobConfig, BlobError, BlobReferenceService,
    RootedWorkspaceOpener, WorkspaceBinding, WorkspaceResolver,
};
use nlos_capability::service_call::{
    AuthorizationError, RuntimeCaller, ServiceAuthorizer, ServiceTime,
};
use nlos_capability::{
    CapabilityAuthority, CapabilityAuthorityError, CapabilityHandle, CapabilityIssueDecision,
    CapabilityIssueReceipt, CapabilityRecord, CapabilityRights, CapabilityTarget,
    DelegateCapabilityRequest, IssueRootCapabilityRequest, SignedDelegateCapabilityRequest,
    SignedIssueRootCapabilityRequest, delegate_command_message, issue_root_command_message,
};
use nlos_channel::{ChannelAuthority, ChannelAuthorityError};
use nlos_clock::{AuthorityClock, AuthorityClockError};
use nlos_commit_coordinator::{
    RecoveryWorkerConfig, RecoveryWorkerHealth, RecoveryWorkerStartError,
    TaskAuthorityCommitRecoveryWorker,
};
use nlos_driver_llm_http::llm_gateway::{
    ChildSessionBinding, Gateway, GatewayConfig, GatewayError, GatewayLimits, ModelAccounting,
    ModelPrice, PriceRegistry, SERVICE_NAME as LLM_GATEWAY_SERVICE,
};
use nlos_driver_llm_http::{
    DirectKeyPoolConfig, DirectKeyPoolScheduler, DirectKeySlotConfig, KeySelectionStrategy,
    LlmDriverError, LlmEnforcementShim, SecretCredential,
};
use nlos_identity::{
    BootstrapDecision, BootstrapPrincipalRequest, IdentityAuthority, IdentityAuthorityError,
    IdentityBinding, KeyPurpose,
};
use nlos_ipc::handshake::VerifiedPrincipalHandshake;
use nlos_ipc::handshake::transport::ServerHandshakeContext;
use nlos_ipc::handshake::transport::authenticated_serve_connection;
#[cfg(unix)]
use nlos_ipc::unix::UnixListenerAdapter;
#[cfg(windows)]
use nlos_ipc::windows::NamedPipeListenerAdapter;
use nlos_ipc::{
    OutboundResponse, PeerAuthorizer, PeerIdentity, TransportConfig, handshake::HandshakeError,
    serve_connection,
};
use nlos_notify::{NotificationService, NotifyError};
use nlos_plan::{PlanStoreError, SqlitePlanAuthority};
#[cfg(unix)]
use nlos_process::PosixPlatformKillAdapter;
#[cfg(windows)]
use nlos_process::WindowsPlatformKillAdapter;
use nlos_process::{
    KillScope, PlatformKillAdapter, PlatformKillAdapterError, PlatformKillAdapterOutcome,
    PlatformKillDecision, ProcessAuthority, ProcessAuthorityError, ProcessBindingRecord,
    RegisterSupervisorPidRequest, RequestPlatformKillRequest, SupervisorPidDecision,
    SupervisorPidEntry, SupervisorPidRegistry, SupervisorPidRegistryError,
};
use nlos_resource::{ResourceAuthority, ResourceAuthorityError};
use nlos_runtime::RuntimeError;
use nlos_runtime_tokio::{TokioRuntimeAdapter, TokioRuntimeConfig};
use nlos_schema::sabi::v1::{
    ControlCommand as SabiWireCommand, Envelope, ExchangeResponse, GetSystemControlRequest,
    RetryDirective, SabiErrorCode, SabiFailure, SabiRequestContext, SabiResponseContext, envelope,
};
use nlos_search::{SearchError, SearchService};
use nlos_semantic::{SemanticAuthority, SemanticAuthorityError};
use nlos_service_directory::SnapshotDirectory;
use nlos_store::{SqliteOperationStore, StoreError};
use nlos_task::{SqliteTaskAuthority, TASK_PROFILE_10K, TaskStoreError};
use nlos_topic::{TopicAuthority, TopicAuthorityError};
use nlos_types::{
    ApplicationId, CapabilityId, Generation, IdempotencyKey, NamespaceId, PrincipalId, ProcessId,
    SessionId, WorkspaceId,
};
use nlos_wait::{WaitAuthority, WaitAuthorityError};
use nlos_wasm_sandbox::tool_service::{SERVICE_NAME as TOOL_SANDBOX_SERVICE, ToolServiceClock};
use sha2::{Digest, Sha256};

use ed25519_dalek::Signer as _;

use crate::application_inspector::ApplicationAuthorityInspector;
use crate::application_lifecycle_executor::ApplicationAuthorityLifecycleExecutor;
use crate::auth::EndpointListener;
use crate::auth::directory_control::ServiceDirectorySurface;
use crate::auth::operation_control::OperationControlService;
use crate::auth::wait_control::DaemonWaitControl;
use crate::auth::{connection_verified_at_ms, serve_validated_with_control_services};
use crate::cell_inspector::LocalSingleNodeCellInspector;
use crate::channel_control::{
    AllowAllChannelControlAuthorizer, ChannelControlAuthorizer, ChannelControlService,
};
use crate::control::{
    CONTROL_CAPABILITY_GENERATION, CONTROL_CAPABILITY_SLOT, ControlCommand, ControlError,
    ControlReceipt,
};
use crate::desktop_enum::InMemoryDesktopControlSurface;
use crate::fiber_inspector::TokioExecutionFiberSource;
use crate::materialization_driver::{
    MaterializationDriver, MaterializationDriverConfig, MaterializationDriverHealth,
    MaterializationDriverStartError,
};
use crate::notify_inspector::NotificationServiceInspector;
use crate::operation_inspector::OperationStoreSource;
use crate::plan_inspector::PlanAuthorityTaskNodeSource;
use crate::process_inspector::ProcessAuthorityInspector;
use crate::process_kill_executor::ProcessAuthorityKillExecutor;
use crate::resource_inspector::ResourceAuthorityInspector;
use crate::resource_throttle_executor::ResourceDemandThrottleExecutor;
use crate::search_inspector::SearchServiceInspector;
use crate::topic_inspector::TopicAuthoritySource;
use crate::working_set_reclaim_executor::{
    TaskAuthorityWorkingSetOccupancy, WorkingSetReclaimExecutor,
};
use crate::{
    OperationCommandExecutor, RecoveryHealthSource, RecoverySystemControl, SystemControlAuthorizer,
};

/// Key validity ceiling for daemon-bootstrapped principals: 2100-01-01. Not
/// a secret; only an upper bound, mirroring the dev-fixture window.
const BOOTSTRAP_KEY_VALID_UNTIL_MS: u64 = 4_102_444_800_000;
/// ADR-0022 operator root-issuance constants. The issued root is a
/// ceiling-not-a-policy artifact: the operator key is the trust anchor, so
/// the conservative defaults bound only what the authority models natively —
/// the validity window reuses the daemon's bounded bootstrap ceiling (valid
/// from the deterministic epoch `0` through 2100-01-01) and the delegation
/// depth takes the capability crate's root-issuance fixture depth, small by
/// construction. The call limit stays unlimited (`None`): a root with a
/// numeric budget would silently brick the semantic admission chain when the
/// budget drained, and downstream attenuation remains the place to bound use.
const OPERATOR_ROOT_VALID_FROM_MS: u64 = 0;
const OPERATOR_ROOT_DELEGATION_DEPTH: u8 = 3;
const OPERATOR_ROOT_RIGHTS: CapabilityRights = CapabilityRights::SEMANTIC_APPEND
    .union(CapabilityRights::SEMANTIC_RETRACT)
    .union(CapabilityRights::SEMANTIC_ADJUDICATE)
    .union(CapabilityRights::DELEGATE);
/// Handshake nonce registry capacity for the authenticated endpoint. Sized
/// for the CONCURRENT-handshake era (W82-A sessions serve on their own
/// tasks): comfortably above [`DAEMON_MAX_SESSIONS`], so the registry's
/// oldest-first displacement cannot evict a legitimately in-flight nonce
/// while the session cap holds.
const HANDSHAKE_NONCE_CAPACITY: usize = 256;
/// Concurrent resident-session budget per endpoint (W82-A review finding:
/// unbounded per-connection tasks on Unix had no resource ceiling). A
/// connection arriving above the budget is closed fail-closed at accept
/// (the client's reconnect loop retries; resident sessions are unaffected).
/// Windows additionally enforces the kernel pipe-instance ceiling
/// ([`DAEMON_PIPE_INSTANCES`]) aligned with this budget.
const DAEMON_MAX_SESSIONS: usize = 64;
/// Default connection idle budget (W82-A): a persistent connection with no
/// inbound frame for this long is retired fail-closed (the resident client
/// reconnects — one handshake, not a per-exchange reconnect). Configurable
/// per daemon through [`DaemonOptions::with_connection_idle_timeout`].
pub const DAEMON_CONNECTION_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// Named-pipe instance budget for one daemon endpoint on Windows (the
/// `bind`/`accept` contract requires at least two instances: one listening,
/// one connected). W82-A re-evaluation for persistent connections: every
/// long-lived session holds one pipe instance for its whole lifetime (the
/// kernel enforces `max_instances`), so the budget bounds CONCURRENT
/// resident sessions at `instances - 1`. Aligned with the daemon-side
/// session cap ([`DAEMON_MAX_SESSIONS`] = 64 ⇒ 63 resident + 1 listening),
/// so both platforms enforce one consistent bound. Known overflow posture
/// (pre-existing adapter behavior, now reachable in steady state): the
/// client one past the budget connects at the kernel layer and is then
/// disconnected by the adapter's replacement-instance failure path — the
/// client's bounded reconnect loop retries until a slot frees. Honest
/// boundary: measured on code semantics only; not exercised on a real
/// Windows host from this lane (macOS dev machine) — three-platform CI
/// covers compilation.
#[cfg(windows)]
const DAEMON_PIPE_INSTANCES: usize = DAEMON_MAX_SESSIONS;

// Default endpoint-path derivation, centralized in this one place per OS
// form:
//
// - Unix — owner-only filesystem sockets inside the state root:
//   `<root>/system-control-auth.sock` and `<root>/system-control-plain.sock`
//   (byte-for-byte the historical defaults);
// - Windows — named pipes in the machine-global pipe namespace:
//   `\\.\pipe\llmos-system-control-{auth|plain}-<root-digest>`. The
//   namespace is shared by every process on the machine, so a 16-hex digest
//   of the state root's OS path bytes keeps distinct roots on distinct pipe
//   names; two daemons on the same root (same spelling) still collide
//   fail-closed at bind (the named-pipe first-instance flag), mirroring the
//   Unix stale-path posture without a filesystem artifact to unlink.
//
// The daemon never mixes forms: an explicit
// `DaemonOptions::with_auth_socket`/`with_plain_socket` override is used
// verbatim and must already carry the intended platform form, because the
// authenticated channel binding hashes exactly these path bytes on both
// ends.
//
/// Default authenticated-endpoint path, per-OS form (see the centralized
/// derivation rules above): `<root>/system-control-auth.sock` on Unix.
#[cfg(unix)]
fn auth_endpoint_default(root: &Path) -> PathBuf {
    root.join("system-control-auth.sock")
}

/// Default authenticated-endpoint path, per-OS form (see the centralized
/// derivation rules above): `\\.\pipe\llmos-system-control-auth-<digest>` on
/// Windows.
#[cfg(windows)]
fn auth_endpoint_default(root: &Path) -> PathBuf {
    default_pipe_endpoint("auth", root)
}

/// Default plain-endpoint path, per-OS form (see the centralized derivation
/// rules above): `<root>/system-control-plain.sock` on Unix.
#[cfg(unix)]
fn plain_endpoint_default(root: &Path) -> PathBuf {
    root.join("system-control-plain.sock")
}

/// Default plain-endpoint path, per-OS form (see the centralized derivation
/// rules above): `\\.\pipe\llmos-system-control-plain-<digest>` on Windows.
#[cfg(windows)]
fn plain_endpoint_default(root: &Path) -> PathBuf {
    default_pipe_endpoint("plain", root)
}

/// Windows default form: `\\.\pipe\llmos-system-control-<role>-<root-digest>`
/// with the digest domain-separated and truncated to 16 hex characters
/// (well inside the kernel's 256-character pipe-name bound).
#[cfg(windows)]
fn default_pipe_endpoint(role: &str, root: &Path) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(b"llmos/system-control-daemon/pipe-name/v1");
    hasher.update(root.as_os_str().as_encoded_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    PathBuf::from(format!(
        r"\\.\pipe\llmos-system-control-{role}-{}",
        hex(&digest[..8])
    ))
}

/// Typed ADR-0022 operator key-file contract failure: the configured
/// `--operator-key-file` violated the desktop-client key-file conventions
/// (existence/readability, the 64-hex Ed25519 seed format, or — on Unix —
/// the owner-only `0600` permission bits). The permission arm is a known
/// platform boundary: non-Unix hosts carry no POSIX mode bits on the file,
/// so only the existence and format arms are enforced there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperatorKeyFileError {
    /// The file cannot be read at all (absent path or I/O failure).
    Unreadable,
    /// The trimmed content is not exactly 64 hex characters of Ed25519 seed.
    NotHexSeed,
    /// Unix-only: the file mode carries group/other permission bits.
    #[cfg(unix)]
    InsecureMode(u32),
}

impl fmt::Display for OperatorKeyFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => {
                formatter.write_str("operator key file cannot be read (absent or unreadable)")
            }
            Self::NotHexSeed => {
                formatter.write_str("operator key file must hold 64 hex characters of Ed25519 seed")
            }
            #[cfg(unix)]
            Self::InsecureMode(mode) => {
                write!(
                    formatter,
                    "operator key file mode must be 0600 (found {mode:04o})"
                )
            }
        }
    }
}

impl Error for OperatorKeyFileError {}

/// Typed assembly failure. No durable state is changed solely by reporting
/// one of these; every authority the daemon already opened stays valid for
/// the caller to drop.
#[derive(Debug)]
pub enum DaemonError {
    Io(std::io::Error),
    Identity(IdentityAuthorityError),
    Clock(AuthorityClockError),
    Task(TaskStoreError),
    Artifact(nlos_artifact::ArtifactError),
    Semantic(SemanticAuthorityError),
    Process(ProcessAuthorityError),
    Resource(ResourceAuthorityError),
    Application(nlos_application::ApplicationAuthorityError),
    Plan(PlanStoreError),
    Channel(ChannelAuthorityError),
    Topic(TopicAuthorityError),
    Wait(WaitAuthorityError),
    Notify(NotifyError),
    Search(SearchError),
    Store(StoreError),
    Runtime(RuntimeError),
    Ipc(nlos_ipc::IpcError),
    Handshake(HandshakeError),
    Worker(RecoveryWorkerStartError),
    MaterializationDriver(MaterializationDriverStartError),
    /// The `--identity-key-file` content violates the 64-hex Ed25519 seed
    /// contract shared with the desktop client.
    KeyFile(&'static str),
    /// The ADR-0022 `--operator-key-file` violates the key-file contract
    /// (existence, seed format, or the Unix `0600` permission bits).
    OperatorKeyFile(OperatorKeyFileError),
    /// The ADR-0022 operator root issuance was rejected by the capability
    /// authority (identity resolution, signature gate, or storage failure).
    Capability(CapabilityAuthorityError),
    /// The W82-A directory snapshot rejected the daemon's own five-service
    /// registration set (duplicate bindings, bounds, or name validation).
    Directory(nlos_service_directory::RegistrationError),
    /// An ADR-0028 v1.1 service mount was requested but its host
    /// configuration was rejected. Unconfigured services stay absent.
    ServiceMount(String),
}

impl fmt::Display for DaemonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "daemon io: {error}"),
            Self::Identity(error) => write!(formatter, "identity authority: {error}"),
            Self::Clock(error) => write!(formatter, "authority clock: {error}"),
            Self::Task(error) => write!(formatter, "task authority: {error}"),
            Self::Artifact(error) => write!(formatter, "artifact store: {error}"),
            Self::Semantic(error) => write!(formatter, "semantic authority: {error}"),
            Self::Process(error) => write!(formatter, "process authority: {error}"),
            Self::Resource(error) => write!(formatter, "resource authority: {error}"),
            Self::Application(error) => write!(formatter, "application authority: {error}"),
            Self::Plan(error) => write!(formatter, "plan authority: {error}"),
            Self::Channel(error) => write!(formatter, "channel authority: {error}"),
            Self::Topic(error) => write!(formatter, "topic authority: {error}"),
            Self::Wait(error) => write!(formatter, "wait authority: {error}"),
            Self::Notify(error) => write!(formatter, "notification service: {error}"),
            Self::Search(error) => write!(formatter, "search service: {error}"),
            Self::Store(error) => write!(formatter, "operation store: {error}"),
            Self::Runtime(error) => write!(formatter, "runtime adapter: {error}"),
            Self::Ipc(error) => write!(formatter, "ipc endpoint: {error}"),
            Self::Handshake(error) => write!(formatter, "handshake context: {error}"),
            Self::Worker(error) => write!(formatter, "recovery worker: {error}"),
            Self::MaterializationDriver(error) => {
                write!(formatter, "materialization driver: {error}")
            }
            Self::KeyFile(reason) => write!(formatter, "identity key file: {reason}"),
            Self::OperatorKeyFile(error) => write!(formatter, "{error}"),
            Self::Capability(error) => write!(formatter, "operator root issuance: {error}"),
            Self::Directory(error) => write!(formatter, "directory snapshot: {error}"),
            Self::ServiceMount(reason) => write!(formatter, "service mount: {reason}"),
        }
    }
}

impl Error for DaemonError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Identity(error) => Some(error),
            Self::Clock(error) => Some(error),
            Self::Task(error) => Some(error),
            Self::Artifact(error) => Some(error),
            Self::Semantic(error) => Some(error),
            Self::Process(error) => Some(error),
            Self::Resource(error) => Some(error),
            Self::Application(error) => Some(error),
            Self::Plan(error) => Some(error),
            Self::Channel(error) => Some(error),
            Self::Topic(error) => Some(error),
            Self::Wait(error) => Some(error),
            Self::Notify(error) => Some(error),
            Self::Search(error) => Some(error),
            Self::Store(error) => Some(error),
            Self::Runtime(error) => Some(error),
            Self::Ipc(error) => Some(error),
            Self::Handshake(error) => Some(error),
            Self::Worker(error) => Some(error),
            Self::MaterializationDriver(error) => Some(error),
            Self::KeyFile(_) | Self::ServiceMount(_) => None,
            Self::OperatorKeyFile(error) => Some(error),
            Self::Capability(error) => Some(error),
            Self::Directory(error) => Some(error),
        }
    }
}

/// Daemon startup options.
pub struct DaemonOptions {
    /// State root every authority is opened under.
    pub root: PathBuf,
    /// Authenticated endpoint path; the per-OS default is derived from the
    /// root (see the centralized derivation rules above the
    /// `*_endpoint_default` helpers).
    pub auth_socket: Option<PathBuf>,
    /// Plain endpoint path; the per-OS default is derived from the root
    /// (see the centralized derivation rules above the
    /// `*_endpoint_default` helpers).
    pub plain_socket: Option<PathBuf>,
    /// Optional 64-hex Ed25519 seed file (the desktop client's 0600 key-file
    /// format). When present the daemon bootstraps (or idempotently replays)
    /// the matching principal in the identity authority so a client holding
    /// the same seed can authenticate.
    pub identity_key_file: Option<PathBuf>,
    /// Optional ADR-0022 operator root-issuance key file (the same 64-hex
    /// Ed25519 seed conventions as [`Self::identity_key_file`], plus the
    /// owner-only `0600` permission bits on Unix). Fail-closed default:
    /// unconfigured means no issuance step runs at all — no capability
    /// authority is opened under the state root and the capability face
    /// stays exactly as it was.
    pub operator_key_file: Option<PathBuf>,
    /// Optional purpose digest passed through to the ADR-0022 operator root
    /// (`None` issues a purpose-unbound root, matching the capability
    /// authority's root convention). Part of the issuance identity: a
    /// different digest derives a different root, not a replay.
    pub operator_purpose_digest: Option<[u8; 32]>,
    /// Recovery worker tuning; the first scan runs immediately on start.
    pub worker_config: RecoveryWorkerConfig,
    /// Materialization driver tuning (window, cadence, backoff, fault
    /// threshold); the first scheduler pass runs immediately on start.
    pub driver_config: MaterializationDriverConfig,
    /// Connection idle budget for the persistent serving loops (W82-A): a
    /// connection with no inbound frame for this long is closed fail-closed.
    /// Default [`DAEMON_CONNECTION_IDLE_TIMEOUT`]; must be non-zero (the
    /// serve primitive rejects zero as invalid config).
    pub connection_idle_timeout: Duration,
    /// ADR-0028 llm gateway mount. Disabled is the fail-closed default.
    /// [`LlmGatewayMode::Embedded`] is for in-process tests; the CLI only
    /// selects [`LlmGatewayMode::Discover`].
    pub llm_gateway: LlmGatewayMode,
    /// Absolute wasm host. Together with [`Self::tool_registry_manifest`]
    /// this mounts `tool_sandbox`. Neither path is discovered from `PATH`.
    pub wasm_sandbox_host: Option<PathBuf>,
    /// Static tool registry manifest. Required when a wasm host is set.
    pub tool_registry_manifest: Option<PathBuf>,
    /// One managed-local workspace for `blob_reference`.
    pub workspace: Option<WorkspaceMount>,
    /// When set, delegate purpose-bound service capabilities from the
    /// purpose-unbound operator root and copy them into that principal's
    /// new sessions. Unset stays fail-closed: the root itself is never
    /// inserted into a session slot.
    pub provision_service_capabilities: bool,
    /// When set, the first authenticated `llm_gateway` call from the
    /// operator principal opens a host-limited root account for that
    /// caller's application. Other principals stay unprovisioned.
    pub provision_llm_root_account: bool,
    /// Exact model ids installed in the gateway price table. Empty keeps
    /// `llm_chat` fail-closed.
    pub llm_priced_models: Vec<String>,
    /// One managed child of the operator, registered before any socket
    /// request. `attenuate_budget` selectors only look this up. An absent
    /// value never becomes a child account.
    pub llm_child_session: Option<LlmChildSessionSpec>,
}

/// Host-chosen identity of one managed LLM child session.
///
/// The principal is always the operator that owns the root account. The
/// application, process, generation, and session come from this spec, never
/// from an `attenuate_budget` selector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LlmChildSessionSpec {
    /// Application the parent caller must also present.
    pub application: ApplicationId,
    /// Process incarnation the child connection presents.
    pub process: ProcessId,
    /// Generation of [`Self::process`].
    pub process_generation: Generation,
    /// Session id the daemon adopts for that process incarnation.
    pub session: SessionId,
}

/// How the daemon obtains the llm enforcement shim.
#[derive(Clone, Debug, Default)]
pub enum LlmGatewayMode {
    /// Do not mount `llm_gateway`.
    #[default]
    Disabled,
    /// Discover a key pool. Failure fails assembly.
    Discover {
        /// Optional key-pool config path. `None` uses the shim's default lookup.
        keypool_config: Option<PathBuf>,
    },
    /// Synthetic in-process credential. Not selected by the production CLI.
    Embedded,
}

/// Host-configured workspace root for the blob reference service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceMount {
    /// Directory the daemon opens with ambient authority after rejecting symlinks.
    pub root: PathBuf,
    /// Workspace id presented by signed commands.
    pub workspace: WorkspaceId,
    /// Exact namespace of this workspace.
    pub namespace: NamespaceId,
    /// Workspace revision.
    pub revision: Generation,
}

impl DaemonOptions {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            auth_socket: None,
            plain_socket: None,
            identity_key_file: None,
            operator_key_file: None,
            operator_purpose_digest: None,
            worker_config: RecoveryWorkerConfig::default(),
            driver_config: MaterializationDriverConfig::default(),
            connection_idle_timeout: DAEMON_CONNECTION_IDLE_TIMEOUT,
            llm_gateway: LlmGatewayMode::Disabled,
            wasm_sandbox_host: None,
            tool_registry_manifest: None,
            workspace: None,
            provision_service_capabilities: false,
            provision_llm_root_account: false,
            llm_priced_models: Vec::new(),
            llm_child_session: None,
        }
    }

    /// Overrides the authenticated endpoint path (Unix socket path on Unix,
    /// `\\.\pipe\...` pipe name on Windows).
    #[must_use]
    pub fn with_auth_socket(mut self, path: impl Into<PathBuf>) -> Self {
        self.auth_socket = Some(path.into());
        self
    }

    /// Overrides the plain endpoint path (Unix socket path on Unix,
    /// `\\.\pipe\...` pipe name on Windows).
    #[must_use]
    pub fn with_plain_socket(mut self, path: impl Into<PathBuf>) -> Self {
        self.plain_socket = Some(path.into());
        self
    }

    /// Requests an Ed25519 seed bootstrap for the authenticated entry.
    #[must_use]
    pub fn with_identity_key_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.identity_key_file = Some(path.into());
        self
    }

    /// Requests the ADR-0022 operator root-issuance step: the daemon opens
    /// the capability authority under the state root, bootstraps (or
    /// idempotently replays) the operator principal from the key file, and
    /// issues — or replays, for the same key and parameters — one root
    /// capability binding that principal. Without this the issuance step and
    /// the capability authority stay absent (fail-closed default).
    #[must_use]
    pub fn with_operator_key_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.operator_key_file = Some(path.into());
        self
    }

    /// Overrides the ADR-0022 purpose digest of the issued root.
    #[must_use]
    pub const fn with_operator_purpose_digest(mut self, digest: Option<[u8; 32]>) -> Self {
        self.operator_purpose_digest = digest;
        self
    }

    /// Overrides the recovery worker tuning.
    #[must_use]
    pub const fn with_worker_config(mut self, config: RecoveryWorkerConfig) -> Self {
        self.worker_config = config;
        self
    }

    /// Overrides the materialization driver tuning.
    #[must_use]
    pub const fn with_driver_config(mut self, config: MaterializationDriverConfig) -> Self {
        self.driver_config = config;
        self
    }

    /// Overrides the connection idle budget of the persistent serving loops
    /// (W82-A): a connection with no inbound frame for this long is closed
    /// fail-closed. Zero is invalid (the serve primitive rejects it).
    #[must_use]
    pub const fn with_connection_idle_timeout(mut self, idle_timeout: Duration) -> Self {
        self.connection_idle_timeout = idle_timeout;
        self
    }

    /// Mounts `llm_gateway` by discovering a key pool. Discovery failure
    /// fails assembly.
    #[must_use]
    pub fn with_llm_gateway_discover(mut self, keypool_config: Option<PathBuf>) -> Self {
        self.llm_gateway = LlmGatewayMode::Discover { keypool_config };
        self
    }

    /// Mounts `llm_gateway` with a synthetic in-process credential.
    ///
    /// The production CLI does not call this. Chat stays fail-closed until a
    /// price table is configured; query and attenuate still use the journal.
    #[must_use]
    pub fn with_embedded_llm_gateway(mut self) -> Self {
        self.llm_gateway = LlmGatewayMode::Embedded;
        self
    }

    /// Sets the explicit wasm host. A manifest is also required.
    #[must_use]
    pub fn with_wasm_sandbox_host(mut self, path: impl Into<PathBuf>) -> Self {
        self.wasm_sandbox_host = Some(path.into());
        self
    }

    /// Sets the static tool registry manifest.
    #[must_use]
    pub fn with_tool_registry_manifest(mut self, path: impl Into<PathBuf>) -> Self {
        self.tool_registry_manifest = Some(path.into());
        self
    }

    /// Mounts `blob_reference` on one managed-local workspace.
    #[must_use]
    pub fn with_workspace(mut self, workspace: WorkspaceMount) -> Self {
        self.workspace = Some(workspace);
        self
    }

    /// Delegates ADR-0028 service capabilities from the operator root into
    /// the operator principal's session slots. Requires an operator key and
    /// a purpose-unbound root.
    #[must_use]
    pub const fn with_provision_service_capabilities(mut self) -> Self {
        self.provision_service_capabilities = true;
        self
    }

    /// Opens an LLM root account for each application of the operator
    /// principal on first authenticated gateway use.
    #[must_use]
    pub const fn with_provision_llm_root_account(mut self) -> Self {
        self.provision_llm_root_account = true;
        self
    }

    /// Adds one model to the gateway price table. Rates are the host's
    /// fixed demonstration schedule, not a client-supplied price.
    #[must_use]
    pub fn with_llm_priced_model(mut self, model: impl Into<String>) -> Self {
        self.llm_priced_models.push(model.into());
        self
    }

    /// Registers one managed child of the operator before the daemon accepts
    /// calls. Later wire selectors can name this child. They cannot create it.
    #[must_use]
    pub const fn with_llm_child_session(mut self, child: LlmChildSessionSpec) -> Self {
        self.llm_child_session = Some(child);
        self
    }

    fn auth_socket_path(&self) -> PathBuf {
        self.auth_socket
            .clone()
            .unwrap_or_else(|| auth_endpoint_default(&self.root))
    }

    fn plain_socket_path(&self) -> PathBuf {
        self.plain_socket
            .clone()
            .unwrap_or_else(|| plain_endpoint_default(&self.root))
    }
}

/// The worker handle shared between the handler (read-only health face) and
/// the shutdown path (idempotent stop/join).
pub struct SharedRecoveryWorker(Mutex<TaskAuthorityCommitRecoveryWorker>);

impl SharedRecoveryWorker {
    fn lock(&self) -> std::sync::MutexGuard<'_, TaskAuthorityCommitRecoveryWorker> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Current worker health (the [`RecoveryHealthSource`] face is the same
    /// read, typed for the handler).
    #[must_use]
    pub fn health(&self) -> RecoveryWorkerHealth {
        self.lock().health()
    }

    /// Requests shutdown and joins the dedicated thread. Repeated calls are
    /// harmless; `Drop` of the underlying worker runs the same stop.
    pub fn stop(&self) {
        self.lock().stop();
    }
}

impl RecoveryHealthSource for SharedRecoveryWorker {
    fn recovery_health(&self) -> RecoveryWorkerHealth {
        self.health()
    }
}

/// The materialization-driver handle shared between the handler
/// (read-only health face) and the shutdown path (idempotent stop/join),
/// mirroring [`SharedRecoveryWorker`].
pub struct SharedMaterializationDriver(Mutex<MaterializationDriver>);

impl SharedMaterializationDriver {
    fn lock(&self) -> std::sync::MutexGuard<'_, MaterializationDriver> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Current driver health (state, pass counters, window, seats,
    /// failure posture).
    #[must_use]
    pub fn health(&self) -> MaterializationDriverHealth {
        self.lock().health()
    }

    /// Requests shutdown and joins the dedicated thread. Repeated calls
    /// are harmless; `Drop` of the underlying driver runs the same stop.
    pub fn stop(&self) {
        self.lock().stop();
    }
}

/// Capability policy shared with the dev fixture and test harnesses: only
/// the control-plane prefix's fixed handle slot authorizes an exchange.
pub struct ControlCapabilityPolicy;

impl SystemControlAuthorizer for ControlCapabilityPolicy {
    fn authorize_get(
        &self,
        context: &SabiRequestContext,
        _: &GetSystemControlRequest,
    ) -> Result<(), &'static str> {
        authorize_capability(context)
    }

    fn authorize_submit(
        &self,
        context: &SabiRequestContext,
        _: &SabiWireCommand,
    ) -> Result<(), &'static str> {
        authorize_capability(context)
    }
}

impl ChannelControlAuthorizer for ControlCapabilityPolicy {
    fn authorize(&self, _method: &str, context: &SabiRequestContext) -> Result<(), &'static str> {
        authorize_capability(context)
    }
}

fn authorize_capability(context: &SabiRequestContext) -> Result<(), &'static str> {
    let expected = nlos_schema::sabi::v1::CapabilityHandle {
        slot: CONTROL_CAPABILITY_SLOT,
        generation: CONTROL_CAPABILITY_GENERATION,
    };
    if context.capability_handles.as_slice() == [expected] {
        Ok(())
    } else {
        Err("missing recovery operations capability")
    }
}

/// Peer gate for both endpoints: the authenticated endpoint has already
/// verified the connection through the ADR-0011 handshake, and the plain
/// endpoint stays inside the local trust domain (owner-only 0600 sockets on
/// Unix, the machine-local named-pipe namespace on Windows), so the
/// in-transport peer gate admits and the capability policy remains the
/// boundary.
struct AllowPeer;

impl PeerAuthorizer for AllowPeer {
    fn authorize(&self, _: &PeerIdentity) -> Result<(), String> {
        Ok(())
    }
}

/// The platform kill adapter the daemon injects: the real POSIX
/// `kill(SIGTERM)` adapter on Unix, the real `TerminateProcess`-backed
/// adapter on Windows (the daemon module itself is Unix/Windows-only —
/// it has no other `bind_socket` path).
#[cfg(unix)]
type DaemonPlatformKillAdapter = PosixPlatformKillAdapter;
#[cfg(windows)]
type DaemonPlatformKillAdapter = WindowsPlatformKillAdapter;

/// Builds one platform kill adapter over the supervisor registry's
/// **current** generation-keyed pid-map snapshot (W59-2 fenced shape: the
/// map keys carry `(ProcessId, Generation)` so a stale-generation kill can
/// never resolve to a live pid even if the OS recycled it). The daemon
/// builds it per handler round, so a registration made between two
/// exchanges is observed by the next round's kill arm.
fn platform_kill_adapter(registry: &SupervisorPidRegistry) -> DaemonPlatformKillAdapter {
    #[cfg(unix)]
    {
        PosixPlatformKillAdapter::with_generation_pid_map(registry.generation_pid_map())
    }
    #[cfg(windows)]
    {
        WindowsPlatformKillAdapter::with_generation_pid_map(registry.generation_pid_map())
    }
}

const TREE_KILL_GRACE_STEPS: u32 = 10;
const TREE_KILL_GRACE_STEP: Duration = Duration::from_millis(20);
const TREE_KILL_DRAIN_STEPS: u32 = 100;
const TREE_KILL_DRAIN_STEP: Duration = Duration::from_millis(10);

struct TreeAwareDaemonKillAdapter<'a> {
    inner: &'a DaemonPlatformKillAdapter,
    kill_scope: KillScope,
}

impl PlatformKillAdapter for TreeAwareDaemonKillAdapter<'_> {
    fn signal_platform_kill(
        &self,
        process_id: ProcessId,
        process_generation: Generation,
    ) -> Result<PlatformKillAdapterOutcome, PlatformKillAdapterError> {
        match self.kill_scope {
            KillScope::Process => self
                .inner
                .signal_platform_kill(process_id, process_generation),
            KillScope::ProcessGroup => {
                let first =
                    self.inner
                        .signal_platform_kill_group(process_id, process_generation, false)?;
                if first == PlatformKillAdapterOutcome::AlreadyTerminated {
                    // Drain check in case a grandchild outlived the leader briefly.
                    for _ in 0..TREE_KILL_DRAIN_STEPS {
                        if self.inner.signal_platform_kill_group(
                            process_id,
                            process_generation,
                            true,
                        )? == PlatformKillAdapterOutcome::AlreadyTerminated
                        {
                            break;
                        }
                        std::thread::sleep(TREE_KILL_DRAIN_STEP);
                    }
                    return Ok(PlatformKillAdapterOutcome::AlreadyTerminated);
                }

                let mut drained = false;
                for _ in 0..TREE_KILL_GRACE_STEPS {
                    std::thread::sleep(TREE_KILL_GRACE_STEP);
                    if self.inner.signal_platform_kill_group(
                        process_id,
                        process_generation,
                        false,
                    )? == PlatformKillAdapterOutcome::AlreadyTerminated
                    {
                        drained = true;
                        break;
                    }
                }
                if !drained {
                    for _ in 0..TREE_KILL_DRAIN_STEPS {
                        if self.inner.signal_platform_kill_group(
                            process_id,
                            process_generation,
                            true,
                        )? == PlatformKillAdapterOutcome::AlreadyTerminated
                        {
                            break;
                        }
                        std::thread::sleep(TREE_KILL_DRAIN_STEP);
                    }
                }
                Ok(PlatformKillAdapterOutcome::Signaled)
            }
        }
    }

    fn signal_platform_kill_group(
        &self,
        process_id: ProcessId,
        process_generation: Generation,
        force: bool,
    ) -> Result<PlatformKillAdapterOutcome, PlatformKillAdapterError> {
        self.inner
            .signal_platform_kill_group(process_id, process_generation, force)
    }
}

/// Binding request associating an issued capability handle with one
/// authority-assigned managed worker process incarnation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapabilityWorkerBindingRequest {
    pub capability: CapabilityHandle,
    pub process_id: ProcessId,
    pub process_generation: Generation,
}

impl CapabilityWorkerBindingRequest {
    /// Binds `capability_id` at `Generation::INITIAL` to `(process_id, process_generation)`.
    #[must_use]
    pub const fn new(
        capability_id: CapabilityId,
        process_id: ProcessId,
        process_generation: Generation,
    ) -> Self {
        Self {
            capability: CapabilityHandle {
                capability_id,
                generation: Generation::INITIAL,
            },
            process_id,
            process_generation,
        }
    }

    /// Overrides the capability generation fence for delegated/rotated handles.
    #[must_use]
    pub const fn with_capability_generation(mut self, generation: Generation) -> Self {
        self.capability.generation = generation;
        self
    }
}

/// One registered capability-to-worker binding tracked by [`SystemControlDaemon`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapabilityWorkerBindingEntry {
    pub capability: CapabilityHandle,
    pub process_id: ProcessId,
    pub process_generation: Generation,
    pub reclaimed: bool,
}

/// Outcome of registering a capability-to-worker binding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityWorkerBindingDecision {
    Registered(CapabilityWorkerBindingEntry),
    Replayed(CapabilityWorkerBindingEntry),
    Superseded {
        previous: CapabilityWorkerBindingEntry,
        current: CapabilityWorkerBindingEntry,
    },
}

/// Fail-closed rejections when registering a capability-to-worker binding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityWorkerBindingError {
    StaleCapabilityGeneration {
        capability_id: CapabilityId,
        process_id: ProcessId,
        current: Generation,
        presented: Generation,
    },
    StaleProcessGeneration {
        capability_id: CapabilityId,
        process_id: ProcessId,
        current: Generation,
        presented: Generation,
    },
    CapabilityGenerationMismatch {
        capability_id: CapabilityId,
        process_id: ProcessId,
        registered: Generation,
        presented: Generation,
    },
    LockPoisoned,
}

impl fmt::Display for CapabilityWorkerBindingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleCapabilityGeneration {
                capability_id,
                process_id,
                current,
                presented,
            } => write!(
                formatter,
                "stale capability generation {} for capability {capability_id:?} / process {process_id:?} (current {})",
                presented.get(),
                current.get()
            ),
            Self::StaleProcessGeneration {
                capability_id,
                process_id,
                current,
                presented,
            } => write!(
                formatter,
                "stale process generation {} for capability {capability_id:?} / process {process_id:?} (current {})",
                presented.get(),
                current.get()
            ),
            Self::CapabilityGenerationMismatch {
                capability_id,
                process_id,
                registered,
                presented,
            } => write!(
                formatter,
                "capability generation mismatch {} vs registered {} for capability {capability_id:?} / process {process_id:?}",
                presented.get(),
                registered.get()
            ),
            Self::LockPoisoned => {
                formatter.write_str("capability worker registry lock is poisoned")
            }
        }
    }
}

impl Error for CapabilityWorkerBindingError {}

/// Classification of why a bound capability failed active validation and
/// triggered worker process-tree reclamation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityInvalidationReason {
    Revoked,
    AncestorRevokedOrFenced,
    Expired,
    NotYetValid,
    NotFound,
    GenerationConflict,
    SignerKeyRevoked,
}

/// Durable + OS process-tree reclaim outcome for one invalidated capability binding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilityWorkerReclaimReceipt {
    pub capability: CapabilityHandle,
    pub reason: CapabilityInvalidationReason,
    pub process_id: ProcessId,
    pub process_generation: Generation,
    pub os_pid: u32,
    pub kill_scope: KillScope,
    pub kill_decision: PlatformKillDecision,
}

/// Structured per-binding failure during capability-revocation reclamation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilityWorkerReclaimError {
    pub capability: CapabilityHandle,
    pub process_id: ProcessId,
    pub process_generation: Generation,
    pub stage: &'static str,
    pub detail: String,
}

type CapabilityWorkerBindingKey = ([u8; 16], [u8; 16]);
type CapabilityWorkerBindingMap =
    BTreeMap<CapabilityWorkerBindingKey, CapabilityWorkerBindingEntry>;

/// Summary report returned by [`SystemControlDaemon::reclaim_revoked_capability_workers`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilityRevocationReclaimReport {
    pub authority_configured: bool,
    pub checked_bindings: usize,
    pub active_bindings: usize,
    pub revoked_detected: usize,
    pub reclaimed: Vec<CapabilityWorkerReclaimReceipt>,
    pub errors: Vec<CapabilityWorkerReclaimError>,
}

const CAPABILITY_RECLAIM_IDEMPOTENCY_DOMAIN: &[u8] =
    b"llmos/system-control-daemon/capability-worker-reclaim/v1";

fn classify_capability_invalidation(
    error: &CapabilityAuthorityError,
) -> Option<CapabilityInvalidationReason> {
    match error {
        CapabilityAuthorityError::CapabilityRevoked => Some(CapabilityInvalidationReason::Revoked),
        CapabilityAuthorityError::AncestorRevokedOrFenced => {
            Some(CapabilityInvalidationReason::AncestorRevokedOrFenced)
        }
        CapabilityAuthorityError::CapabilityExpired => Some(CapabilityInvalidationReason::Expired),
        CapabilityAuthorityError::CapabilityNotYetValid => {
            Some(CapabilityInvalidationReason::NotYetValid)
        }
        CapabilityAuthorityError::CapabilityNotFound(_) => {
            Some(CapabilityInvalidationReason::NotFound)
        }
        CapabilityAuthorityError::GenerationFenceConflict => {
            Some(CapabilityInvalidationReason::GenerationConflict)
        }
        CapabilityAuthorityError::KeyRevoked => {
            Some(CapabilityInvalidationReason::SignerKeyRevoked)
        }
        _ => None,
    }
}

fn derive_capability_reclaim_idempotency_key(
    binding: CapabilityWorkerBindingEntry,
) -> IdempotencyKey {
    let mut hasher = Sha256::new();
    hasher.update(CAPABILITY_RECLAIM_IDEMPOTENCY_DOMAIN);
    hasher.update(binding.capability.capability_id.as_bytes());
    hasher.update(binding.capability.generation.get().to_be_bytes());
    hasher.update(binding.process_id.as_bytes());
    hasher.update(binding.process_generation.get().to_be_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    IdempotencyKey::from_bytes(bytes)
}

fn push_reclaim_error(
    report: &mut CapabilityRevocationReclaimReport,
    entry: CapabilityWorkerBindingEntry,
    stage: &'static str,
    detail: String,
) {
    report.errors.push(CapabilityWorkerReclaimError {
        capability: entry.capability,
        process_id: entry.process_id,
        process_generation: entry.process_generation,
        stage,
        detail,
    });
}

/// Composite operation-level executor of the resident daemon (W59-1): one
/// [`OperationCommandExecutor`] seam entry delegating each powered arm to
/// the landed authority-backed executor that owns it — kill to
/// [`ProcessAuthorityKillExecutor`] over the daemon's process authority +
/// supervisor registry + platform adapter, throttle to
/// [`ResourceDemandThrottleExecutor`] over the daemon's resource authority,
/// reclaim to [`WorkingSetReclaimExecutor`] over the real task-authority
/// occupancy face. The arms no implementation exists for anywhere —
/// pause/resume/cancel — keep the [`crate::UnwiredOperationCommandExecutor`]
/// posture: a typed fail-closed `NOT_FOUND` naming the arm (registered gap;
/// the wire surface and handler semantics stay owned by the shared submit
/// path).
///
/// The struct owns the per-exchange platform kill adapter (a pid-map
/// snapshot of the registry, mirroring the slice-k teardown usage) and
/// borrows only daemon-lifetime authorities, so one value serves a whole
/// exchange; each arm method builds its concrete executor for the call
/// itself.
struct DaemonOperationExecutor<'a> {
    process: &'a ProcessAuthority,
    supervisor: &'a SupervisorPidRegistry,
    resource: &'a ResourceAuthority,
    tasks: &'a SqliteTaskAuthority,
    kill_adapter: DaemonPlatformKillAdapter,
}

impl<'a> DaemonOperationExecutor<'a> {
    /// Snapshots the registry's current pid map into the platform adapter
    /// at construction time, so every exchange observes the supervisor
    /// registrations made before it started.
    fn new(daemon: &'a SystemControlDaemon) -> Self {
        Self {
            process: daemon.process.as_ref(),
            supervisor: &daemon.supervisor_registry,
            resource: daemon.resource.as_ref(),
            tasks: daemon.tasks.as_ref(),
            kill_adapter: platform_kill_adapter(&daemon.supervisor_registry),
        }
    }
}

impl OperationCommandExecutor for DaemonOperationExecutor<'_> {
    fn kill_operation(
        &self,
        request: crate::OperationControlRequest,
    ) -> Result<nlos_types::ReceiptId, SabiFailure> {
        ProcessAuthorityKillExecutor::new(self.process, self.supervisor, &self.kill_adapter)
            .kill_operation(request)
    }

    fn throttle_operation(
        &self,
        request: crate::OperationControlRequest,
        throttle_percent: u64,
    ) -> Result<nlos_types::ReceiptId, SabiFailure> {
        ResourceDemandThrottleExecutor::new(self.resource)
            .throttle_operation(request, throttle_percent)
    }

    fn reclaim_operation(
        &self,
        request: crate::OperationControlRequest,
    ) -> Result<nlos_types::ReceiptId, SabiFailure> {
        WorkingSetReclaimExecutor::new(
            // The tier the daemon's task authority was opened with
            // (`SqliteTaskAuthority::open` defaults to `TASK_PROFILE_10K`);
            // the occupancy observation below is the same authority's own
            // issued-permit count, so the two cannot disagree.
            TASK_PROFILE_10K,
            TaskAuthorityWorkingSetOccupancy::new(self.tasks),
        )
        .reclaim_operation(request)
    }

    fn pause_operation(
        &self,
        _: crate::OperationControlRequest,
    ) -> Result<nlos_types::ReceiptId, SabiFailure> {
        Err(arm_unwired("pause"))
    }

    fn resume_operation(
        &self,
        _: crate::OperationControlRequest,
    ) -> Result<nlos_types::ReceiptId, SabiFailure> {
        Err(arm_unwired("resume"))
    }

    fn cancel_operation(
        &self,
        _: crate::OperationControlRequest,
    ) -> Result<nlos_types::ReceiptId, SabiFailure> {
        Err(arm_unwired("cancel"))
    }
}

/// Typed fail-closed refusal of one arm with no implementation anywhere;
/// same code/retry posture as [`crate::UnwiredOperationCommandExecutor`],
/// naming the arm for the operator.
fn arm_unwired(arm: &'static str) -> SabiFailure {
    SabiFailure {
        code: SabiErrorCode::NotFound.into(),
        retry: nlos_schema::sabi::v1::RetryDirective::DoNotRetry.into(),
        safe_message: format!("the {arm} arm is not wired in the system-control daemon"),
    }
}

/// One purpose-bound capability the daemon delegated from the operator root
/// and will copy into that principal's sessions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvisionedServiceCapability {
    /// Wire service name (`llm_gateway`, `tool_sandbox`, or `blob_reference`).
    pub service: &'static str,
    /// Session-local slot index. Never a capability id.
    pub slot: u64,
    /// Authority handle resolved from that slot.
    pub handle: CapabilityHandle,
}

/// Outcome of the ADR-0022 operator root-issuance step: the durable decision
/// the capability authority returned (`replayed` distinguishes a restart
/// replay from a first issuance; both carry the same authority-record and
/// receipt pair), kept queryable on the assembled daemon for hosts and
/// probes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperatorRootIssuance {
    /// True when the authority replayed the original receipt (same operator
    /// key, same issuance parameters) instead of issuing a new root.
    pub replayed: bool,
    /// The durable root capability record: operator principal as issuer and
    /// holder, root namespace target, conservative defaults.
    pub record: CapabilityRecord,
    /// The durable issuance receipt (the §25.3-style proof of the issuance).
    pub receipt: CapabilityIssueReceipt,
}

/// The assembled daemon: every authority handle plus the running worker.
/// All fields are read-only handles; nothing here is mutated after
/// [`assemble`].
pub struct SystemControlDaemon {
    /// State root the authorities were opened under.
    pub root: PathBuf,
    /// Bound authenticated endpoint path (already printed in the READY line).
    pub auth_socket_path: PathBuf,
    /// Bound plain endpoint path (already printed in the READY line).
    pub plain_socket_path: PathBuf,
    /// Principal id bootstrapped from `--identity-key-file`, if requested
    /// (32 hex).
    pub bootstrapped_principal_hex: Option<String>,
    /// Capability authority the ADR-0022 issuance step opened under the
    /// state root; `None` when no operator key file was configured (the
    /// authority is not even opened — the fail-closed default keeps the
    /// state root layout identical to a pre-ADR-0022 daemon).
    pub capabilities: Option<Arc<CapabilityAuthority>>,
    /// The ADR-0022 operator root issuance outcome, when the operator key
    /// file was configured.
    pub operator_root: Option<OperatorRootIssuance>,
    /// ADR-0011 verifier for the authenticated endpoint.
    pub identity: Arc<IdentityAuthority>,
    /// Durable wall/tick source for handshake and command time.
    pub clock: Arc<AuthorityClock>,
    /// Recovery ledger and command authority (the handler core).
    pub tasks: Arc<SqliteTaskAuthority>,
    /// Artifact store driven by the recovery worker.
    pub artifacts: Arc<ArtifactStore>,
    /// Semantic authority (worker semantic half; resident owner of the
    /// state root, mirroring the resource half).
    pub semantic: Arc<SemanticAuthority>,
    /// Process authority (resident owner; client-side inspector surface).
    pub process: Arc<ProcessAuthority>,
    /// Resource authority (worker resource half + client-side inspector).
    pub resource: Arc<ResourceAuthority>,
    /// Application authority (resident owner; client-side inspector surface).
    pub application: Arc<ApplicationAuthority>,
    /// Plan authority behind the `TaskNode` inspect seam and the
    /// materialization driver's scheduler passes.
    pub plans: Arc<SqlitePlanAuthority>,
    /// Channel authority the topic authority is bound to.
    pub channel: Arc<ChannelAuthority>,
    /// Topic authority behind the `Topic` inspect seam and notification face.
    pub topics: Arc<TopicAuthority>,
    /// Wait authority behind the notification delivery-wait registrations.
    pub waits: Arc<WaitAuthority>,
    /// Notification service face (`C-UNFREEZE-001`).
    pub notify: Arc<NotificationService>,
    /// Read-only non-authoritative search service face (`C-UNFREEZE-001`).
    pub search: Arc<SearchService>,
    /// Operation store behind the `Operation` inspect seam.
    pub operations: SqliteOperationStore,
    /// Live runtime adapter behind the `ExecutionFiber` inspect seam.
    pub runtime: TokioRuntimeAdapter,
    /// Stage D desktop enumeration, settings/chooser/content-type/keychain,
    /// blast-radius preview, and idempotent command-status ledger surface.
    pub desktop_surface: Arc<InMemoryDesktopControlSurface>,
    /// Stage D single-node cell topology and lease inspector seam (`IPC-D7`).
    pub cell_inspector: Arc<LocalSingleNodeCellInspector>,
    /// Immutable `ServiceDirectory` snapshot of the daemon's mounted
    /// services (W82-A plus any configured ADR-0028 v1.1 channel).
    pub directory: Arc<SnapshotDirectory>,
    /// ADR-0028 authorizer. Present when a v1.1 service or the operator root
    /// opened the capability authority.
    pub service_authorizer: Option<Arc<crate::service_auth::AuthorityServiceAuthorizer>>,
    /// Mounted `llm_gateway`. Absent requests fail closed.
    pub llm_gateway_plane: Option<Arc<crate::llm_gateway_control::LlmGatewayControlPlane>>,
    /// Host-registered managed child of the operator. Wire selectors only
    /// look this entry up.
    llm_child_session: Option<LlmChildSessionSpec>,
    /// Mounted `tool_sandbox`. Absent requests fail closed.
    pub tool_sandbox: Option<Arc<crate::tool_sandbox_control::ToolSandboxControl>>,
    /// Mounted `blob_reference`. Absent requests fail closed.
    pub blob_reference: Option<Arc<BlobReferenceService>>,
    /// Purpose-bound capabilities delegated for the operator principal.
    /// Empty unless [`DaemonOptions::provision_service_capabilities`] ran.
    pub provisioned_service_capabilities: Vec<ProvisionedServiceCapability>,
    provisioned_holder: Option<PrincipalId>,
    provisioned_slots: BTreeMap<u64, CapabilityHandle>,
    service_registrations: Mutex<BTreeMap<u64, CapabilityHandle>>,
    service_sessions: Mutex<BTreeMap<ServiceSessionKey, Arc<crate::service_auth::ServiceSession>>>,
    /// Connection idle budget handed to the persistent serving loops.
    pub connection_idle_timeout: Duration,
    /// In-process supervisor pid registry behind the kill arm's platform
    /// adapter (daemon-lifetime memory instance; see
    /// [`Self::register_supervisor_pid`] for the honest registration-surface
    /// gap).
    supervisor_registry: SupervisorPidRegistry,
    /// In-process `(CapabilityId, ProcessId)` worker bindings driven by
    /// [`Self::reclaim_revoked_capability_workers`] to reclaim managed worker
    /// process trees when their bound capability is revoked.
    capability_workers: Mutex<CapabilityWorkerBindingMap>,
    /// Handshake nonce registry bound to the authenticated endpoint.
    pub handshake: Arc<ServerHandshakeContext>,
    /// One-time handshake nonce source, seeded from the OS.
    random: RandomSource,
    /// Running recovery worker (health face + idempotent stop).
    worker: Arc<SharedRecoveryWorker>,
    /// Running materialization driver (health face + idempotent stop).
    materialization: Arc<SharedMaterializationDriver>,
}

impl SystemControlDaemon {
    /// Current recovery worker health.
    #[must_use]
    pub fn recovery_health(&self) -> RecoveryWorkerHealth {
        self.worker.health()
    }

    /// Stops the recovery worker (idempotent stop + join).
    pub fn stop_worker(&self) {
        self.worker.stop();
    }

    /// Current materialization driver health (state, pass counters,
    /// window, seats in use, failure posture).
    #[must_use]
    pub fn materialization_health(&self) -> MaterializationDriverHealth {
        self.materialization.health()
    }

    /// Stops the materialization driver (idempotent stop + join).
    pub fn stop_materialization(&self) {
        self.materialization.stop();
    }

    /// Durable [`WaitAuthority`] opened under `<root>/waits`.
    #[must_use]
    pub fn wait_authority(&self) -> &WaitAuthority {
        self.waits.as_ref()
    }

    /// Durable [`NotificationService`] face opened under `<root>/notify`.
    #[must_use]
    pub fn notification_service(&self) -> &NotificationService {
        self.notify.as_ref()
    }

    /// Read-only [`SearchService`] face opened over `<root>/semantic`.
    #[must_use]
    pub fn search_service(&self) -> &SearchService {
        self.search.as_ref()
    }

    /// Handles one `ChannelControl` SABI request in-process against the
    /// daemon's durable [`ChannelAuthority`] (`L-002`, `W73`).
    #[must_use]
    pub fn handle_channel_for_ipc(
        &self,
        request: &nlos_schema::sabi::v1::Envelope,
        now_monotonic_ns: u64,
        now_wall_ms: i64,
    ) -> nlos_schema::sabi::v1::Envelope {
        ChannelControlService::new(self.channel.as_ref(), AllowAllChannelControlAuthorizer)
            .handle_for_ipc(request, now_monotonic_ns, now_wall_ms)
    }

    /// READY-line summary of host-provisioned service capabilities.
    ///
    /// The form is `none` or `service:slot:capability_id:generation` entries
    /// separated by commas. The slot is an index. The capability id is the
    /// authority id a blob command proof must name.
    #[must_use]
    pub fn service_capability_summary(&self) -> String {
        if self.provisioned_service_capabilities.is_empty() {
            return "none".to_owned();
        }
        self.provisioned_service_capabilities
            .iter()
            .map(|capability| {
                format!(
                    "{}:{}:{}:{}",
                    capability.service,
                    capability.slot,
                    hex(capability.handle.capability_id.as_bytes()),
                    capability.handle.generation.get()
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    /// READY-line summary of the host-registered LLM child, or `none`.
    #[must_use]
    pub fn llm_child_summary(&self) -> String {
        let Some(child) = self.llm_child_session else {
            return "none".to_owned();
        };
        format!(
            "{}:{}:{}:{}",
            hex(child.application.as_bytes()),
            hex(child.process.as_bytes()),
            child.process_generation.get(),
            hex(child.session.as_bytes())
        )
    }

    /// Copies one host-managed capability into the session slot table.
    ///
    /// The slot is an index, never a capability id. Slot 0 is denied. The
    /// registration is applied to every live service session.
    ///
    /// # Errors
    ///
    /// Returns [`AuthorizationError::Denied`] for slot 0 or a poisoned lock.
    pub fn register_service_capability_slot(
        &self,
        slot: u64,
        handle: CapabilityHandle,
    ) -> Result<(), AuthorizationError> {
        if slot == 0 {
            return Err(AuthorizationError::Denied);
        }
        let mut registrations = self
            .service_registrations
            .lock()
            .map_err(|_| AuthorizationError::Denied)?;
        registrations.insert(slot, handle);
        let sessions = self
            .service_sessions
            .lock()
            .map_err(|_| AuthorizationError::Denied)?;
        for session in sessions.values() {
            session.register_slot(slot, handle)?;
        }
        Ok(())
    }

    /// Registers a host-provisioned llm root route.
    ///
    /// # Errors
    ///
    /// Returns a static reason when `llm_gateway` is not mounted.
    pub fn register_llm_root_account(
        &self,
        principal: PrincipalId,
        application: ApplicationId,
        namespace: NamespaceId,
        account: nlos_driver_llm_http::llm_gateway::GatewayAccountBinding,
    ) -> Result<(), &'static str> {
        let Some(plane) = self.llm_gateway_plane.as_ref() else {
            return Err("llm gateway is not configured");
        };
        plane.register_root_account(principal, application, namespace, account);
        Ok(())
    }

    /// Registers one managed child session. The daemon overwrites
    /// `stable_identity` and clears `delegated`.
    ///
    /// # Errors
    ///
    /// Returns a static reason when `llm_gateway` is not mounted.
    pub fn register_llm_child_session(
        &self,
        binding: nlos_driver_llm_http::llm_gateway::ChildSessionBinding,
    ) -> Result<(), &'static str> {
        let Some(plane) = self.llm_gateway_plane.as_ref() else {
            return Err("llm gateway is not configured");
        };
        plane.register_child_session(binding);
        Ok(())
    }

    /// Records an explicit parent-to-child delegation edge.
    ///
    /// # Errors
    ///
    /// Returns a static reason when `llm_gateway` is not mounted.
    pub fn register_llm_delegation(
        &self,
        parent: PrincipalId,
        parent_application: ApplicationId,
        child: RuntimeCaller,
    ) -> Result<(), &'static str> {
        let Some(plane) = self.llm_gateway_plane.as_ref() else {
            return Err("llm gateway is not configured");
        };
        plane.register_delegation(parent, parent_application, child);
        Ok(())
    }

    /// Registers one supervisor-observed OS pid mapping for an
    /// authority-assigned `ProcessId` in the daemon's in-process registry
    /// (the registry the kill arm's platform adapter snapshots per
    /// handler round).
    ///
    /// Honest registration-surface gap (W59-1): the daemon runs no
    /// supervisor loop today, so nothing inside this process registers
    /// mappings in production — a kill against a never-registered target
    /// refuses typed `NOT_FOUND` ("no supervisor os pid mapping is
    /// registered for the process") before the process authority is
    /// driven. This face exists for the host supervisor lane that will
    /// own registration, and for assemblies (tests, embeddings) that seed
    /// real child mappings.
    ///
    /// # Errors
    ///
    /// Returns [`SupervisorPidRegistryError`] on a stale generation, a
    /// same-generation OS pid rebind, or a poisoned lock; rejections have
    /// zero side effect.
    pub fn register_supervisor_pid(
        &self,
        request: RegisterSupervisorPidRequest,
    ) -> Result<SupervisorPidDecision, SupervisorPidRegistryError> {
        self.supervisor_registry.register(request)
    }

    /// Registers one supervisor-observed OS pid mapping with an explicit
    /// [`KillScope`] (`Process` or `ProcessGroup` for managed worker subtrees).
    ///
    /// # Errors
    ///
    /// Returns [`SupervisorPidRegistryError`] on a stale generation, a
    /// same-generation OS pid rebind, a kill-scope contradiction, or a
    /// poisoned lock; rejections have zero side effect.
    pub fn register_supervisor_pid_at_scope(
        &self,
        request: RegisterSupervisorPidRequest,
        kill_scope: KillScope,
    ) -> Result<SupervisorPidDecision, SupervisorPidRegistryError> {
        self.supervisor_registry
            .register_at_scope(request, kill_scope)
    }

    /// Binds one capability handle to a supervised managed worker process
    /// incarnation (`(CapabilityHandle -> (ProcessId, Generation))`) so
    /// revocation can trigger process-tree reclamation.
    ///
    /// # Errors
    ///
    /// Returns [`CapabilityWorkerBindingError`] on stale capability or process
    /// generations, same-process capability generation contradictions, or a
    /// poisoned registry lock.
    pub fn register_capability_worker_binding(
        &self,
        request: CapabilityWorkerBindingRequest,
    ) -> Result<CapabilityWorkerBindingDecision, CapabilityWorkerBindingError> {
        let key = (
            request.capability.capability_id.into_bytes(),
            request.process_id.into_bytes(),
        );
        let entry = CapabilityWorkerBindingEntry {
            capability: request.capability,
            process_id: request.process_id,
            process_generation: request.process_generation,
            reclaimed: false,
        };
        let mut guard = self
            .capability_workers
            .lock()
            .map_err(|_| CapabilityWorkerBindingError::LockPoisoned)?;
        let Some(&current) = guard.get(&key) else {
            guard.insert(key, entry);
            return Ok(CapabilityWorkerBindingDecision::Registered(entry));
        };
        if request.process_generation < current.process_generation {
            return Err(CapabilityWorkerBindingError::StaleProcessGeneration {
                capability_id: request.capability.capability_id,
                process_id: request.process_id,
                current: current.process_generation,
                presented: request.process_generation,
            });
        }
        if request.capability.generation < current.capability.generation {
            return Err(CapabilityWorkerBindingError::StaleCapabilityGeneration {
                capability_id: request.capability.capability_id,
                process_id: request.process_id,
                current: current.capability.generation,
                presented: request.capability.generation,
            });
        }
        if request.process_generation == current.process_generation {
            if request.capability.generation != current.capability.generation {
                return Err(CapabilityWorkerBindingError::CapabilityGenerationMismatch {
                    capability_id: request.capability.capability_id,
                    process_id: request.process_id,
                    registered: current.capability.generation,
                    presented: request.capability.generation,
                });
            }
            return Ok(CapabilityWorkerBindingDecision::Replayed(current));
        }
        guard.insert(key, entry);
        Ok(CapabilityWorkerBindingDecision::Superseded {
            previous: current,
            current: entry,
        })
    }

    /// Convenience binding helper for `(CapabilityId -> (ProcessId, Generation))`
    /// using [`Generation::INITIAL`] for the capability handle.
    ///
    /// # Errors
    ///
    /// Propagates [`CapabilityWorkerBindingError`] from
    /// [`Self::register_capability_worker_binding`].
    pub fn bind_capability_worker(
        &self,
        capability_id: CapabilityId,
        process_id: ProcessId,
        process_generation: Generation,
    ) -> Result<CapabilityWorkerBindingDecision, CapabilityWorkerBindingError> {
        self.register_capability_worker_binding(CapabilityWorkerBindingRequest::new(
            capability_id,
            process_id,
            process_generation,
        ))
    }

    /// Inspects active capability-worker bindings against `CapabilityAuthority::inspect_active`
    /// at `now_wall_ms` and reclaims any worker process trees bound to revoked or
    /// invalidated capabilities via `ProcessAuthority` + `PlatformKillAdapter`.
    ///
    /// Fail-closed / zero-side-effect guarantees:
    /// - If `self.capabilities` is `None`, returns `authority_configured: false` with zero kills.
    /// - Capabilities that remain active (including intact ancestor chains) leave their
    ///   workers and sibling processes untouched.
    #[must_use]
    pub fn reclaim_revoked_capability_workers(
        &self,
        now_wall_ms: u64,
    ) -> CapabilityRevocationReclaimReport {
        let bindings = match self.capability_workers.lock() {
            Ok(guard) => guard
                .values()
                .filter(|entry| !entry.reclaimed)
                .copied()
                .collect::<Vec<_>>(),
            Err(_) => {
                return CapabilityRevocationReclaimReport {
                    authority_configured: self.capabilities.is_some(),
                    checked_bindings: 0,
                    active_bindings: 0,
                    revoked_detected: 0,
                    reclaimed: Vec::new(),
                    errors: Vec::new(),
                };
            }
        };
        let Some(authority) = self.capabilities.as_ref() else {
            return CapabilityRevocationReclaimReport {
                authority_configured: false,
                checked_bindings: bindings.len(),
                active_bindings: 0,
                revoked_detected: 0,
                reclaimed: Vec::new(),
                errors: Vec::new(),
            };
        };

        let mut report = CapabilityRevocationReclaimReport {
            authority_configured: true,
            checked_bindings: bindings.len(),
            active_bindings: 0,
            revoked_detected: 0,
            reclaimed: Vec::new(),
            errors: Vec::new(),
        };

        for entry in bindings {
            match authority.inspect_active(entry.capability, now_wall_ms) {
                Ok(_) => {
                    report.active_bindings += 1;
                }
                Err(error) => {
                    let Some(reason) = classify_capability_invalidation(&error) else {
                        report.errors.push(CapabilityWorkerReclaimError {
                            capability: entry.capability,
                            process_id: entry.process_id,
                            process_generation: entry.process_generation,
                            stage: "capability_inspect",
                            detail: error.to_string(),
                        });
                        continue;
                    };
                    report.revoked_detected += 1;
                    self.reclaim_single_capability_worker(entry, reason, now_wall_ms, &mut report);
                }
            }
        }
        report
    }

    fn reclaim_single_capability_worker(
        &self,
        entry: CapabilityWorkerBindingEntry,
        reason: CapabilityInvalidationReason,
        now_wall_ms: u64,
        report: &mut CapabilityRevocationReclaimReport,
    ) {
        let Some((binding, supervisor)) = self.resolve_reclaim_target(entry, report) else {
            return;
        };
        let base_adapter = platform_kill_adapter(&self.supervisor_registry);
        let tree_adapter = TreeAwareDaemonKillAdapter {
            inner: &base_adapter,
            kill_scope: supervisor.kill_scope,
        };
        let kill_decision = match self.process.request_platform_kill_with_registry(
            RequestPlatformKillRequest {
                process_id: entry.process_id,
                expected_process_generation: binding.process_generation,
                expected_process_fencing_token: binding.process_fencing_token,
                idempotency_key: derive_capability_reclaim_idempotency_key(entry),
                killed_at_ms: now_wall_ms,
            },
            &tree_adapter,
            Some(&self.supervisor_registry),
        ) {
            Ok(decision) => decision,
            Err(error) => {
                push_reclaim_error(report, entry, "platform_kill", error.to_string());
                return;
            }
        };
        if let Ok(mut guard) = self.capability_workers.lock() {
            let key = (
                entry.capability.capability_id.into_bytes(),
                entry.process_id.into_bytes(),
            );
            if let Some(current) = guard.get_mut(&key)
                && current.capability.generation == entry.capability.generation
                && current.process_generation == entry.process_generation
            {
                current.reclaimed = true;
            }
        }
        report.reclaimed.push(CapabilityWorkerReclaimReceipt {
            capability: entry.capability,
            reason,
            process_id: entry.process_id,
            process_generation: entry.process_generation,
            os_pid: supervisor.os_pid,
            kill_scope: supervisor.kill_scope,
            kill_decision,
        });
    }

    fn resolve_reclaim_target(
        &self,
        entry: CapabilityWorkerBindingEntry,
        report: &mut CapabilityRevocationReclaimReport,
    ) -> Option<(ProcessBindingRecord, SupervisorPidEntry)> {
        let binding = match self
            .process
            .inspect_active_process_binding(entry.process_id)
        {
            Ok(binding) => binding,
            Err(error) => {
                push_reclaim_error(report, entry, "process_inspect", error.to_string());
                return None;
            }
        };
        if binding.process_generation != entry.process_generation {
            push_reclaim_error(
                report,
                entry,
                "process_generation_fence",
                format!(
                    "expected process generation {}, head is {}",
                    entry.process_generation.get(),
                    binding.process_generation.get()
                ),
            );
            return None;
        }
        let supervisor = match self.supervisor_registry.lookup(entry.process_id) {
            Ok(supervisor) => supervisor,
            Err(error) => {
                push_reclaim_error(report, entry, "supervisor_lookup", error.to_string());
                return None;
            }
        };
        if supervisor.process_generation != entry.process_generation {
            push_reclaim_error(
                report,
                entry,
                "supervisor_generation_fence",
                format!(
                    "expected process generation {}, supervisor mapped {}",
                    entry.process_generation.get(),
                    supervisor.process_generation.get()
                ),
            );
            return None;
        }
        Some((binding, supervisor))
    }

    /// Builds one exchange's executor stack (W59-1): the composite
    /// operation executor (kill/throttle/reclaim powered; the composite
    /// snapshots the registry pid map here, so registrations made before
    /// this exchange are observed) and the application lifecycle executor.
    /// The four layer inspect sources and the handler itself are built at
    /// the call site — their borrows must stay in the caller's frame.
    fn executor_stack(
        &self,
    ) -> (
        DaemonOperationExecutor<'_>,
        ApplicationAuthorityLifecycleExecutor<'_>,
    ) {
        (
            DaemonOperationExecutor::new(self),
            ApplicationAuthorityLifecycleExecutor::new(
                self.application.as_ref(),
                self.tasks.as_ref(),
            ),
        )
    }

    /// Dispatches one [`ControlCommand`] in-process through the daemon's own
    /// handler (service parity face for tests and health probes) with the
    /// executor arms powered. The three client-composed inspector slots
    /// (`Process`/`Resource`/`Application`) are composed daemon-side over
    /// the very authorities this daemon owns — the same
    /// `ControlReceipt::compose` contract the CLI `--root` client applies
    /// client-side, here isomorphic because dispatcher and service share
    /// one process.
    ///
    /// # Errors
    ///
    /// Returns [`ControlError`] when envelope compilation or receipt
    /// projection fails; handler rejections surface as typed receipt
    /// failures instead.
    pub fn dispatch_command(
        &self,
        command: &ControlCommand,
        now_monotonic_ns: u64,
        now_wall_ms: i64,
    ) -> Result<ControlReceipt, ControlError> {
        let plans = PlanAuthorityTaskNodeSource::new(&self.plans);
        let fibers = TokioExecutionFiberSource::new(&self.runtime);
        let topics = TopicAuthoritySource::new(&self.topics);
        let operations = OperationStoreSource::new(&self.operations);
        let (operation_arms, applications) = self.executor_stack();
        let control = RecoverySystemControl::new(
            self.tasks.as_ref(),
            self.worker.as_ref(),
            &ControlCapabilityPolicy,
        )
        .with_task_node_source(&plans)
        .with_execution_fiber_source(&fibers)
        .with_topic_source(&topics)
        .with_operation_source(&operations)
        .with_operation_executor(&operation_arms)
        .with_application_executor(&applications)
        .with_desktop_enumeration_source(self.desktop_surface.as_ref())
        .with_desktop_mutation_executor(self.desktop_surface.as_ref())
        .with_reconciliation_source(self.desktop_surface.as_ref())
        .with_command_status_ledger(self.desktop_surface.command_ledger())
        .with_cell_topology_inspector(self.cell_inspector.as_ref())
        .with_cell_lease_inspector(self.cell_inspector.as_ref());
        let process = ProcessAuthorityInspector::new(self.process.as_ref());
        let resource = ResourceAuthorityInspector::new(self.resource.as_ref());
        let application = ApplicationAuthorityInspector::new(self.application.as_ref());
        let search = SearchServiceInspector::new(self.search.as_ref(), self.semantic.as_ref());
        let notify = NotificationServiceInspector::new(self.notify.as_ref(), self.topics.as_ref());
        crate::control::dispatch_in_process_with_services(
            &control,
            command,
            now_monotonic_ns,
            now_wall_ms,
            Some(&process),
            Some(&resource),
            Some(&application),
            Some(&search),
            Some(&notify),
        )
    }
}

/// Bound listeners for the two endpoints, handed to the service loops. The
/// listener type is the platform [`EndpointListener`] (Unix-domain socket
/// on Unix, named pipe on Windows), so the loops stay platform-neutral.
pub struct DaemonEndpoints {
    pub listener_authenticated: EndpointListener,
    pub listener_plain: EndpointListener,
}

/// Assembles the daemon: opens every authority under `options.root`, starts
/// the recovery worker with all three recovery domains live (the artifact,
/// semantic, and resource halves each scan and converge their due plans),
/// optionally bootstraps the `--identity-key-file` principal, runs the
/// ADR-0022 operator root-issuance step when `--operator-key-file` is
/// configured, and binds both endpoints.
///
/// # Errors
///
/// Fails closed with [`DaemonError`] on the first authority, worker, or
/// bind failure; nothing is served.
#[allow(clippy::too_many_lines)] // Opens every daemon-owned authority/service under one root in deterministic dependency order.
pub fn assemble(
    options: DaemonOptions,
    runtime_handle: tokio::runtime::Handle,
) -> Result<(Arc<SystemControlDaemon>, DaemonEndpoints), DaemonError> {
    let random = RandomSource::from_os()?;
    if options.connection_idle_timeout.is_zero() {
        return Err(DaemonError::Ipc(nlos_ipc::IpcError::InvalidConfig(
            "connection idle timeout must be non-zero",
        )));
    }
    fs::create_dir_all(&options.root).map_err(DaemonError::Io)?;
    let auth_socket_path = options.auth_socket_path();
    let plain_socket_path = options.plain_socket_path();

    validate_service_mounts(&options)?;
    let identity = Arc::new(
        IdentityAuthority::open(options.root.join("identity")).map_err(DaemonError::Identity)?,
    );
    let bootstrapped_principal_hex = assemble_identity_bootstrap(identity.as_ref(), &options)?;
    let (mut capabilities, operator_root) = assemble_operator_root(identity.as_ref(), &options)?;
    if capabilities.is_none() && service_mount_requested(&options) {
        capabilities = Some(Arc::new(
            CapabilityAuthority::open(options.root.join("capability"))
                .map_err(DaemonError::Capability)?,
        ));
    }
    let authorizer = capabilities.as_ref().map(|authority| {
        Arc::new(crate::service_auth::AuthorityServiceAuthorizer::new(
            Arc::clone(authority),
        ))
    });
    let llm_root_holder = llm_root_holder(&options, operator_root.as_ref())?;
    let mounted = mount_v11_services(
        &options,
        &identity,
        authorizer,
        capabilities.as_ref(),
        llm_root_holder,
    )?;
    let provisioned_service_capabilities = if options.provision_service_capabilities {
        provision_operator_service_capabilities(
            identity.as_ref(),
            capabilities.as_ref(),
            operator_root.as_ref(),
            &options,
        )?
    } else {
        Vec::new()
    };
    let (provisioned_holder, provisioned_slots) =
        provisioned_slot_table(&provisioned_service_capabilities, operator_root.as_ref());
    let clock = AuthorityClock::open(options.root.join("clock")).map_err(DaemonError::Clock)?;
    let clock = Arc::new(clock);
    let tasks = Arc::new(
        SqliteTaskAuthority::open(options.root.join("tasks.sqlite3")).map_err(DaemonError::Task)?,
    );
    let artifacts = Arc::new(
        ArtifactStore::open(options.root.join("artifacts")).map_err(DaemonError::Artifact)?,
    );
    let semantic = Arc::new(
        SemanticAuthority::open(options.root.join("semantic")).map_err(DaemonError::Semantic)?,
    );
    let process = Arc::new(
        ProcessAuthority::open(options.root.join("process")).map_err(DaemonError::Process)?,
    );
    let resource = Arc::new(
        ResourceAuthority::open(options.root.join("resource")).map_err(DaemonError::Resource)?,
    );
    let application = Arc::new(
        ApplicationAuthority::open(options.root.join("application"))
            .map_err(DaemonError::Application)?,
    );
    let plans = Arc::new(
        SqlitePlanAuthority::open(options.root.join("plans.sqlite3")).map_err(DaemonError::Plan)?,
    );
    let channel = Arc::new(
        ChannelAuthority::open(options.root.join("channel")).map_err(DaemonError::Channel)?,
    );
    let topics = Arc::new(
        TopicAuthority::open(options.root.join("topics"), Arc::clone(&channel))
            .map_err(DaemonError::Topic)?,
    );
    let waits = Arc::new(
        WaitAuthority::open(options.root.join("waits"), Arc::clone(&channel))
            .map_err(DaemonError::Wait)?,
    );
    let notify = Arc::new(
        NotificationService::open(
            options.root.join("notify"),
            Arc::clone(&topics),
            Arc::clone(&waits),
        )
        .map_err(DaemonError::Notify)?,
    );
    let search = Arc::new(
        SearchService::open(options.root.join("semantic"), Arc::clone(&semantic))
            .map_err(DaemonError::Search)?,
    );
    let operations = SqliteOperationStore::open(options.root.join("operations.sqlite3"))
        .map_err(DaemonError::Store)?;
    let runtime = TokioRuntimeAdapter::new(runtime_handle, TokioRuntimeConfig::default())
        .map_err(DaemonError::Runtime)?;
    // The worker drives all three recovery domains: the artifact half
    // through `artifacts`, the semantic half through `semantic`, and the
    // resource half through `resource`, so due plans in every domain are
    // scanned and converged.
    let worker = TaskAuthorityCommitRecoveryWorker::start_with_semantic_and_resource_authorities(
        Arc::clone(&tasks),
        Arc::clone(&artifacts),
        Some(Arc::clone(&semantic)),
        Some(Arc::clone(&resource)),
        options.worker_config,
    )
    .map_err(DaemonError::Worker)?;
    // The materialization driver powers the W31-F scheduler over the
    // same plan authority the inspect seam reads and the same task
    // authority the worker recovers through: periodic passes drive the
    // plan→materialization→task-admission chain (select → gate drive per
    // plan), with the Task consult wired in (see the module docs for the
    // deliberately-unwired ecosystem selector). The driver shares this
    // daemon's clock so its durable gate-round markers are stamped by the
    // AuthorityClock wall domain (F10), not the bare system clock.
    let materialization_driver = MaterializationDriver::start(
        Arc::clone(&plans),
        Arc::clone(&tasks),
        Arc::clone(&clock),
        options.driver_config,
    )
    .map_err(DaemonError::MaterializationDriver)?;
    let handshake = Arc::new(
        ServerHandshakeContext::new(&auth_socket_path, HANDSHAKE_NONCE_CAPACITY)
            .map_err(DaemonError::Handshake)?,
    );
    // W82-A directory snapshot: the five frozen services on both endpoints,
    // validated once at assembly so every later `negotiate` round serves an
    // immutable, consistent offering.
    let directory = Arc::new(
        SnapshotDirectory::new(
            crate::auth::directory_control::daemon_registrations_with_mounts(
                &auth_socket_path,
                &plain_socket_path,
                crate::auth::directory_control::V11DirectoryMounts {
                    llm_gateway: mounted.llm.is_some(),
                    tool_sandbox: mounted.tools.is_some(),
                    blob_reference: mounted.blobs.is_some(),
                },
            )
            .map_err(DaemonError::Directory)?,
        )
        .map_err(DaemonError::Directory)?,
    );
    let listener_authenticated = bind_socket(&auth_socket_path)?;
    let listener_plain = bind_socket(&plain_socket_path)?;

    let daemon = Arc::new(SystemControlDaemon {
        root: options.root,
        auth_socket_path,
        plain_socket_path,
        bootstrapped_principal_hex,
        capabilities,
        operator_root,
        identity,
        clock,
        tasks,
        artifacts,
        semantic,
        process,
        resource,
        application,
        plans,
        channel,
        topics,
        waits,
        notify,
        search,
        operations,
        runtime,
        desktop_surface: Arc::new(InMemoryDesktopControlSurface::default()),
        cell_inspector: Arc::new(LocalSingleNodeCellInspector::default()),
        directory,
        service_authorizer: mounted.authorizer,
        llm_gateway_plane: mounted.llm,
        llm_child_session: options.llm_child_session,
        tool_sandbox: mounted.tools,
        blob_reference: mounted.blobs,
        provisioned_service_capabilities,
        provisioned_holder,
        provisioned_slots,
        service_registrations: Mutex::new(BTreeMap::new()),
        service_sessions: Mutex::new(BTreeMap::new()),
        connection_idle_timeout: options.connection_idle_timeout,
        supervisor_registry: SupervisorPidRegistry::new(),
        capability_workers: Mutex::new(BTreeMap::new()),
        handshake,
        random,
        worker: Arc::new(SharedRecoveryWorker(Mutex::new(worker))),
        materialization: Arc::new(SharedMaterializationDriver(Mutex::new(
            materialization_driver,
        ))),
    });
    Ok((
        daemon,
        DaemonEndpoints {
            listener_authenticated,
            listener_plain,
        },
    ))
}

/// Serves the authenticated endpoint until `stop` is observed (W82-A
/// persistent-session posture): every accept round admits ONE connection,
/// runs the ADR-0011 handshake on it once, and then serves BOUNDED
/// multi-round exchanges on that connection — each round rebuilt through
/// [`round_response`] with the connection's verified principal threaded into
/// the wait face — until the client closes or the connection idle timeout
/// expires fail-closed. Connections serve on their own tasks, so one
/// resident session never blocks the next accept. Idle accept windows are
/// normal rounds; transport errors back off briefly instead of retiring the
/// endpoint.
///
/// # Panics
///
/// Never panics by construction; every failure path is a logged round.
pub async fn serve_authenticated_endpoint(
    daemon: Arc<SystemControlDaemon>,
    mut listener: EndpointListener,
    stop: Arc<AtomicBool>,
) {
    let mut sessions = tokio::task::JoinSet::new();
    let session_budget = Arc::new(tokio::sync::Semaphore::new(DAEMON_MAX_SESSIONS));
    while !stop.load(Ordering::Relaxed) {
        while sessions.try_join_next().is_some() {}
        let (stream, peer) = match accept_endpoint(&mut listener).await {
            Ok(connection) => connection,
            Err(nlos_ipc::IpcError::Timeout(nlos_ipc::IoOperation::Accept)) => continue,
            Err(error) => {
                eprintln!("system-control-daemon: authenticated accept: {error}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let Ok(permit) = session_budget.clone().try_acquire_owned() else {
            // Fail-closed above the session budget, before any handshake
            // side effect (no nonce burned, no clock write). The rejection
            // may surface client-side at connect() or at the first
            // exchange, depending on the accept/close race.
            eprintln!(
                "system-control-daemon: authenticated session budget exhausted ({DAEMON_MAX_SESSIONS}), closing newcomer"
            );
            continue;
        };
        let daemon_round = Arc::clone(&daemon);
        sessions.spawn(async move {
            let _permit = permit;
            // One nonce, one durable verified-at reading per connection —
            // the same derivation the single-shot wrappers used, extracted
            // so the multi-round loop derives it identically.
            let nonce = daemon_round.random.bytes32();
            let verified_at_ms =
                match connection_verified_at_ms(daemon_round.clock.as_ref(), &nonce) {
                    Ok(reading) => reading,
                    Err(error) => {
                        eprintln!("system-control-daemon: verified-at clock: {error}");
                        return;
                    }
                };
            let identity = Arc::clone(&daemon_round.identity);
            let handshake = Arc::clone(&daemon_round.handshake);
            let idle_timeout = daemon_round.connection_idle_timeout;
            let outcome = authenticated_serve_connection(
                stream,
                peer,
                TransportConfig::default(),
                identity.as_ref(),
                handshake.nonces(),
                handshake.binding(),
                &AllowPeer,
                idle_timeout,
                |verified| {
                    // The verified principal threads into EVERY round's
                    // handler (the wait face binds mutation idempotency keys
                    // to it); the per-round closure owns its own daemon Arc.
                    let daemon = Arc::clone(&daemon_round);
                    move |validated| {
                        let daemon = Arc::clone(&daemon);
                        async move {
                        Ok(OutboundResponse::Typed(ExchangeResponse {
                            envelope: Some(
                                round_response(
                                    daemon.as_ref(),
                                    Some(verified),
                                    validated.envelope(),
                                )
                                .await,
                            ),
                        }))
                        }
                    }
                },
                move || nonce,
                verified_at_ms,
            )
            .await;
            match outcome {
                Err(error) => {
                    // Handshake refusals (including the peer pre-gate) are
                    // normal rounds on a resident endpoint; the burned nonce
                    // is by design.
                    eprintln!("system-control-daemon: authenticated handshake: {error}");
                }
                Ok(outcome) => {
                    match outcome.served() {
                        Err(error) => {
                            eprintln!("system-control-daemon: authenticated session: {error}");
                        }
                        Ok(summary) if summary.rejected_frames > 0 => {
                            // W82-B D3 telemetry surface.
                            eprintln!(
                                "system-control-daemon: authenticated session ended: rounds={} rejected_frames={} termination={:?}",
                                summary.rounds, summary.rejected_frames, summary.termination
                            );
                        }
                        Ok(_) => {}
                    }
                }
            }
        });
    }
    // Stop observed: retire the accept loop, then fail-close every live
    // session (each dropped client reconnects with one fresh handshake —
    // the same fail-closed posture as the idle timeout).
    sessions.abort_all();
    while sessions.join_next().await.is_some() {}
}

/// Serves the plain endpoint until `stop` is observed (W82-A
/// persistent-session posture): every accept round admits ONE connection and
/// serves BOUNDED multi-round exchanges on it — each round rebuilt through
/// [`round_response`] with the plain (principal-less) wait face — until the
/// client closes or the connection idle timeout expires fail-closed.
/// Connections serve on their own tasks; one bad exchange never takes the
/// endpoint down and one resident session never blocks the next accept.
///
/// Command time semantics match the authenticated entry (F10/W61-A): every
/// exchange's wall time is the daemon `AuthorityClock`'s durable wall reading
/// issued (or durably replayed) for the request's §25.3 correlation id
/// through [`crate::auth::command_wall_key`] — the shared
/// [`crate::auth::serve_validated`] projection — so durable mutation records
/// are never stamped from the bare system clock and a retried command
/// re-reads its original reading on either endpoint.
///
/// # Panics
///
/// Never panics by construction; every failure path is a logged round.
pub async fn serve_plain_endpoint(
    daemon: Arc<SystemControlDaemon>,
    mut listener: EndpointListener,
    stop: Arc<AtomicBool>,
) {
    let mut sessions = tokio::task::JoinSet::new();
    let session_budget = Arc::new(tokio::sync::Semaphore::new(DAEMON_MAX_SESSIONS));
    while !stop.load(Ordering::Relaxed) {
        while sessions.try_join_next().is_some() {}
        let (stream, peer) = match accept_endpoint(&mut listener).await {
            Ok(connection) => connection,
            Err(nlos_ipc::IpcError::Timeout(nlos_ipc::IoOperation::Accept)) => continue,
            Err(error) => {
                eprintln!("system-control-daemon: plain accept: {error}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let Ok(permit) = session_budget.clone().try_acquire_owned() else {
            // Fail-closed above the session budget: resident sessions are
            // unaffected; the newcomer reconnects when a slot frees.
            eprintln!(
                "system-control-daemon: plain session budget exhausted ({DAEMON_MAX_SESSIONS}), closing newcomer"
            );
            continue;
        };
        let daemon_round = Arc::clone(&daemon);
        sessions.spawn(async move {
            let _permit = permit;
            let idle_timeout = daemon_round.connection_idle_timeout;
            let served = serve_connection(
                stream,
                TransportConfig::default(),
                peer,
                &AllowPeer,
                idle_timeout,
                move |validated| {
                    let daemon = Arc::clone(&daemon_round);
                    async move {
                        Ok(OutboundResponse::Typed(ExchangeResponse {
                            envelope: Some(
                                round_response(daemon.as_ref(), None, validated.envelope()).await,
                            ),
                        }))
                    }
                },
            )
            .await;
            if let Err(error) = served {
                eprintln!("system-control-daemon: plain session: {error}");
            } else if let Ok(summary) = &served {
                // W82-B D3 telemetry surface: per-call frame rejections the
                // session answered before it ended.
                if summary.rejected_frames > 0 {
                    eprintln!(
                        "system-control-daemon: plain session ended: rounds={} rejected_frames={} termination={:?}",
                        summary.rounds, summary.rejected_frames, summary.termination
                    );
                }
            }
        });
    }
    // Stop observed: retire the accept loop, then fail-close every live
    // session (the pre-W82-A loop awaited its single in-flight exchange;
    // the session set restores that drained shutdown posture).
    sessions.abort_all();
    while sessions.join_next().await.is_some() {}
}

/// Builds one round's full handler stack and dispatches one request.
///
/// The three ADR-0028 service names are claimed before the frozen five-way
/// projection. An unconfigured name is `NOT_SUPPORTED` even without a
/// handshake. A configured name on the plain endpoint is `RIGHTS`. Called
/// ONCE PER EXCHANGE on purpose: the composite executor snapshots the
/// supervisor pid map at construction, `monotonic_now_ns()` is re-read for
/// the deadline freshness gate, and no per-connection state can go stale.
/// `authenticated` carries the connection's verified principal for the wait
/// face's mutation idempotency binding (`None` on the plain endpoint).
async fn round_response(
    daemon: &SystemControlDaemon,
    authenticated: Option<VerifiedPrincipalHandshake>,
    request: &Envelope,
) -> Envelope {
    let principal = authenticated.map(VerifiedPrincipalHandshake::principal_id);
    dispatch_round(daemon, principal, authenticated, request).await
}

/// In-process dispatch. `principal` is the host-authenticated identity.
///
/// The socket path derives that identity from [`VerifiedPrincipalHandshake`].
/// This entry does not invent a handshake, so the wait face stays on the
/// plain binding; v1.1 services still require the supplied principal.
pub async fn dispatch_exchange(
    daemon: &SystemControlDaemon,
    principal: Option<PrincipalId>,
    request: &Envelope,
) -> Envelope {
    dispatch_round(daemon, principal, None, request).await
}

async fn dispatch_round(
    daemon: &SystemControlDaemon,
    principal: Option<PrincipalId>,
    authenticated: Option<VerifiedPrincipalHandshake>,
    request: &Envelope,
) -> Envelope {
    if let Some(response) = v11_response(daemon, principal, request).await {
        return response;
    }
    let tool_session =
        if request.service == crate::auth::operation_control::OPERATION_CONTROL_SERVICE {
            principal.and_then(|principal| open_service_session(daemon, principal, request).ok())
        } else {
            None
        };
    let tool_bridge = match (daemon.tool_sandbox.as_ref(), tool_session.as_ref()) {
        (Some(tools), Some(session)) => Some(crate::tool_sandbox_control::MountedToolBridge::new(
            tools, session,
        )),
        _ => None,
    };
    let bridge = tool_bridge
        .as_ref()
        .map(|bridge| bridge as &dyn crate::auth::operation_control::ToolOperationBridge);
    five_way_response(daemon, authenticated, request, bridge)
}

fn five_way_response(
    daemon: &SystemControlDaemon,
    authenticated: Option<VerifiedPrincipalHandshake>,
    request: &Envelope,
    tool_bridge: Option<&dyn crate::auth::operation_control::ToolOperationBridge>,
) -> Envelope {
    let plans = PlanAuthorityTaskNodeSource::new(&daemon.plans);
    let fibers = TokioExecutionFiberSource::new(&daemon.runtime);
    let topics = TopicAuthoritySource::new(&daemon.topics);
    let operations = OperationStoreSource::new(&daemon.operations);
    let (operation_arms, applications) = daemon.executor_stack();
    let control = RecoverySystemControl::new(
        daemon.tasks.as_ref(),
        daemon.worker.as_ref(),
        &ControlCapabilityPolicy,
    )
    .with_task_node_source(&plans)
    .with_execution_fiber_source(&fibers)
    .with_topic_source(&topics)
    .with_operation_source(&operations)
    .with_operation_executor(&operation_arms)
    .with_application_executor(&applications)
    .with_desktop_enumeration_source(daemon.desktop_surface.as_ref())
    .with_desktop_mutation_executor(daemon.desktop_surface.as_ref())
    .with_reconciliation_source(daemon.desktop_surface.as_ref())
    .with_command_status_ledger(daemon.desktop_surface.command_ledger())
    .with_cell_topology_inspector(daemon.cell_inspector.as_ref())
    .with_cell_lease_inspector(daemon.cell_inspector.as_ref());
    let channel =
        ChannelControlService::new(daemon.channel.as_ref(), AllowAllChannelControlAuthorizer);
    let wait = match authenticated {
        Some(verified) => DaemonWaitControl::authenticated(&daemon.waits, verified),
        None => DaemonWaitControl::plain(&daemon.waits),
    };
    let operation = match tool_bridge {
        Some(bridge) => OperationControlService::new(&daemon.operations).with_tool_bridge(bridge),
        None => OperationControlService::new(&daemon.operations),
    };
    let directory = ServiceDirectorySurface::from_snapshot((*daemon.directory).clone());
    serve_validated_with_control_services(
        &control,
        &channel,
        &wait,
        &operation,
        &directory,
        daemon.clock.as_ref(),
        monotonic_now_ns(),
        request,
    )
}

/// Platform dispatch for one endpoint accept, mirroring the dual-path
/// [`nlos_ipc::handshake::transport`] accept halves: the Unix-domain socket
/// accept on Unix, the named-pipe accept on Windows (exclusive borrow — the
/// listener swaps in its next listening instance). Both wrappers hand the
/// platform stream to the same platform-neutral serve cores, so the exchange
/// bytes and failure order are identical on every platform.
#[cfg(unix)]
async fn accept_endpoint(
    listener: &mut EndpointListener,
) -> Result<(tokio::net::UnixStream, PeerIdentity), nlos_ipc::IpcError> {
    listener.accept(TransportConfig::default()).await
}

/// Platform dispatch for one endpoint accept, mirroring the dual-path
/// [`nlos_ipc::handshake::transport`] accept halves: the Unix-domain socket
/// accept on Unix, the named-pipe accept on Windows (exclusive borrow — the
/// listener swaps in its next listening instance). Both wrappers hand the
/// platform stream to the same platform-neutral serve cores, so the exchange
/// bytes and failure order are identical on every platform.
#[cfg(windows)]
async fn accept_endpoint(
    listener: &mut EndpointListener,
) -> Result<
    (
        tokio::net::windows::named_pipe::NamedPipeServer,
        PeerIdentity,
    ),
    nlos_ipc::IpcError,
> {
    listener.accept(TransportConfig::default()).await
}

/// Removes a stale socket path (best effort — a live daemon keeps serving
/// its already-bound inode) and binds a fresh owner-only endpoint.
///
/// # Errors
///
/// Returns [`DaemonError::Ipc`] when the bind or permission hardening
/// fails.
#[cfg(unix)]
fn bind_socket(path: &Path) -> Result<EndpointListener, DaemonError> {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(DaemonError::Io(error)),
    }
    UnixListenerAdapter::bind(path).map_err(DaemonError::Ipc)
}

/// Binds the named-pipe endpoint on Windows. There is no stale-path unlink:
/// the pipe namespace is kernel-managed, and the first-instance flag makes
/// a second daemon on the same pipe name fail closed at bind instead of
/// silently attaching to the live one.
///
/// # Errors
///
/// Returns [`DaemonError::Ipc`] when the pipe instance cannot be created.
#[cfg(windows)]
fn bind_socket(path: &Path) -> Result<EndpointListener, DaemonError> {
    NamedPipeListenerAdapter::bind(path, DAEMON_PIPE_INSTANCES, TransportConfig::default())
        .map_err(DaemonError::Ipc)
}

/// Bootstraps (or idempotently replays) the principal for one Ed25519 seed
/// file. Every request field is derived from the public key, so restarting
/// with the same key replays the same principal instead of minting a new
/// one; a different key under this daemon's derivation simply bootstraps
/// its own principal.
///
/// # Errors
///
/// Returns [`DaemonError::KeyFile`] for a malformed seed file and
/// [`DaemonError::Identity`] when the authority rejects the bootstrap.
fn bootstrap_principal(
    identity: &IdentityAuthority,
    key_file: &Path,
) -> Result<nlos_types::PrincipalId, DaemonError> {
    let seed = read_key_seed(key_file)?;
    let public_key = public_key_from_seed(&seed);
    Ok(bootstrap_principal_for_public_key(identity, public_key)?.principal_id)
}

/// Shared bootstrap core over an already-parsed public key: both the
/// `--identity-key-file` path and the ADR-0022 operator issuance step derive
/// the principal identically, so one seed file names one principal however
/// it is used.
fn bootstrap_principal_for_public_key(
    identity: &IdentityAuthority,
    public_key: [u8; 32],
) -> Result<IdentityBinding, DaemonError> {
    let decision = identity
        .bootstrap_principal(BootstrapPrincipalRequest {
            principal_profile_digest: digest32(
                b"llmos/system-control-daemon/principal-profile/v1",
                public_key,
            ),
            control_domain_policy_digest: digest32(
                b"llmos/system-control-daemon/control-domain-policy/v1",
                public_key,
            ),
            public_key,
            key_purpose: KeyPurpose::SemanticSigning,
            key_valid_from_ms: 0,
            key_valid_until_ms: BOOTSTRAP_KEY_VALID_UNTIL_MS,
            idempotency_key: IdempotencyKey::from_bytes(digest16(
                b"llmos/system-control-daemon/bootstrap-idempotency/v1",
                public_key,
            )),
            created_at_ms: 0,
        })
        .map_err(DaemonError::Identity)?;
    match decision {
        BootstrapDecision::Created(binding) | BootstrapDecision::Replayed(binding) => Ok(binding),
    }
}

/// Identity-key bootstrap step: when `DaemonOptions::identity_key_file` is
/// configured, bootstrap (or idempotently replay) the matching principal and
/// return its 32-hex id; unconfigured, `None`.
///
/// # Errors
///
/// Returns the typed key-file and identity rejections of
/// [`bootstrap_principal`].
fn assemble_identity_bootstrap(
    identity: &IdentityAuthority,
    options: &DaemonOptions,
) -> Result<Option<String>, DaemonError> {
    match &options.identity_key_file {
        Some(key_file) => {
            let principal = bootstrap_principal(identity, key_file)?;
            Ok(Some(hex(principal.as_bytes())))
        }
        None => Ok(None),
    }
}

/// ADR-0022 operator root-issuance step (fail-closed default): without
/// `DaemonOptions::operator_key_file` the capability authority is not even
/// opened — the capability face stays exactly as it was. Configured, the
/// step opens the authority under `<root>/capability`, bootstraps (or
/// replays) the operator principal, and issues — or replays,
/// deterministically — one root capability.
///
/// # Errors
///
/// Returns [`DaemonError::Capability`] when the authority cannot be opened
/// or rejects the command, and the typed key-file rejections of
/// [`issue_operator_root`].
fn assemble_operator_root(
    identity: &IdentityAuthority,
    options: &DaemonOptions,
) -> Result<
    (
        Option<Arc<CapabilityAuthority>>,
        Option<OperatorRootIssuance>,
    ),
    DaemonError,
> {
    match &options.operator_key_file {
        Some(key_file) => {
            let authority = Arc::new(
                CapabilityAuthority::open(options.root.join("capability"))
                    .map_err(DaemonError::Capability)?,
            );
            let issuance = issue_operator_root(
                identity,
                authority.as_ref(),
                key_file,
                options.operator_purpose_digest,
            )?;
            Ok((Some(authority), Some(issuance)))
        }
        None => Ok((None, None)),
    }
}

struct ServiceCapabilitySpec {
    service: &'static str,
    slot: u64,
    purpose: [u8; 32],
    rights: CapabilityRights,
    namespace: NamespaceId,
}

const LLM_SERVICE_RIGHTS: CapabilityRights = CapabilityRights::SEMANTIC_ADJUDICATE
    .union(CapabilityRights::SEMANTIC_APPEND)
    .union(CapabilityRights::DELEGATE);
const TOOL_SERVICE_RIGHTS: CapabilityRights = CapabilityRights::SEMANTIC_ADJUDICATE
    .union(CapabilityRights::SEMANTIC_APPEND)
    .union(CapabilityRights::SEMANTIC_RETRACT);
const BLOB_SERVICE_RIGHTS: CapabilityRights = TOOL_SERVICE_RIGHTS;

fn service_capability_specs(options: &DaemonOptions) -> Vec<ServiceCapabilitySpec> {
    let mut specs = Vec::new();
    if !matches!(options.llm_gateway, LlmGatewayMode::Disabled) {
        specs.push(ServiceCapabilitySpec {
            service: LLM_GATEWAY_SERVICE,
            slot: crate::service_auth::SERVICE_CAPABILITY_SLOT_LLM_GATEWAY,
            purpose: crate::service_auth::PURPOSE_SERVICE_LLM_GATEWAY,
            rights: LLM_SERVICE_RIGHTS,
            namespace: NamespaceId::from_bytes([0; 16]),
        });
    }
    if options.wasm_sandbox_host.is_some() {
        specs.push(ServiceCapabilitySpec {
            service: TOOL_SANDBOX_SERVICE,
            slot: crate::service_auth::SERVICE_CAPABILITY_SLOT_TOOL_SANDBOX,
            purpose: crate::service_auth::PURPOSE_SERVICE_TOOL_SANDBOX,
            rights: TOOL_SERVICE_RIGHTS,
            namespace: NamespaceId::from_bytes([0; 16]),
        });
    }
    if let Some(workspace) = &options.workspace {
        specs.push(ServiceCapabilitySpec {
            service: crate::blob_control::SERVICE_NAME,
            slot: crate::service_auth::SERVICE_CAPABILITY_SLOT_BLOB_REFERENCE,
            purpose: crate::service_auth::PURPOSE_SERVICE_BLOB_REFERENCE,
            rights: BLOB_SERVICE_RIGHTS,
            namespace: workspace.namespace,
        });
    }
    specs
}

fn provisioned_slot_table(
    capabilities: &[ProvisionedServiceCapability],
    operator_root: Option<&OperatorRootIssuance>,
) -> (Option<PrincipalId>, BTreeMap<u64, CapabilityHandle>) {
    if capabilities.is_empty() {
        return (None, BTreeMap::new());
    }
    let mut slots = BTreeMap::new();
    for capability in capabilities {
        slots.insert(capability.slot, capability.handle);
    }
    (operator_root.map(|issuance| issuance.record.holder), slots)
}

/// Delegates one purpose-bound child per mounted v1.1 service from the
/// purpose-unbound operator root. The unbound root is not registered.
///
/// # Errors
///
/// Returns [`DaemonError::ServiceMount`] when the root cannot delegate into
/// the service purposes, and [`DaemonError::Capability`] when delegation is
/// rejected.
fn provision_operator_service_capabilities(
    identity: &IdentityAuthority,
    capabilities: Option<&Arc<CapabilityAuthority>>,
    operator_root: Option<&OperatorRootIssuance>,
    options: &DaemonOptions,
) -> Result<Vec<ProvisionedServiceCapability>, DaemonError> {
    let specs = service_capability_specs(options);
    if specs.is_empty() {
        return Ok(Vec::new());
    }
    let Some(authority) = capabilities else {
        return Err(DaemonError::ServiceMount(
            "service capability provisioning requires a capability authority".to_owned(),
        ));
    };
    let Some(root) = operator_root else {
        return Err(DaemonError::ServiceMount(
            "service capability provisioning requires an operator root".to_owned(),
        ));
    };
    if root.record.purpose_digest.is_some()
        || !root.record.rights.contains(CapabilityRights::DELEGATE)
    {
        return Err(DaemonError::ServiceMount(
            "service capability provisioning requires a purpose-unbound operator root that can delegate"
                .to_owned(),
        ));
    }
    let Some(key_file) = options.operator_key_file.as_deref() else {
        return Err(DaemonError::ServiceMount(
            "service capability provisioning requires an operator key file".to_owned(),
        ));
    };
    let seed = read_operator_key_seed(key_file)?;
    let signing_key = ed25519_dalek::SigningKey::from_bytes(&seed);
    let public_key = signing_key.verifying_key().to_bytes();
    let binding = bootstrap_principal_for_public_key(identity, public_key)?;
    if binding.principal_id != root.record.holder {
        return Err(DaemonError::ServiceMount(
            "operator root holder does not match the operator key".to_owned(),
        ));
    }
    let mut provisioned = Vec::with_capacity(specs.len());
    for spec in specs {
        let command = DelegateCapabilityRequest {
            parent: root.record.handle,
            delegator_key_id: binding.key_id,
            recipient_key_id: binding.key_id,
            target: CapabilityTarget::Namespace(spec.namespace),
            rights: spec.rights,
            purpose_digest: Some(spec.purpose),
            valid_from_ms: OPERATOR_ROOT_VALID_FROM_MS,
            valid_until_ms: BOOTSTRAP_KEY_VALID_UNTIL_MS,
            delegation_depth_remaining: OPERATOR_ROOT_DELEGATION_DEPTH.saturating_sub(1),
            call_limit: None,
            idempotency_key: service_capability_idempotency_key(
                public_key,
                spec.purpose,
                spec.namespace,
                spec.rights,
            ),
            delegated_at_ms: 0,
        };
        let decision = authority
            .delegate_signed(
                identity,
                SignedDelegateCapabilityRequest {
                    command,
                    signer: binding.principal_id,
                    signature: signing_key
                        .sign(&delegate_command_message(command))
                        .to_bytes(),
                },
            )
            .map_err(DaemonError::Capability)?;
        let record = decision.record();
        if record.purpose_digest != Some(spec.purpose) || record.call_limit.is_some() {
            return Err(DaemonError::ServiceMount(
                "delegated service capability did not keep its purpose bound".to_owned(),
            ));
        }
        provisioned.push(ProvisionedServiceCapability {
            service: spec.service,
            slot: spec.slot,
            handle: record.handle,
        });
    }
    Ok(provisioned)
}

fn service_capability_idempotency_key(
    public_key: [u8; 32],
    purpose: [u8; 32],
    namespace: NamespaceId,
    rights: CapabilityRights,
) -> IdempotencyKey {
    let mut hasher = Sha256::new();
    hasher.update(b"llmos/system-control-daemon/service-capability-idempotency/v1");
    hasher.update(public_key);
    hasher.update(purpose);
    hasher.update(namespace.as_bytes());
    hasher.update(rights.bits().to_be_bytes());
    hasher.update(OPERATOR_ROOT_VALID_FROM_MS.to_be_bytes());
    hasher.update(BOOTSTRAP_KEY_VALID_UNTIL_MS.to_be_bytes());
    hasher.update([OPERATOR_ROOT_DELEGATION_DEPTH.saturating_sub(1)]);
    let digest: [u8; 32] = hasher.finalize().into();
    IdempotencyKey::from_bytes(
        digest[..16]
            .try_into()
            .expect("SHA-256 prefix has fixed length"),
    )
}

/// ADR-0022 operator root-issuance step: read the operator key file under
/// the checked key-file contract (existence, 64-hex seed, Unix `0600`
/// permission bits), bootstrap (or idempotently replay) the operator
/// principal, and issue — or replay — one root capability binding that
/// principal as both issuer and holder over the root namespace. Every
/// timestamped field is deterministic (`0`-anchored, mirroring the bootstrap
/// convention), so restarting with the same key and the same parameters
/// replays the original receipt instead of minting a second root.
///
/// # Errors
///
/// Returns [`DaemonError::OperatorKeyFile`] when the key file violates the
/// contract and [`DaemonError::Capability`] when the capability authority
/// rejects the command (identity resolution, signature gate, or storage).
fn issue_operator_root(
    identity: &IdentityAuthority,
    capabilities: &CapabilityAuthority,
    key_file: &Path,
    purpose_digest: Option<[u8; 32]>,
) -> Result<OperatorRootIssuance, DaemonError> {
    let seed = read_operator_key_seed(key_file)?;
    let signing_key = ed25519_dalek::SigningKey::from_bytes(&seed);
    let public_key = signing_key.verifying_key().to_bytes();
    let binding = bootstrap_principal_for_public_key(identity, public_key)?;
    let command = IssueRootCapabilityRequest {
        issuer_key_id: binding.key_id,
        holder_key_id: binding.key_id,
        target: CapabilityTarget::Namespace(NamespaceId::from_bytes([0; 16])),
        rights: OPERATOR_ROOT_RIGHTS,
        purpose_digest,
        valid_from_ms: OPERATOR_ROOT_VALID_FROM_MS,
        valid_until_ms: BOOTSTRAP_KEY_VALID_UNTIL_MS,
        delegation_depth_remaining: OPERATOR_ROOT_DELEGATION_DEPTH,
        call_limit: None,
        idempotency_key: operator_root_idempotency_key(public_key, purpose_digest),
        issued_at_ms: 0,
    };
    let decision = capabilities
        .issue_root_signed(
            identity,
            SignedIssueRootCapabilityRequest {
                command,
                signer: binding.principal_id,
                signature: signing_key
                    .sign(&issue_root_command_message(command))
                    .to_bytes(),
            },
        )
        .map_err(DaemonError::Capability)?;
    let replayed = matches!(decision, CapabilityIssueDecision::Replayed(..));
    Ok(OperatorRootIssuance {
        replayed,
        record: decision.record(),
        receipt: decision.receipt(),
    })
}

/// Reads the operator key file under the checked contract: the desktop
/// client's 64-hex Ed25519 seed format plus the owner-only `0600` mode on
/// Unix. Known platform boundary: non-Unix hosts carry no POSIX mode bits,
/// so the permission arm is not enforced there (the existence and format
/// arms still are).
///
/// # Errors
///
/// Returns [`DaemonError::OperatorKeyFile`] with the typed contract arm that
/// failed.
fn read_operator_key_seed(key_file: &Path) -> Result<[u8; 32], DaemonError> {
    check_operator_key_mode(key_file)?;
    let content = fs::read_to_string(key_file)
        .map_err(|_| DaemonError::OperatorKeyFile(OperatorKeyFileError::Unreadable))?;
    parse_key_seed(&content)
        .map_err(|_| DaemonError::OperatorKeyFile(OperatorKeyFileError::NotHexSeed))
}

/// Unix permission arm of the operator key-file contract: every
/// group/other permission bit fails closed. Non-Unix platforms register the
/// arm as a known boundary and skip it (there are no POSIX mode bits to
/// read).
#[cfg(unix)]
fn check_operator_key_mode(key_file: &Path) -> Result<(), DaemonError> {
    use std::os::unix::fs::PermissionsExt;

    let mode = fs::metadata(key_file)
        .map_err(|_| DaemonError::OperatorKeyFile(OperatorKeyFileError::Unreadable))?
        .permissions()
        .mode();
    if mode & 0o777 != 0o600 {
        return Err(DaemonError::OperatorKeyFile(
            OperatorKeyFileError::InsecureMode(mode & 0o777),
        ));
    }
    Ok(())
}

/// Non-Unix permission arm: a registered known boundary, not an enforcement
/// (see the Unix half for the contract).
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // the Unix half of this arm fails closed
fn check_operator_key_mode(_key_file: &Path) -> Result<(), DaemonError> {
    Ok(())
}

/// Deterministic ADR-0022 idempotency key: SHA-256 over the daemon domain,
/// the operator public key, and every issuance parameter (target, rights,
/// purpose, validity, depth, call limit). Restarting with the same key and
/// the same parameters replays the original receipt (same key, same request
/// digest); any parameter change — an operator editing the purpose digest or
/// a future revision of the conservative defaults — derives a fresh key and
/// issues a distinct root instead of colliding on the old digest with an
/// `IdempotencyConflict`.
fn operator_root_idempotency_key(
    public_key: [u8; 32],
    purpose_digest: Option<[u8; 32]>,
) -> IdempotencyKey {
    let mut hasher = Sha256::new();
    hasher.update(b"llmos/system-control-daemon/operator-root-idempotency/v1");
    hasher.update(public_key);
    // The issuance target, spelled literally: namespace kind 1 (the
    // capability wire encoding) over the all-zero root namespace id.
    hasher.update([1u8]);
    hasher.update([0u8; 16]);
    hasher.update(OPERATOR_ROOT_RIGHTS.bits().to_be_bytes());
    match purpose_digest {
        Some(digest) => {
            hasher.update([1]);
            hasher.update(digest);
        }
        None => hasher.update([0]),
    }
    hasher.update(OPERATOR_ROOT_VALID_FROM_MS.to_be_bytes());
    hasher.update(BOOTSTRAP_KEY_VALID_UNTIL_MS.to_be_bytes());
    hasher.update([OPERATOR_ROOT_DELEGATION_DEPTH]);
    hasher.update([0]);
    let digest: [u8; 32] = hasher.finalize().into();
    IdempotencyKey::from_bytes(
        digest[..16]
            .try_into()
            .expect("SHA-256 prefix has fixed length"),
    )
}

fn public_key_from_seed(seed: &[u8; 32]) -> [u8; 32] {
    ed25519_dalek::SigningKey::from_bytes(seed)
        .verifying_key()
        .to_bytes()
}

/// Reads the desktop-client key-file format: one file whose trimmed content
/// is exactly 64 hex characters (an Ed25519 seed).
///
/// # Errors
///
/// Returns [`DaemonError::KeyFile`] when the file cannot be read or is not
/// a 64-hex seed.
fn read_key_seed(key_file: &Path) -> Result<[u8; 32], DaemonError> {
    let content =
        fs::read_to_string(key_file).map_err(|_| DaemonError::KeyFile("key file unreadable"))?;
    parse_key_seed(&content)
}

/// Shared 64-hex Ed25519 seed parser (the format half of the desktop-client
/// key-file contract, shared by the identity and operator key paths).
fn parse_key_seed(content: &str) -> Result<[u8; 32], DaemonError> {
    let invalid = || DaemonError::KeyFile("expected 64 hex characters of Ed25519 seed");
    let raw = content.trim().as_bytes();
    if raw.len() != 64 || !raw.iter().all(u8::is_ascii_hexdigit) {
        return Err(invalid());
    }
    let mut seed = [0u8; 32];
    for (index, byte) in seed.iter_mut().enumerate() {
        let hi = (raw[2 * index] as char).to_digit(16).ok_or_else(invalid)?;
        let lo = (raw[2 * index + 1] as char)
            .to_digit(16)
            .ok_or_else(invalid)?;
        *byte = u8::try_from(hi * 16 + lo).map_err(|_| invalid())?;
    }
    Ok(seed)
}

fn digest32(domain: &[u8], public_key: [u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    hasher.update(public_key);
    hasher.finalize().into()
}

fn digest16(domain: &[u8], public_key: [u8; 32]) -> [u8; 16] {
    let digest = digest32(domain, public_key);
    let mut key = [0u8; 16];
    key.copy_from_slice(&digest[..16]);
    key
}

/// Handshake nonce random source: splitmix64 seeded from OS entropy at
/// assembly (fail-closed where a device read can fail), mirroring the
/// dev-fixture posture. Production wiring keeps everything inside the
/// process boundary; the seed never leaves it.
struct RandomSource {
    state: Arc<AtomicU64>,
}

impl RandomSource {
    /// # Errors
    ///
    /// Returns [`DaemonError::Io`] when the OS random source cannot be read;
    /// the daemon refuses to serve handshakes with a guessed seed.
    fn from_os() -> Result<Self, DaemonError> {
        Ok(Self {
            state: Arc::new(AtomicU64::new(os_entropy_seed()? | 1)),
        })
    }

    fn next_u64(&self) -> u64 {
        let mut value = self
            .state
            .fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
        value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn bytes32(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (index, chunk) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let value = self.next_u64().wrapping_add((index as u64) << 32);
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        out
    }
}

/// Unix entropy seed: eight bytes read from `/dev/urandom` (fail-closed).
#[cfg(unix)]
fn os_entropy_seed() -> Result<u64, DaemonError> {
    use std::io::Read as _;

    let mut buffer = [0u8; 8];
    let mut source = fs::File::open("/dev/urandom").map_err(DaemonError::Io)?;
    source.read_exact(&mut buffer).map_err(DaemonError::Io)?;
    Ok(u64::from_le_bytes(buffer))
}

/// Windows entropy seed: no `/dev/urandom` device exists, so the splitmix64
/// state is seeded by mixing the std hasher's process-random OS seed, the
/// wall clock, and the pid through the same splitmix64 finalizer. Same
/// dev-fixture posture as the Unix half: the seed stays inside the process
/// and only has to be unpredictable per daemon start. The wall-clock read
/// below is **uniqueness/entropy mixing only** (F10/W61-A classification:
/// pure operational use) — it is never used as a timestamp value; every
/// authoritative time this daemon stamps comes from the `AuthorityClock`.
///
/// The `Result` signature is kept uniform with the Unix half (whose device
/// read fails closed) so [`RandomSource::from_os`] stays one un-gated call.
#[cfg(windows)]
#[allow(clippy::unnecessary_wraps)] // no Windows entropy source can fail
fn os_entropy_seed() -> Result<u64, DaemonError> {
    use std::collections::hash_map::RandomState;
    use std::hash::BuildHasher as _;
    use std::hash::Hasher as _;

    let mut seed = RandomState::new().build_hasher().finish();
    seed ^= u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default(),
    )
    .unwrap_or(u64::MAX);
    seed ^= u64::from(std::process::id());
    seed = (seed ^ (seed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    seed = (seed ^ (seed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    Ok(seed ^ (seed >> 31))
}

/// Operational monotonic-ns reading for the request-deadline freshness gate
/// (`deadline_monotonic_ns <= now` → `DeadlineExpired` in
/// `validate_sabi_request_context`). This is **not** an authoritative
/// timing source (F10/W61-A classification: pure operational measurement):
/// it never enters a durable record, receipt, or decision trail — the
/// `AuthorityClock`'s wall domain (via [`crate::auth::serve_validated`])
/// owns every authoritative timestamp both endpoints stamp. The clock
/// authority exposes no monotonic-ns domain (its tick domain is logical `+1`, its
/// wall domain is milliseconds), so the bare system clock remains the
/// deliberate source here.
fn monotonic_now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX))
        .unwrap_or_default()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct ServiceSessionKey {
    principal: [u8; 16],
    application: [u8; 16],
    process: [u8; 16],
    generation: u64,
}

enum OpenSessionError {
    Caller,
    Ambiguous,
    Poisoned,
}

struct MountedServices {
    authorizer: Option<Arc<crate::service_auth::AuthorityServiceAuthorizer>>,
    llm: Option<Arc<crate::llm_gateway_control::LlmGatewayControlPlane>>,
    tools: Option<Arc<crate::tool_sandbox_control::ToolSandboxControl>>,
    blobs: Option<Arc<BlobReferenceService>>,
}

fn validate_service_mounts(options: &DaemonOptions) -> Result<(), DaemonError> {
    match (&options.wasm_sandbox_host, &options.tool_registry_manifest) {
        (None, None) | (Some(_), Some(_)) => {}
        _ => {
            return Err(DaemonError::ServiceMount(
                "tool sandbox requires both a wasm host and a registry manifest".to_owned(),
            ));
        }
    }
    if (options.provision_service_capabilities || options.provision_llm_root_account)
        && options.operator_key_file.is_none()
    {
        return Err(DaemonError::ServiceMount(
            "service provisioning requires an operator key file".to_owned(),
        ));
    }
    if options.provision_llm_root_account && matches!(options.llm_gateway, LlmGatewayMode::Disabled)
    {
        return Err(DaemonError::ServiceMount(
            "llm root provisioning requires a mounted llm gateway".to_owned(),
        ));
    }
    if !options.llm_priced_models.is_empty()
        && matches!(options.llm_gateway, LlmGatewayMode::Disabled)
    {
        return Err(DaemonError::ServiceMount(
            "an llm model price requires a mounted llm gateway".to_owned(),
        ));
    }
    if options.llm_child_session.is_some() {
        if matches!(options.llm_gateway, LlmGatewayMode::Disabled) {
            return Err(DaemonError::ServiceMount(
                "llm child registration requires a mounted llm gateway".to_owned(),
            ));
        }
        if options.operator_key_file.is_none() || !options.provision_llm_root_account {
            return Err(DaemonError::ServiceMount(
                "llm child registration requires an operator key and llm root provisioning"
                    .to_owned(),
            ));
        }
    }
    Ok(())
}

fn service_mount_requested(options: &DaemonOptions) -> bool {
    !matches!(options.llm_gateway, LlmGatewayMode::Disabled)
        || options.wasm_sandbox_host.is_some()
        || options.workspace.is_some()
}

fn service_clock() -> Arc<ToolServiceClock> {
    Arc::new(|| {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| AuthorizationError::TimeUnavailable)?;
        Ok(ServiceTime {
            wall_ms: u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
            monotonic_ns: monotonic_now_ns(),
        })
    })
}

fn embedded_llm_shim() -> Result<LlmEnforcementShim, DaemonError> {
    let slots = vec![DirectKeySlotConfig::new(
        "embedded-slot",
        "embedded",
        SecretCredential::new("embedded-credential"),
    )];
    let pool = DirectKeyPoolScheduler::new(DirectKeyPoolConfig::new(
        "http://127.0.0.1:9/v1",
        KeySelectionStrategy::RoundRobin,
        slots,
    ))
    .map_err(|error: LlmDriverError| DaemonError::ServiceMount(error.to_string()))?;
    Ok(LlmEnforcementShim::from_direct_pool(
        Arc::new(pool),
        "unpriced",
        "unpriced",
        Vec::new(),
    ))
}

fn llm_shim(mode: &LlmGatewayMode) -> Result<LlmEnforcementShim, DaemonError> {
    match mode {
        LlmGatewayMode::Disabled => Err(DaemonError::ServiceMount(
            "llm gateway mode is disabled".to_owned(),
        )),
        LlmGatewayMode::Discover { keypool_config } => {
            LlmEnforcementShim::discover(keypool_config.as_deref())
                .map_err(|error| DaemonError::ServiceMount(error.to_string()))
        }
        LlmGatewayMode::Embedded => embedded_llm_shim(),
    }
}

fn open_gateway(root: &Path, config: GatewayConfig) -> Result<Gateway, DaemonError> {
    let open_existing = root.join("llm-gateway.wal").is_file();
    let gateway = if open_existing {
        Gateway::open(root, config)
    } else {
        Gateway::initialize(root, config)
    };
    gateway.map_err(|error: GatewayError| DaemonError::ServiceMount(error.to_string()))
}

#[allow(clippy::too_many_lines)]
fn llm_root_holder(
    options: &DaemonOptions,
    operator_root: Option<&OperatorRootIssuance>,
) -> Result<Option<PrincipalId>, DaemonError> {
    if !options.provision_llm_root_account {
        return Ok(None);
    }
    match operator_root {
        Some(issuance) => Ok(Some(issuance.record.holder)),
        None => Err(DaemonError::ServiceMount(
            "llm root provisioning requires an operator root".to_owned(),
        )),
    }
}

fn register_configured_llm_child(
    plane: &crate::llm_gateway_control::LlmGatewayControlPlane,
    options: &DaemonOptions,
    holder: Option<PrincipalId>,
) -> Result<(), DaemonError> {
    let Some(child) = options.llm_child_session else {
        return Ok(());
    };
    let holder = holder.ok_or_else(|| {
        DaemonError::ServiceMount("llm child registration requires an operator root".to_owned())
    })?;
    plane.register_child_session(ChildSessionBinding {
        recipient: RuntimeCaller {
            principal: holder,
            application: child.application,
            process: child.process,
            process_generation: child.process_generation,
            session: child.session,
        },
        stable_identity: [0; 16],
        delegated: false,
    });
    Ok(())
}

fn gateway_prices(options: &DaemonOptions) -> Result<PriceRegistry, DaemonError> {
    if options.llm_priced_models.is_empty() {
        return Ok(PriceRegistry::default());
    }
    let prices = options.llm_priced_models.iter().map(|model| ModelPrice {
        model: model.clone(),
        version: 1,
        max_output_tokens: 1_024,
        accounting: ModelAccounting::NoReasoning,
        prompt_microcredits_per_kilotoken: 1,
        output_microcredits_per_kilotoken: 1,
    });
    PriceRegistry::new(prices)
        .map_err(|error: GatewayError| DaemonError::ServiceMount(error.to_string()))
}

fn mount_v11_services(
    options: &DaemonOptions,
    identity: &Arc<IdentityAuthority>,
    authorizer: Option<Arc<crate::service_auth::AuthorityServiceAuthorizer>>,
    capabilities: Option<&Arc<CapabilityAuthority>>,
    llm_root_holder: Option<PrincipalId>,
) -> Result<MountedServices, DaemonError> {
    if !service_mount_requested(options) {
        return Ok(MountedServices {
            authorizer,
            llm: None,
            tools: None,
            blobs: None,
        });
    }
    let Some(authorizer) = authorizer else {
        return Err(DaemonError::ServiceMount(
            "v1.1 services require a capability authority".to_owned(),
        ));
    };
    let Some(capabilities) = capabilities else {
        return Err(DaemonError::ServiceMount(
            "v1.1 services require a capability authority".to_owned(),
        ));
    };
    let clock = service_clock();
    let llm = if matches!(options.llm_gateway, LlmGatewayMode::Disabled) {
        None
    } else {
        let directory = options.root.join("llm-gateway");
        fs::create_dir_all(&directory).map_err(DaemonError::Io)?;
        let authorizer_for_gateway = Arc::clone(&authorizer);
        let policy: Arc<dyn ServiceAuthorizer> = authorizer_for_gateway;
        let gateway = open_gateway(
            &directory,
            GatewayConfig {
                shim: llm_shim(&options.llm_gateway)?,
                prices: gateway_prices(options)?,
                limits: GatewayLimits::default(),
                authorizer: Some(policy),
                time: Arc::clone(&clock) as Arc<ToolServiceClock>,
            },
        )?;
        let mut plane = crate::llm_gateway_control::LlmGatewayControlPlane::new(
            gateway,
            Arc::clone(&authorizer),
        );
        if let Some(holder) = llm_root_holder {
            plane = plane.with_operator_root_provision(holder, BOOTSTRAP_KEY_VALID_UNTIL_MS);
        }
        register_configured_llm_child(&plane, options, llm_root_holder)?;
        Some(Arc::new(plane))
    };
    let tools = match (
        options.wasm_sandbox_host.as_deref(),
        options.tool_registry_manifest.as_deref(),
    ) {
        (Some(host), Some(manifest)) => {
            let manifest = fs::read_to_string(manifest).map_err(DaemonError::Io)?;
            let journal = options.root.join("tool-operations.wal");
            Some(Arc::new(
                crate::tool_sandbox_control::ToolSandboxControl::open(
                    host,
                    &manifest,
                    Arc::clone(capabilities),
                    Arc::clone(&authorizer),
                    &journal,
                    Arc::clone(&clock),
                )
                .map_err(|error| DaemonError::ServiceMount(error.to_string()))?,
            ))
        }
        _ => None,
    };
    let blobs = if let Some(workspace) = options.workspace.as_ref() {
        let resolver: Arc<dyn WorkspaceResolver> = Arc::new(ConfiguredWorkspace::open(workspace)?);
        let authorizer_for_blob = Arc::clone(&authorizer);
        let policy: Arc<dyn ServiceAuthorizer> = authorizer_for_blob;
        Some(Arc::new(
            BlobReferenceService::new(
                Arc::clone(capabilities),
                Arc::clone(identity),
                policy,
                resolver,
                RootedWorkspaceOpener,
                Arc::clone(&clock),
                BlobConfig::default(),
            )
            .map_err(|error: BlobError| DaemonError::ServiceMount(error.to_string()))?,
        ))
    } else {
        None
    };
    Ok(MountedServices {
        authorizer: Some(authorizer),
        llm,
        tools,
        blobs,
    })
}

struct ConfiguredWorkspace {
    binding: WorkspaceBinding,
    directory: cap_std::fs::Dir,
}

impl ConfiguredWorkspace {
    fn open(mount: &WorkspaceMount) -> Result<Self, DaemonError> {
        let metadata = fs::symlink_metadata(&mount.root).map_err(DaemonError::Io)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(DaemonError::ServiceMount(
                "workspace root must be a real directory".to_owned(),
            ));
        }
        let directory =
            cap_std::fs::Dir::open_ambient_dir(&mount.root, cap_std::ambient_authority())
                .map_err(DaemonError::Io)?;
        Ok(Self {
            binding: WorkspaceBinding {
                workspace: mount.workspace,
                namespace: mount.namespace,
                revision: mount.revision,
            },
            directory,
        })
    }
}

impl WorkspaceResolver for ConfiguredWorkspace {
    fn resolve(
        &self,
        _caller: &RuntimeCaller,
        workspace: WorkspaceBinding,
    ) -> Result<AuthorizedWorkspace, BlobError> {
        if workspace != self.binding {
            return Err(BlobError::UnsupportedBinding);
        }
        let directory = self.directory.try_clone().map_err(BlobError::Io)?;
        Ok(AuthorizedWorkspace::managed_local(self.binding, directory))
    }
}

fn wall_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

fn service_failure(request: &Envelope, code: SabiErrorCode, message: &str) -> Envelope {
    let correlation = match request.common_context.as_ref() {
        Some(envelope::CommonContext::RequestContext(context))
            if context.correlation_id.len() == 16 =>
        {
            context.correlation_id.clone()
        }
        _ if request.request_id.len() == 16 => request.request_id.clone(),
        _ => vec![0; 16],
    };
    let mut response = request.clone();
    response.payload.clear();
    response.common_context = Some(envelope::CommonContext::ResponseContext(
        SabiResponseContext {
            correlation_id: correlation,
            operation: None,
            receipts: Vec::new(),
            failure: Some(SabiFailure {
                code: code.into(),
                retry: RetryDirective::DoNotRetry.into(),
                safe_message: message.to_owned(),
            }),
        },
    ));
    response
}

async fn v11_response(
    daemon: &SystemControlDaemon,
    principal: Option<PrincipalId>,
    request: &Envelope,
) -> Option<Envelope> {
    let configured = match request.service.as_str() {
        LLM_GATEWAY_SERVICE => daemon.llm_gateway_plane.is_some(),
        TOOL_SANDBOX_SERVICE => daemon.tool_sandbox.is_some(),
        BLOB_REFERENCE_SERVICE => daemon.blob_reference.is_some(),
        _ => return None,
    };
    if !configured {
        let message = match request.service.as_str() {
            LLM_GATEWAY_SERVICE => "LlmGateway service is not configured",
            TOOL_SANDBOX_SERVICE => "ToolSandbox service is not configured",
            _ => "BlobReference service is not configured",
        };
        return Some(service_failure(
            request,
            SabiErrorCode::NotSupported,
            message,
        ));
    }
    let Some(principal) = principal else {
        return Some(service_failure(
            request,
            SabiErrorCode::Rights,
            "authenticated principal is required",
        ));
    };
    let session = match open_service_session(daemon, principal, request) {
        Ok(session) => session,
        Err(OpenSessionError::Ambiguous) => {
            return Some(service_failure(
                request,
                SabiErrorCode::State,
                "llm child session is ambiguous",
            ));
        }
        Err(OpenSessionError::Caller) => {
            return Some(service_failure(
                request,
                SabiErrorCode::Rights,
                "service caller identity is not bound",
            ));
        }
        Err(OpenSessionError::Poisoned) => {
            return Some(service_failure(
                request,
                SabiErrorCode::Durability,
                "service session registry is unavailable",
            ));
        }
    };
    let now_monotonic_ns = monotonic_now_ns();
    let now_wall_ms = wall_now_ms();
    Some(match request.service.as_str() {
        LLM_GATEWAY_SERVICE => {
            crate::llm_gateway_control::LlmGatewayControl::new(
                daemon.llm_gateway_plane.as_deref(),
                &session,
                now_monotonic_ns,
                now_wall_ms,
            )
            .handle_for_ipc(request)
            .await
        }
        TOOL_SANDBOX_SERVICE => daemon.tool_sandbox.as_ref().map_or_else(
            || {
                service_failure(
                    request,
                    SabiErrorCode::NotSupported,
                    "ToolSandbox service is not configured",
                )
            },
            |tools| tools.handle_for_ipc(&session, request, now_monotonic_ns, now_wall_ms),
        ),
        _ => crate::blob_control::BlobControl::new(daemon.blob_reference.as_deref(), &session)
            .handle_for_ipc(request),
    })
}

fn open_service_session(
    daemon: &SystemControlDaemon,
    principal: PrincipalId,
    request: &Envelope,
) -> Result<Arc<crate::service_auth::ServiceSession>, OpenSessionError> {
    let (application, process, generation) = caller_binding(request)?;
    let key = ServiceSessionKey {
        principal: principal.into_bytes(),
        application: application.into_bytes(),
        process: process.into_bytes(),
        generation: generation.get(),
    };
    {
        let sessions = daemon
            .service_sessions
            .lock()
            .map_err(|_| OpenSessionError::Poisoned)?;
        if let Some(existing) = sessions.get(&key) {
            return Ok(Arc::clone(existing));
        }
    }
    let mut registrations = if daemon
        .provisioned_holder
        .is_some_and(|holder| holder == principal)
    {
        daemon.provisioned_slots.clone()
    } else {
        BTreeMap::new()
    };
    let global_registrations = daemon
        .service_registrations
        .lock()
        .map_err(|_| OpenSessionError::Poisoned)?
        .clone();
    for (slot, handle) in global_registrations {
        registrations.insert(slot, handle);
    }
    let session_id = match daemon
        .llm_gateway_plane
        .as_ref()
        .map(|plane| plane.adopt_session(principal, application, process, generation))
    {
        Some(crate::llm_gateway_control::SessionAdoption::Unique(session)) => session,
        Some(crate::llm_gateway_control::SessionAdoption::Ambiguous) => {
            return Err(OpenSessionError::Ambiguous);
        }
        Some(crate::llm_gateway_control::SessionAdoption::None) | None => {
            crate::llm_gateway_control::deterministic_service_session(
                principal,
                application,
                process,
                generation,
            )
        }
    };
    let session = Arc::new(crate::service_auth::ServiceSession::new(
        principal,
        session_id,
        &registrations,
    ));
    let mut sessions = daemon
        .service_sessions
        .lock()
        .map_err(|_| OpenSessionError::Poisoned)?;
    Ok(Arc::clone(sessions.entry(key).or_insert(session)))
}

fn caller_binding(
    request: &Envelope,
) -> Result<(ApplicationId, ProcessId, Generation), OpenSessionError> {
    let Some(envelope::CommonContext::RequestContext(context)) = request.common_context.as_ref()
    else {
        return Err(OpenSessionError::Caller);
    };
    let Some(caller) = context.caller.as_ref() else {
        return Err(OpenSessionError::Caller);
    };
    let Ok(application) = <[u8; 16]>::try_from(caller.application_id.as_slice()) else {
        return Err(OpenSessionError::Caller);
    };
    let Ok(process) = <[u8; 16]>::try_from(caller.process_id.as_slice()) else {
        return Err(OpenSessionError::Caller);
    };
    let Some(generation) = std::num::NonZeroU64::new(caller.process_generation) else {
        return Err(OpenSessionError::Caller);
    };
    Ok((
        ApplicationId::from_bytes(application),
        ProcessId::from_bytes(process),
        Generation::new(generation),
    ))
}
