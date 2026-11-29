//! Daemon-mounted `llm_gateway` channel and authoritative child-session routing.
//!
//! ADR-0028 3A: selectors only look up a host-registered child. The daemon
//! derives `stable_identity`, recomputes `delegated` from an explicit
//! parent-child edge plus the capability `DELEGATE` bit, and routes child
//! accounts by the journal recipient. A restart reloads those recipients
//! from the gateway journal instead of zero-filling a missing root route.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use nlos_capability::service_call::RuntimeCaller;
use nlos_driver_llm_http::llm_gateway::{
    ChildBudgetBinding, ChildSessionBinding, Gateway, GatewayAccountBinding, GatewayError,
    RootAccountBinding, SERVICE_NAME,
};
use nlos_schema::sabi::v1::{
    Envelope, LlmUsageWire, RetryDirective, SabiErrorCode, SabiFailure, SabiResponseContext,
    envelope,
};
use nlos_schema::{REQUEST_ID_BYTES, decode_sabi_envelope, encode_sabi_envelope};
use nlos_types::{ApplicationId, Generation, NamespaceId, PrincipalId, ProcessId, SessionId};
use sha2::{Digest, Sha256};

use crate::service_auth::{
    AuthorityServiceAuthorizer, ServiceSession, call_binding_for_request, service_time,
};

/// One journal-backed gateway account and the namespace stored on that account.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LlmAccountRoute {
    /// Activated journal account.
    pub account: GatewayAccountBinding,
    /// Namespace copied from the account binding. Child routes keep this
    /// value when the parent root route is absent.
    pub namespace: NamespaceId,
}

/// How the daemon should adopt a service-session id for one runtime caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionAdoption {
    /// Exactly one live child registration or recovered recipient matches.
    Unique(SessionId),
    /// More than one child claims this process incarnation. The caller must
    /// not fall through onto the parent root account.
    Ambiguous,
    /// No child claims this caller. The daemon may assign its own session id.
    None,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct CallerKey {
    principal: [u8; 16],
    application: [u8; 16],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct RuntimeKey {
    principal: [u8; 16],
    application: [u8; 16],
    process: [u8; 16],
    process_generation: u64,
    session: [u8; 16],
}

fn caller_key(principal: PrincipalId, application: ApplicationId) -> CallerKey {
    CallerKey {
        principal: principal.into_bytes(),
        application: application.into_bytes(),
    }
}

fn runtime_key(caller: RuntimeCaller) -> RuntimeKey {
    RuntimeKey {
        principal: caller.principal.into_bytes(),
        application: caller.application.into_bytes(),
        process: caller.process.into_bytes(),
        process_generation: caller.process_generation.get(),
        session: caller.session.into_bytes(),
    }
}

/// Derives the daemon-owned child identity. Caller-supplied bytes are ignored.
#[must_use]
pub fn derive_stable_child_identity(recipient: &RuntimeCaller) -> [u8; 16] {
    let digest = Sha256::new()
        .chain_update(b"nlos/daemon/child-session/v1")
        .chain_update(recipient.principal.as_bytes())
        .chain_update(recipient.application.as_bytes())
        .chain_update(recipient.process.as_bytes())
        .chain_update(recipient.process_generation.get().to_be_bytes())
        .chain_update(recipient.session.as_bytes())
        .finalize();
    let mut identity = [0_u8; 16];
    identity.copy_from_slice(&digest[..16]);
    identity
}

/// Deterministic service-session id used when no child recipient claims the caller.
#[must_use]
pub fn deterministic_service_session(
    principal: PrincipalId,
    application: ApplicationId,
    process: ProcessId,
    process_generation: Generation,
) -> SessionId {
    let digest = Sha256::new()
        .chain_update(b"nlos/daemon/service-session/v1")
        .chain_update(principal.as_bytes())
        .chain_update(application.as_bytes())
        .chain_update(process.as_bytes())
        .chain_update(process_generation.get().to_be_bytes())
        .finalize();
    let mut session = [0_u8; 16];
    session.copy_from_slice(&digest[..16]);
    SessionId::from_bytes(session)
}

enum SelectorBytes {
    Absent,
    Present([u8; 16]),
    Malformed,
}

fn selector_bytes(bytes: &[u8]) -> SelectorBytes {
    if bytes.is_empty() {
        SelectorBytes::Absent
    } else if let Ok(value) = <[u8; 16]>::try_from(bytes) {
        SelectorBytes::Present(value)
    } else {
        SelectorBytes::Malformed
    }
}

enum PreparedChild {
    Ready(ChildSessionBinding),
    Reject(SabiErrorCode, &'static str),
}

/// Host policy that may open one root account for the operator principal.
///
/// The application id comes from the authenticated session's pinned caller.
/// Limits, namespace, and validity are host constants. Wire selectors cannot
/// change them, and a different principal is left unprovisioned.
struct LlmRootProvisionPolicy {
    principal: PrincipalId,
    namespace: NamespaceId,
    authorization_domain: [u8; 16],
    generation: Generation,
    valid_until_ms: u64,
    limits: LlmUsageWire,
}

/// Authoritative daemon-side registry for managed child sessions and budget
/// accounts. Selectors on the wire only look up entries here; they never
/// create authority by themselves.
pub struct LlmGatewayControlPlane {
    gateway: Gateway,
    authorizer: Arc<AuthorityServiceAuthorizer>,
    root_accounts: Mutex<BTreeMap<CallerKey, LlmAccountRoute>>,
    child_sessions: Mutex<BTreeMap<(ProcessId, SessionId), ChildSessionBinding>>,
    child_accounts: Mutex<BTreeMap<RuntimeKey, LlmAccountRoute>>,
    delegations: Mutex<BTreeSet<(CallerKey, RuntimeKey)>>,
    root_policy: Option<LlmRootProvisionPolicy>,
    provision_gate: Mutex<()>,
}

impl LlmGatewayControlPlane {
    /// Opens the plane and reloads root and child routes from the journal.
    #[must_use]
    pub fn new(gateway: Gateway, authorizer: Arc<AuthorityServiceAuthorizer>) -> Self {
        let plane = Self {
            gateway,
            authorizer,
            root_accounts: Mutex::new(BTreeMap::new()),
            child_sessions: Mutex::new(BTreeMap::new()),
            child_accounts: Mutex::new(BTreeMap::new()),
            delegations: Mutex::new(BTreeSet::new()),
            root_policy: None,
            provision_gate: Mutex::new(()),
        };
        plane.recover_journal_routes();
        plane
    }

    /// Enables host provisioning of one LLM root account per application of
    /// `principal`. Unconfigured planes stay fail-closed.
    #[must_use]
    pub(crate) fn with_operator_root_provision(
        mut self,
        principal: PrincipalId,
        valid_until_ms: u64,
    ) -> Self {
        self.root_policy = Some(LlmRootProvisionPolicy {
            principal,
            namespace: NamespaceId::from_bytes([0; 16]),
            authorization_domain: *b"nlos-llm-root-v1",
            generation: Generation::INITIAL,
            valid_until_ms,
            limits: LlmUsageWire {
                api_calls: 10_000,
                prompt_tokens: 1_000_000,
                completion_tokens: 1_000_000,
                total_tokens: 2_000_000,
                cost_microcredits: 1_000_000_000,
            },
        });
        self
    }

    #[must_use]
    pub const fn gateway(&self) -> &Gateway {
        &self.gateway
    }

    /// Registers a host-provisioned root account for a principal/application.
    pub fn register_root_account(
        &self,
        principal: PrincipalId,
        application: ApplicationId,
        namespace: NamespaceId,
        account: GatewayAccountBinding,
    ) {
        if let Ok(mut accounts) = self.root_accounts.lock() {
            accounts.insert(
                caller_key(principal, application),
                LlmAccountRoute { account, namespace },
            );
        }
    }

    /// Registers a real managed child session after trusted launch/handshake.
    ///
    /// The caller-supplied `stable_identity` and `delegated` flag are
    /// discarded. Identity is derived from the recipient, and delegation is
    /// recomputed later from the explicit edge plus the capability bit.
    pub fn register_child_session(&self, mut binding: ChildSessionBinding) {
        binding.stable_identity = derive_stable_child_identity(&binding.recipient);
        binding.delegated = false;
        if let Ok(mut children) = self.child_sessions.lock() {
            children.insert(
                (binding.recipient.process, binding.recipient.session),
                binding,
            );
        }
    }

    /// Records that `parent` may delegate budget to `child`.
    ///
    /// The edge alone does not set `delegated`. Cross-domain attenuation
    /// also requires a presented capability with the `DELEGATE` bit.
    pub fn register_delegation(
        &self,
        parent: PrincipalId,
        parent_application: ApplicationId,
        child: RuntimeCaller,
    ) {
        if let Ok(mut edges) = self.delegations.lock() {
            edges.insert((caller_key(parent, parent_application), runtime_key(child)));
        }
    }

    /// Removes a child session at process/session exit. Later attenuation
    /// selectors fail closed instead of reusing a stale incarnation.
    pub fn unregister_child_session(&self, process: ProcessId, session: SessionId) {
        if let Ok(mut children) = self.child_sessions.lock() {
            children.remove(&(process, session));
        }
    }

    /// Returns the journal route for a caller. Child recipients win over the
    /// parent root. The namespace is the one stored on that account.
    #[must_use]
    pub fn route_for(&self, caller: RuntimeCaller) -> Option<LlmAccountRoute> {
        if let Ok(children) = self.child_accounts.lock()
            && let Some(route) = children.get(&runtime_key(caller)).copied()
        {
            return Some(route);
        }
        self.root_accounts
            .lock()
            .ok()?
            .get(&caller_key(caller.principal, caller.application))
            .copied()
    }

    /// Adopts the session id of the unique child that already owns this
    /// process incarnation, from the live registry or a recovered journal
    /// recipient. Ambiguous matches must not spend the parent root.
    #[must_use]
    pub fn adopt_session(
        &self,
        principal: PrincipalId,
        application: ApplicationId,
        process: ProcessId,
        process_generation: Generation,
    ) -> SessionAdoption {
        let live = self.child_sessions.lock().ok();
        let mut sessions = Vec::new();
        if let Some(children) = live.as_ref() {
            for binding in children.values() {
                let recipient = binding.recipient;
                if recipient.principal == principal
                    && recipient.application == application
                    && recipient.process == process
                    && recipient.process_generation == process_generation
                {
                    sessions.push(recipient.session);
                }
            }
        }
        sessions.sort_unstable();
        sessions.dedup();
        match sessions.as_slice() {
            [session] => return SessionAdoption::Unique(*session),
            [_, ..] => return SessionAdoption::Ambiguous,
            [] => {}
        }
        drop(live);
        let Ok(accounts) = self.child_accounts.lock() else {
            return SessionAdoption::None;
        };
        let mut recovered = Vec::new();
        for key in accounts.keys() {
            if key.principal == principal.into_bytes()
                && key.application == application.into_bytes()
                && key.process == process.into_bytes()
                && key.process_generation == process_generation.get()
            {
                recovered.push(SessionId::from_bytes(key.session));
            }
        }
        recovered.sort_unstable();
        recovered.dedup();
        match recovered.as_slice() {
            [session] => SessionAdoption::Unique(*session),
            [_, ..] => SessionAdoption::Ambiguous,
            [] => SessionAdoption::None,
        }
    }

    fn recover_journal_routes(&self) {
        let Ok(accounts) = self.gateway.journal_accounts() else {
            return;
        };
        let Ok(mut roots) = self.root_accounts.lock() else {
            return;
        };
        let Ok(mut children) = self.child_accounts.lock() else {
            return;
        };
        for account in accounts {
            let route = LlmAccountRoute {
                namespace: account.namespace(),
                account,
            };
            if let Some(recipient) = account.recipient() {
                children.insert(runtime_key(recipient), route);
            } else {
                roots.insert(
                    caller_key(account.principal(), account.application()),
                    route,
                );
            }
        }
    }

    fn account_for(&self, caller: RuntimeCaller) -> Option<LlmAccountRoute> {
        self.route_for(caller)
    }

    /// Returns the caller's route, provisioning a host-configured root when
    /// the caller is the operator principal and no route exists yet.
    fn ensure_root_account(
        &self,
        caller: RuntimeCaller,
    ) -> Result<Option<LlmAccountRoute>, &'static str> {
        if let Some(route) = self.account_for(caller) {
            return Ok(Some(route));
        }
        let Some(policy) = self.root_policy.as_ref() else {
            return Ok(None);
        };
        if caller.principal != policy.principal {
            return Ok(None);
        }
        let _guard = self
            .provision_gate
            .lock()
            .map_err(|_| "LlmGateway root provision lock is poisoned")?;
        if let Some(route) = self.account_for(caller) {
            return Ok(Some(route));
        }
        let account = self
            .gateway
            .provision_root(
                RootAccountBinding {
                    principal: caller.principal,
                    application: caller.application,
                    namespace: policy.namespace,
                    authorization_domain: policy.authorization_domain,
                    generation: policy.generation,
                    valid_until_ms: policy.valid_until_ms,
                },
                policy.limits,
            )
            .map_err(root_provision_failure)?;
        self.register_root_account(
            caller.principal,
            caller.application,
            policy.namespace,
            account,
        );
        self.account_for(caller)
            .ok_or("LlmGateway root provision was not installed")
            .map(Some)
    }

    #[allow(clippy::too_many_lines)]
    fn resolve_child(
        &self,
        request: &nlos_schema::sabi::v1::AttenuateBudgetRequest,
        caller: RuntimeCaller,
        parent_namespace: NamespaceId,
        presented: &[nlos_capability::CapabilityHandle],
        now_wall_ms: u64,
    ) -> PreparedChild {
        let process = selector_bytes(&request.child_process_id);
        let session = selector_bytes(&request.child_session_id);
        let principal = selector_bytes(&request.child_principal_id);
        if matches!(process, SelectorBytes::Malformed)
            || matches!(session, SelectorBytes::Malformed)
            || matches!(principal, SelectorBytes::Malformed)
        {
            return PreparedChild::Reject(
                SabiErrorCode::InvalidArgument,
                "invalid LlmGateway child selector",
            );
        }
        let Ok(children) = self.child_sessions.lock() else {
            return PreparedChild::Reject(
                SabiErrorCode::Durability,
                "LlmGateway child registry is unavailable",
            );
        };
        let child = match (process, session) {
            (SelectorBytes::Present(process), SelectorBytes::Present(session)) => {
                let process = ProcessId::from_bytes(process);
                let session = SessionId::from_bytes(session);
                let Some(binding) = children.get(&(process, session)).copied() else {
                    return PreparedChild::Reject(
                        SabiErrorCode::NotFound,
                        "LlmGateway child session is not registered",
                    );
                };
                binding
            }
            (SelectorBytes::Present(process), SelectorBytes::Absent) => {
                let process = ProcessId::from_bytes(process);
                let mut matches = children
                    .iter()
                    .filter(|((candidate, _), _)| *candidate == process)
                    .map(|(_, binding)| *binding);
                let Some(first) = matches.next() else {
                    return PreparedChild::Reject(
                        SabiErrorCode::NotFound,
                        "LlmGateway child session is not registered",
                    );
                };
                if matches.next().is_some() {
                    return PreparedChild::Reject(
                        SabiErrorCode::State,
                        "LlmGateway child session selector is ambiguous",
                    );
                }
                first
            }
            (SelectorBytes::Absent, SelectorBytes::Present(session)) => {
                let session = SessionId::from_bytes(session);
                let mut matches = children
                    .iter()
                    .filter(|((_, candidate), _)| *candidate == session)
                    .map(|(_, binding)| *binding);
                let Some(first) = matches.next() else {
                    return PreparedChild::Reject(
                        SabiErrorCode::NotFound,
                        "LlmGateway child session is not registered",
                    );
                };
                if matches.next().is_some() {
                    return PreparedChild::Reject(
                        SabiErrorCode::State,
                        "LlmGateway child session selector is ambiguous",
                    );
                }
                first
            }
            (SelectorBytes::Absent, SelectorBytes::Absent)
            | (SelectorBytes::Malformed, _)
            | (_, SelectorBytes::Malformed) => {
                return PreparedChild::Reject(
                    SabiErrorCode::NotFound,
                    "LlmGateway child session is not registered",
                );
            }
        };
        if let SelectorBytes::Present(expected) = principal
            && *child.recipient.principal.as_bytes() != expected
        {
            return PreparedChild::Reject(
                SabiErrorCode::NotFound,
                "LlmGateway child session is not registered",
            );
        }
        let cross_domain = caller.principal != child.recipient.principal
            || caller.application != child.recipient.application;
        let edge_present = self.delegations.lock().is_ok_and(|edges| {
            edges.contains(&(
                caller_key(caller.principal, caller.application),
                runtime_key(child.recipient),
            ))
        });
        let delegated = cross_domain
            && edge_present
            && self.authorizer.llm_delegation_available(
                caller.principal,
                presented,
                parent_namespace,
                now_wall_ms,
            );
        PreparedChild::Ready(ChildSessionBinding { delegated, ..child })
    }

    fn remember_child(&self, selected: &ChildSessionBinding, binding: ChildBudgetBinding) {
        let Some(recipient) = binding.account.recipient() else {
            return;
        };
        if recipient != selected.recipient {
            return;
        }
        if let Ok(mut accounts) = self.child_accounts.lock() {
            accounts.insert(
                runtime_key(recipient),
                LlmAccountRoute {
                    namespace: binding.account.namespace(),
                    account: binding.account,
                },
            );
        }
    }
}

fn correlation(request: &Envelope) -> Vec<u8> {
    match request.common_context.as_ref() {
        Some(envelope::CommonContext::RequestContext(context))
            if context.correlation_id.len() == REQUEST_ID_BYTES =>
        {
            context.correlation_id.clone()
        }
        _ if request.request_id.len() == REQUEST_ID_BYTES => request.request_id.clone(),
        _ => vec![0; REQUEST_ID_BYTES],
    }
}

fn failure(request: &Envelope, code: SabiErrorCode, message: impl Into<String>) -> Envelope {
    let mut response = request.clone();
    response.payload.clear();
    response.common_context = Some(envelope::CommonContext::ResponseContext(
        SabiResponseContext {
            correlation_id: correlation(request),
            operation: None,
            receipts: Vec::new(),
            failure: Some(SabiFailure {
                code: code.into(),
                retry: RetryDirective::DoNotRetry.into(),
                safe_message: message.into(),
            }),
        },
    ));
    response
}

/// Live adapter for one `llm_gateway` exchange.
pub struct LlmGatewayControl<'a> {
    plane: Option<&'a LlmGatewayControlPlane>,
    session: &'a ServiceSession,
    now_monotonic_ns: u64,
    now_wall_ms: i64,
}

impl<'a> LlmGatewayControl<'a> {
    #[must_use]
    pub const fn new(
        plane: Option<&'a LlmGatewayControlPlane>,
        session: &'a ServiceSession,
        now_monotonic_ns: u64,
        now_wall_ms: i64,
    ) -> Self {
        Self {
            plane,
            session,
            now_monotonic_ns,
            now_wall_ms,
        }
    }

    /// Dispatches one gateway envelope.
    ///
    /// An attenuate request whose child selector is unbound, malformed, or
    /// ambiguous never reaches the gateway, so no child account is invented.
    pub async fn handle_for_ipc(&self, request: &Envelope) -> Envelope {
        let Some(plane) = self.plane else {
            return failure(
                request,
                SabiErrorCode::NotSupported,
                "LlmGateway service is not configured",
            );
        };
        let Ok((call, pins, caller)) = call_binding_for_request(self.session, request) else {
            return failure(
                request,
                SabiErrorCode::Rights,
                "LlmGateway session capability binding denied",
            );
        };
        let _pins = pins;
        let route = match plane.ensure_root_account(caller) {
            Ok(Some(route)) => route,
            Ok(None) => {
                return failure(
                    request,
                    SabiErrorCode::Rights,
                    "LlmGateway caller has no provisioned account",
                );
            }
            Err(message) => return failure(request, SabiErrorCode::Rights, message),
        };
        let child = if request.method == "attenuate_budget" {
            let Ok(decoded) = nlos_schema::decode_attenuate_budget_request(&request.payload) else {
                return failure(
                    request,
                    SabiErrorCode::InvalidArgument,
                    "invalid LlmGateway attenuate request",
                );
            };
            match plane.resolve_child(
                &decoded,
                caller,
                route.namespace,
                &call.capabilities,
                service_time(self.now_monotonic_ns, self.now_wall_ms).wall_ms,
            ) {
                PreparedChild::Ready(binding) => Some(binding),
                PreparedChild::Reject(code, message) => return failure(request, code, message),
            }
        } else {
            None
        };
        self.dispatch(plane, request, &call, &route, child.as_ref())
            .await
    }

    async fn dispatch(
        &self,
        plane: &LlmGatewayControlPlane,
        request: &Envelope,
        call: &nlos_capability::service_call::CallBinding,
        route: &LlmAccountRoute,
        child: Option<&ChildSessionBinding>,
    ) -> Envelope {
        let slots = match request.common_context.as_ref() {
            Some(envelope::CommonContext::RequestContext(context)) => context
                .capability_handles
                .iter()
                .map(|handle| handle.slot)
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        let Ok(frame) = encode_sabi_envelope(request) else {
            return failure(
                request,
                SabiErrorCode::InvalidArgument,
                "invalid LlmGateway envelope",
            );
        };
        let Ok(reply) = plane
            .gateway
            .handle_wire(&frame, call, &slots, &route.account, child)
            .await
        else {
            return failure(
                request,
                SabiErrorCode::InvalidArgument,
                "uncorrelatable LlmGateway request",
            );
        };
        if let (Some(child_binding), Some(selected)) = (reply.child, child) {
            plane.remember_child(selected, child_binding);
        }
        match decode_sabi_envelope(&reply.frame) {
            Ok(frame) => frame.envelope().clone(),
            Err(_) => failure(
                request,
                SabiErrorCode::Durability,
                "LlmGateway produced an invalid response frame",
            ),
        }
    }
}

pub const SERVICE_NAME_CONST: &str = SERVICE_NAME;

fn root_provision_failure(error: GatewayError) -> &'static str {
    match error {
        GatewayError::Conflict => "LlmGateway root provision conflicted with an existing account",
        GatewayError::Quota => "LlmGateway root provision exceeded the account quota",
        GatewayError::Authorization(_) => "LlmGateway root provision was denied",
        GatewayError::Durability | GatewayError::WriterBusy => {
            "LlmGateway root provision could not be stored"
        }
        GatewayError::InvalidConfiguration | GatewayError::Arithmetic => {
            "LlmGateway root provision rejected the host limits"
        }
        _ => "LlmGateway root provision failed",
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use nlos_capability::service_call::{
        AuthorizationError, PolicyGrant, ServiceAuthorizationBinding, ServiceAuthorizer,
        ServiceTime,
    };
    use nlos_capability::{CapabilityAuthority, CapabilityHandle};
    use nlos_driver_llm_http::llm_gateway::{
        Gateway, GatewayConfig, GatewayLimits, PriceRegistry, RootAccountBinding,
    };
    use nlos_driver_llm_http::{
        DirectKeyPoolConfig, DirectKeyPoolScheduler, DirectKeySlotConfig, KeySelectionStrategy,
        LlmEnforcementShim, SecretCredential,
    };
    use nlos_schema::sabi::v1::{
        AttenuateBudgetRequest, CallerIdentity, CapabilityHandle as WireCapabilityHandle, Envelope,
        LlmUsageWire, SabiRequestContext, SchemaIdentity, envelope,
    };
    use nlos_schema::{
        SABI_ENVELOPE_SCHEMA, encode_attenuate_budget_request, llm_gateway_schema_identity,
    };
    use nlos_types::{
        ApplicationId, CapabilityId, Generation, NamespaceId, PrincipalId, ProcessId, SessionId,
    };

    use super::{
        ChildSessionBinding, LlmGatewayControl, LlmGatewayControlPlane, RuntimeCaller,
        derive_stable_child_identity,
    };
    use crate::service_auth::{AuthorityServiceAuthorizer, ServiceSession};

    struct Policy(AtomicBool);
    impl ServiceAuthorizer for Policy {
        fn authorize(
            &self,
            input: &ServiceAuthorizationBinding,
            _: ServiceTime,
        ) -> Result<PolicyGrant, AuthorizationError> {
            if !self.0.load(Ordering::SeqCst) {
                return Err(AuthorizationError::Denied);
            }
            Ok(PolicyGrant {
                binding: input.clone(),
                capability: input.call.capabilities[0],
                valid_from_ms: 1,
                valid_until_ms: 95_000,
            })
        }
    }

    fn budget(amount: u64) -> LlmUsageWire {
        LlmUsageWire {
            api_calls: amount,
            prompt_tokens: amount,
            completion_tokens: amount,
            total_tokens: amount,
            cost_microcredits: amount,
        }
    }

    fn gateway_config(
        clock_ms: &AtomicU64,
        policy: std::sync::Arc<dyn ServiceAuthorizer>,
    ) -> GatewayConfig {
        let slots = vec![DirectKeySlotConfig::new(
            "synthetic-slot",
            "test",
            SecretCredential::new("synthetic-credential"),
        )];
        let pool = DirectKeyPoolScheduler::new(DirectKeyPoolConfig::new(
            "http://127.0.0.1:9/v1",
            KeySelectionStrategy::RoundRobin,
            slots,
        ))
        .expect("synthetic key pool");
        GatewayConfig {
            shim: LlmEnforcementShim::from_direct_pool(
                std::sync::Arc::new(pool),
                "unit-model",
                "unit-model",
                Vec::new(),
            ),
            prices: PriceRegistry::default(),
            limits: GatewayLimits::default(),
            authorizer: Some(policy),
            time: std::sync::Arc::new({
                let clock_ms = AtomicU64::new(clock_ms.load(Ordering::SeqCst));
                move || {
                    Ok(ServiceTime {
                        wall_ms: clock_ms.load(Ordering::SeqCst),
                        monotonic_ns: 100,
                    })
                }
            }),
        }
    }

    fn failure_of(envelope: &Envelope) -> Option<(i32, String)> {
        match envelope.common_context.as_ref() {
            Some(envelope::CommonContext::ResponseContext(context)) => context
                .failure
                .as_ref()
                .map(|failure| (failure.code, failure.safe_message.clone())),
            _ => None,
        }
    }

    fn parent_caller() -> RuntimeCaller {
        RuntimeCaller {
            principal: PrincipalId::from_bytes([1; 16]),
            application: ApplicationId::from_bytes([2; 16]),
            process: ProcessId::from_bytes([3; 16]),
            process_generation: Generation::INITIAL,
            session: SessionId::from_bytes([9; 16]),
        }
    }

    fn child_recipient(
        principal: [u8; 16],
        application: [u8; 16],
        session: [u8; 16],
    ) -> RuntimeCaller {
        RuntimeCaller {
            principal: PrincipalId::from_bytes(principal),
            application: ApplicationId::from_bytes(application),
            process: ProcessId::from_bytes([4; 16]),
            process_generation: Generation::INITIAL,
            session: SessionId::from_bytes(session),
        }
    }

    fn attenuate_envelope(
        caller: RuntimeCaller,
        child_process: &[u8],
        child_session: &[u8],
        child_principal: &[u8],
        idempotency: [u8; 16],
    ) -> Envelope {
        let payload = encode_attenuate_budget_request(&AttenuateBudgetRequest {
            schema: Some(llm_gateway_schema_identity()),
            child_limit: Some(budget(10)),
            valid_until_ms: 50_000,
            child_process_id: child_process.to_vec(),
            child_session_id: child_session.to_vec(),
            child_principal_id: child_principal.to_vec(),
        })
        .expect("attenuate payload");
        Envelope {
            schema: Some(SchemaIdentity {
                name: SABI_ENVELOPE_SCHEMA.to_owned(),
                major: 1,
                minor: 1,
                critical_extension_ids: Vec::new(),
                non_critical_extension_ids: Vec::new(),
            }),
            request_id: vec![0x11; 16],
            service: "llm_gateway".to_owned(),
            method: "attenuate_budget".to_owned(),
            common_context: Some(envelope::CommonContext::RequestContext(
                SabiRequestContext {
                    caller: Some(CallerIdentity {
                        principal_id: caller.principal.as_bytes().to_vec(),
                        application_id: caller.application.as_bytes().to_vec(),
                        process_id: caller.process.as_bytes().to_vec(),
                        process_generation: caller.process_generation.get(),
                    }),
                    activity_context: Vec::new(),
                    task_execution_binding: None,
                    correlation_id: vec![0x22; 16],
                    idempotency_key: idempotency.to_vec(),
                    deadline_monotonic_ns: 0,
                    capability_handles: vec![WireCapabilityHandle {
                        slot: 1,
                        generation: 1,
                    }],
                    reservation_handle: None,
                    proposal_or_input_digest_sha256: Vec::new(),
                },
            )),
            payload,
        }
    }

    fn session_for(caller: RuntimeCaller) -> ServiceSession {
        let mut registrations = std::collections::BTreeMap::new();
        registrations.insert(
            1,
            CapabilityHandle {
                capability_id: CapabilityId::from_bytes([5; 16]),
                generation: Generation::new(NonZeroU64::new(1).expect("generation")),
            },
        );
        let session = ServiceSession::new(caller.principal, caller.session, &registrations);
        let _ = session.runtime_caller(
            caller.application,
            caller.process,
            caller.process_generation,
        );
        session
    }

    struct TempDir(std::path::PathBuf);
    impl TempDir {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "nlos-llm-route-{label}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            ));
            std::fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    #[allow(clippy::too_many_lines)]
    async fn same_domain_child_route_survives_restart_without_root_lookup() {
        let root = TempDir::new("same");
        let gateway_dir = root.0.join("gateway");
        let capability_dir = root.0.join("capability");
        std::fs::create_dir_all(&gateway_dir).expect("gateway dir");
        std::fs::create_dir_all(&capability_dir).expect("capability dir");
        let clock = AtomicU64::new(10_000);
        let policy = std::sync::Arc::new(Policy(AtomicBool::new(true)));
        let gateway = Gateway::initialize(&gateway_dir, gateway_config(&clock, policy.clone()))
            .expect("initialize gateway");
        let parent = parent_caller();
        let root_account = gateway
            .provision_root(
                RootAccountBinding {
                    principal: parent.principal,
                    application: parent.application,
                    namespace: NamespaceId::from_bytes([6; 16]),
                    authorization_domain: [7; 16],
                    generation: Generation::INITIAL,
                    valid_until_ms: 100_000,
                },
                budget(1_000),
            )
            .expect("provision root");
        let authority = std::sync::Arc::new(
            CapabilityAuthority::open(&capability_dir).expect("capability authority"),
        );
        let plane = LlmGatewayControlPlane::new(
            gateway,
            std::sync::Arc::new(AuthorityServiceAuthorizer::new(authority)),
        );
        assert_eq!(
            plane.route_for(parent).expect("recovered root").namespace,
            NamespaceId::from_bytes([6; 16])
        );
        assert_eq!(
            plane.route_for(parent).expect("root").account.account_id(),
            root_account.account_id()
        );
        let child = child_recipient([1; 16], [2; 16], [8; 16]);
        plane.register_child_session(ChildSessionBinding {
            recipient: child,
            stable_identity: [0; 16],
            delegated: true,
        });
        let registered = plane
            .child_sessions
            .lock()
            .expect("child sessions")
            .get(&(child.process, child.session))
            .copied()
            .expect("registered child");
        assert_eq!(
            registered.stable_identity,
            derive_stable_child_identity(&child)
        );
        assert!(!registered.delegated);
        let session = session_for(parent);
        let response = LlmGatewayControl::new(Some(&plane), &session, 100, 10_000)
            .handle_for_ipc(&attenuate_envelope(
                parent,
                child.process.as_bytes(),
                child.session.as_bytes(),
                &[],
                [0x41; 16],
            ))
            .await;
        assert!(
            failure_of(&response).is_none(),
            "same-domain attenuate failed: {:?}",
            failure_of(&response)
        );
        let child_route = plane.route_for(child).expect("child route");
        assert_eq!(child_route.namespace, NamespaceId::from_bytes([6; 16]));
        plane.root_accounts.lock().expect("roots").clear();
        assert_eq!(
            plane
                .route_for(child)
                .expect("child without root")
                .namespace,
            NamespaceId::from_bytes([6; 16])
        );
        drop(plane);
        let gateway = Gateway::open(&gateway_dir, gateway_config(&clock, policy)).expect("reopen");
        let authority = std::sync::Arc::new(
            CapabilityAuthority::open(&capability_dir).expect("reopen capability"),
        );
        let recovered = LlmGatewayControlPlane::new(
            gateway,
            std::sync::Arc::new(AuthorityServiceAuthorizer::new(authority)),
        );
        recovered
            .root_accounts
            .lock()
            .expect("recovered roots")
            .clear();
        assert_eq!(
            recovered
                .route_for(child)
                .expect("journal child route")
                .namespace,
            NamespaceId::from_bytes([6; 16])
        );
    }

    #[tokio::test]
    async fn unbound_and_cross_domain_attenuation_create_no_child_account() {
        let root = TempDir::new("deny");
        let gateway_dir = root.0.join("gateway");
        let capability_dir = root.0.join("capability");
        std::fs::create_dir_all(&gateway_dir).expect("gateway dir");
        std::fs::create_dir_all(&capability_dir).expect("capability dir");
        let clock = AtomicU64::new(10_000);
        let policy = std::sync::Arc::new(Policy(AtomicBool::new(true)));
        let gateway = Gateway::initialize(&gateway_dir, gateway_config(&clock, policy))
            .expect("initialize gateway");
        let parent = parent_caller();
        gateway
            .provision_root(
                RootAccountBinding {
                    principal: parent.principal,
                    application: parent.application,
                    namespace: NamespaceId::from_bytes([6; 16]),
                    authorization_domain: [7; 16],
                    generation: Generation::INITIAL,
                    valid_until_ms: 100_000,
                },
                budget(1_000),
            )
            .expect("provision root");
        let authority = std::sync::Arc::new(
            CapabilityAuthority::open(&capability_dir).expect("capability authority"),
        );
        let plane = LlmGatewayControlPlane::new(
            gateway,
            std::sync::Arc::new(AuthorityServiceAuthorizer::new(authority)),
        );
        let before = plane.gateway().journal_accounts().expect("journal");
        let session = session_for(parent);
        let unbound = LlmGatewayControl::new(Some(&plane), &session, 100, 10_000)
            .handle_for_ipc(&attenuate_envelope(parent, &[], &[], &[], [0x42; 16]))
            .await;
        let unbound_failure = failure_of(&unbound).expect("unbound failure");
        assert_eq!(
            unbound_failure.0,
            i32::from(nlos_schema::sabi::v1::SabiErrorCode::NotFound)
        );
        assert_eq!(
            plane.gateway().journal_accounts().expect("journal").len(),
            before.len()
        );

        let foreign = child_recipient([9; 16], [8; 16], [7; 16]);
        plane.register_child_session(ChildSessionBinding {
            recipient: foreign,
            stable_identity: [1; 16],
            delegated: true,
        });
        let denied = LlmGatewayControl::new(Some(&plane), &session, 100, 10_000)
            .handle_for_ipc(&attenuate_envelope(
                parent,
                foreign.process.as_bytes(),
                foreign.session.as_bytes(),
                foreign.principal.as_bytes(),
                [0x43; 16],
            ))
            .await;
        let denied_failure = failure_of(&denied).expect("cross-domain failure");
        assert_eq!(
            denied_failure.0,
            i32::from(nlos_schema::sabi::v1::SabiErrorCode::Rights)
        );
        assert!(plane.route_for(foreign).is_none());
        assert_eq!(
            plane
                .gateway()
                .journal_accounts()
                .expect("journal")
                .iter()
                .filter(|account| account.recipient().is_some())
                .count(),
            0
        );
    }
}
