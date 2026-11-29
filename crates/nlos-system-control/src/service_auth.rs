//! ADR-0028 decision 1A service authorization for the three v1.1 services.
//!
//! The authorizer deliberately reuses the immutable four semantic rights bits
//! and isolates service use by a non-empty, domain-separated `purpose_digest`.
//! A purpose-unbound capability is never accepted here. Wire capability slots
//! are session-local indices only; this module owns their dereference to real
//! authority capability IDs and never interprets the integer as an ID.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use nlos_capability::service_call::{
    AuthorizationError, PolicyGrant, ServiceAuthorizationBinding, ServiceAuthorizer, ServiceMethod,
};
use nlos_capability::service_call::{CallBinding, RuntimeCaller, ServiceTime};
use nlos_capability::{CapabilityAuthority, CapabilityHandle, CapabilityRights, CapabilityTarget};
use nlos_schema::sabi::v1::{Envelope, envelope};
use nlos_types::{
    ApplicationId, Generation, IdempotencyKey, NamespaceId, PrincipalId, ProcessId, SessionId,
};

/// SHA-256("nlos/service-purpose/v1/llm_gateway").
pub const PURPOSE_SERVICE_LLM_GATEWAY: [u8; 32] = [
    0xf5, 0xec, 0x9f, 0xbd, 0xe2, 0xe9, 0x46, 0x4a, 0xee, 0x21, 0x4b, 0x29, 0xd0, 0x9a, 0x97, 0x16,
    0xb8, 0x3d, 0xa6, 0xdf, 0xd7, 0xdb, 0xee, 0x06, 0xcb, 0x9b, 0xcb, 0x77, 0xc4, 0x8b, 0x33, 0xaf,
];
/// SHA-256("nlos/service-purpose/v1/tool_sandbox").
pub const PURPOSE_SERVICE_TOOL_SANDBOX: [u8; 32] = [
    0x02, 0xe2, 0x38, 0x22, 0xdb, 0x6b, 0xb4, 0x7b, 0xe5, 0x49, 0x88, 0x69, 0x6f, 0xaa, 0xd8, 0x10,
    0x47, 0xe0, 0x30, 0xff, 0x77, 0xe7, 0xcb, 0x0c, 0xfe, 0x33, 0xcf, 0xfa, 0x53, 0x88, 0xcd, 0xd1,
];
/// SHA-256("nlos/service-purpose/v1/blob_reference").
pub const PURPOSE_SERVICE_BLOB_REFERENCE: [u8; 32] = [
    0x73, 0x95, 0x96, 0x83, 0xe2, 0x5d, 0xbe, 0x23, 0x34, 0x40, 0x37, 0x8f, 0x35, 0x57, 0xff, 0x4b,
    0x59, 0x49, 0x02, 0x77, 0xa4, 0x53, 0x3d, 0x61, 0xe7, 0x3c, 0xa3, 0x34, 0x83, 0x6d, 0xe2, 0x99,
];

/// Maximum number of session-local capability slots (ADR-0028 / W82-B contract).
pub const MAX_SERVICE_CAPABILITY_SLOTS: usize = 64;

/// Host-assigned session slot for a delegated `llm_gateway` capability.
/// Slot integers are indexes. They are never capability ids.
pub const SERVICE_CAPABILITY_SLOT_LLM_GATEWAY: u64 = 1;
/// Host-assigned session slot for a delegated `tool_sandbox` capability.
pub const SERVICE_CAPABILITY_SLOT_TOOL_SANDBOX: u64 = 2;
/// Host-assigned session slot for a delegated `blob_reference` capability.
pub const SERVICE_CAPABILITY_SLOT_BLOB_REFERENCE: u64 = 3;

/// Fixed service-purpose digest required by each service method.
#[must_use]
pub const fn service_purpose_digest(method: ServiceMethod) -> [u8; 32] {
    match method {
        ServiceMethod::LlmChat
        | ServiceMethod::QueryBudget
        | ServiceMethod::AttenuateBudget
        | ServiceMethod::RecordExternalUsage => PURPOSE_SERVICE_LLM_GATEWAY,
        ServiceMethod::ListTools
        | ServiceMethod::InvokeTool
        | ServiceMethod::QueryToolOperation
        | ServiceMethod::CancelToolOperation => PURPOSE_SERVICE_TOOL_SANDBOX,
        ServiceMethod::MintReference
        | ServiceMethod::ReadReference
        | ServiceMethod::ReleaseReference => PURPOSE_SERVICE_BLOB_REFERENCE,
    }
}

/// Minimum existing four-bit rights mask for a service method. Cross-recipient
/// attenuation additionally needs `DELEGATE`; the daemon marks a child binding
/// delegated only after independently proving that the presented capability
/// carries that bit, because the method action itself does not expose the
/// recipient to this policy interface.
#[must_use]
pub const fn required_service_rights(method: ServiceMethod) -> CapabilityRights {
    match method {
        ServiceMethod::QueryBudget
        | ServiceMethod::ListTools
        | ServiceMethod::QueryToolOperation
        | ServiceMethod::ReadReference => CapabilityRights::SEMANTIC_ADJUDICATE,
        ServiceMethod::LlmChat
        | ServiceMethod::AttenuateBudget
        | ServiceMethod::RecordExternalUsage
        | ServiceMethod::InvokeTool
        | ServiceMethod::MintReference => CapabilityRights::SEMANTIC_APPEND,
        ServiceMethod::ReleaseReference | ServiceMethod::CancelToolOperation => {
            CapabilityRights::SEMANTIC_RETRACT
        }
    }
}

/// The namespace-prefix rule used by `nlos-capability` (kept crate-private
/// there). The zero-padded root matches every namespace.
#[must_use]
pub fn namespace_is_within(child: NamespaceId, ancestor: NamespaceId) -> bool {
    let child = child.as_bytes();
    let ancestor = ancestor.as_bytes();
    let mut len = ancestor.len();
    while len > 0 && ancestor[len - 1] == 0 {
        len -= 1;
    }
    child[..len] == ancestor[..len]
}

fn target_scope_matches(
    method: ServiceMethod,
    action: NamespaceId,
    granted: CapabilityTarget,
) -> bool {
    let CapabilityTarget::Namespace(granted) = granted else {
        return false;
    };
    match method {
        // The Blob ledger performs exact namespace equality again in its own
        // transaction; the authorizer must not widen that rule through the
        // generic namespace-prefix relation.
        ServiceMethod::MintReference
        | ServiceMethod::ReadReference
        | ServiceMethod::ReleaseReference => action == granted,
        _ => namespace_is_within(action, granted),
    }
}

/// SQLite-backed policy decision point for the three v1.1 services.
pub struct AuthorityServiceAuthorizer {
    authority: Arc<CapabilityAuthority>,
}

impl AuthorityServiceAuthorizer {
    #[must_use]
    pub const fn new(authority: Arc<CapabilityAuthority>) -> Self {
        Self { authority }
    }

    /// Returns true when one currently active presented capability has both
    /// the write and delegate bits in the LLM service purpose domain. The
    /// daemon uses this only to set `ChildSessionBinding.delegated`; the
    /// service still performs its own independent authorization afterwards.
    #[must_use]
    pub fn llm_delegation_available(
        &self,
        holder: PrincipalId,
        handles: &[CapabilityHandle],
        namespace: NamespaceId,
        at_ms: u64,
    ) -> bool {
        handles.iter().copied().any(|handle| {
            let Ok(record) = self.authority.inspect_active(handle, at_ms) else {
                return false;
            };
            let required = CapabilityRights::SEMANTIC_APPEND.union(CapabilityRights::DELEGATE);
            record.holder == holder
                && record.purpose_digest == Some(PURPOSE_SERVICE_LLM_GATEWAY)
                && record.call_limit.is_none()
                && record.rights.contains(required)
                && target_scope_matches(ServiceMethod::AttenuateBudget, namespace, record.target)
        })
    }
}

impl ServiceAuthorizer for AuthorityServiceAuthorizer {
    fn authorize(
        &self,
        binding: &ServiceAuthorizationBinding,
        now: nlos_capability::service_call::ServiceTime,
    ) -> Result<PolicyGrant, AuthorizationError> {
        let required_purpose = service_purpose_digest(binding.action.method);
        let required_rights = required_service_rights(binding.action.method);
        for capability in &binding.call.capabilities {
            let Ok(record) = self.authority.inspect_active(*capability, now.wall_ms) else {
                continue;
            };
            if record.holder != binding.call.caller.principal
                || record.purpose_digest != Some(required_purpose)
                || record.call_limit.is_some()
                || !record.rights.contains(required_rights)
                || !target_scope_matches(
                    binding.action.method,
                    binding.action.target.namespace,
                    record.target,
                )
            {
                continue;
            }
            return Ok(PolicyGrant {
                binding: binding.clone(),
                capability: *capability,
                valid_from_ms: record.valid_from_ms,
                valid_until_ms: record.valid_until_ms,
            });
        }
        Err(AuthorizationError::Denied)
    }
}

#[derive(Clone, Copy, Debug)]
struct SlotEntry {
    handle: CapabilityHandle,
    last_touch: u64,
    pins: usize,
}

/// RAII pin for one resolved slot. Eviction never removes an in-use entry;
/// dropping the pin only releases the session-local exclusion.
pub struct SlotPin<'a> {
    slots: &'a Mutex<SessionCapabilitySlots>,
    slot: u64,
}

impl Drop for SlotPin<'_> {
    fn drop(&mut self) {
        if let Ok(mut slots) = self.slots.lock()
            && let Some(entry) = slots.entries.get_mut(&self.slot)
        {
            entry.pins = entry.pins.saturating_sub(1);
        }
    }
}

/// Namespaces of presented capabilities that already satisfy this method's
/// purpose, rights, holder, and unlimited-call rules. Tool registration
/// routing uses the result; it does not authorize the call by itself.
#[must_use]
pub fn presented_namespace_targets(
    authority: &CapabilityAuthority,
    holder: PrincipalId,
    handles: &[CapabilityHandle],
    method: ServiceMethod,
    at_ms: u64,
) -> Vec<NamespaceId> {
    let required_purpose = service_purpose_digest(method);
    let required_rights = required_service_rights(method);
    let mut namespaces = Vec::new();
    for handle in handles {
        let Ok(record) = authority.inspect_active(*handle, at_ms) else {
            continue;
        };
        let CapabilityTarget::Namespace(namespace) = record.target else {
            continue;
        };
        if record.holder == holder
            && record.purpose_digest == Some(required_purpose)
            && record.call_limit.is_none()
            && record.rights.contains(required_rights)
        {
            namespaces.push(namespace);
        }
    }
    namespaces
}

/// Per-session bounded LRU slot table. It contains opaque handles copied from
/// host-managed registrations; a slot integer is never a capability identity.
pub struct SessionCapabilitySlots {
    entries: BTreeMap<u64, SlotEntry>,
    tick: u64,
}

impl Default for SessionCapabilitySlots {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionCapabilitySlots {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            tick: 0,
        }
    }

    /// Inserts one host-registered handle.
    ///
    /// # Errors
    ///
    /// Returns [`AuthorizationError::Denied`] for slot 0 or when the table
    /// cannot evict an unpinned entry.
    pub fn insert(
        &mut self,
        slot: u64,
        handle: CapabilityHandle,
    ) -> Result<(), AuthorizationError> {
        if slot == 0 {
            return Err(AuthorizationError::Denied);
        }
        if self.entries.contains_key(&slot) {
            self.tick = self.tick.saturating_add(1);
            self.entries.insert(
                slot,
                SlotEntry {
                    handle,
                    last_touch: self.tick,
                    pins: 0,
                },
            );
            return Ok(());
        }
        if self.entries.len() >= MAX_SERVICE_CAPABILITY_SLOTS {
            let victim = self
                .entries
                .iter()
                .filter(|(_, entry)| entry.pins == 0)
                .min_by_key(|(_, entry)| entry.last_touch)
                .map(|(slot, _)| *slot)
                .ok_or(AuthorizationError::TooManyCapabilities)?;
            self.entries.remove(&victim);
        }
        self.tick = self.tick.saturating_add(1);
        self.entries.insert(
            slot,
            SlotEntry {
                handle,
                last_touch: self.tick,
                pins: 0,
            },
        );
        Ok(())
    }

    fn resolve(&mut self, slot: u64, generation: Generation) -> Option<(CapabilityHandle, u64)> {
        self.tick = self.tick.saturating_add(1);
        let entry = self.entries.get_mut(&slot)?;
        if entry.handle.generation != generation {
            return None;
        }
        entry.pins = entry.pins.saturating_add(1);
        entry.last_touch = self.tick;
        Some((entry.handle, self.tick))
    }
}

fn lock_slots(
    slots: &Mutex<SessionCapabilitySlots>,
) -> Result<MutexGuard<'_, SessionCapabilitySlots>, AuthorizationError> {
    slots.lock().map_err(|_| AuthorizationError::Denied)
}

/// Trusted runtime state for one persistent IPC session. Application/process
/// IDs are pinned at first use inside this daemon-assigned session; principal
/// identity comes only from the authenticated handshake on the authenticated
/// endpoint.
pub struct ServiceSession {
    principal: PrincipalId,
    application: Mutex<Option<ApplicationId>>,
    process: Mutex<Option<(ProcessId, Generation)>>,
    session: SessionId,
    slots: Mutex<SessionCapabilitySlots>,
}

impl ServiceSession {
    #[must_use]
    pub fn new(
        principal: PrincipalId,
        session: SessionId,
        registrations: &BTreeMap<u64, CapabilityHandle>,
    ) -> Self {
        let mut slots = SessionCapabilitySlots::new();
        for (&slot, &handle) in registrations {
            // Host registration assembly is bounded to the same 64-slot rule;
            // excess registrations are not silently imported.
            if slots.insert(slot, handle).is_err() {
                break;
            }
        }
        Self {
            principal,
            application: Mutex::new(None),
            process: Mutex::new(None),
            session,
            slots: Mutex::new(slots),
        }
    }

    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.principal
    }

    #[must_use]
    pub const fn session_id(&self) -> SessionId {
        self.session
    }

    /// Inserts one host-registered slot. The slot integer is an index, never
    /// a capability id. In-use pins are left untouched; the new handle replaces
    /// the previous registration at the same slot.
    ///
    /// # Errors
    ///
    /// Returns [`AuthorizationError::Denied`] for slot 0, a poisoned slot
    /// table, or a table that cannot evict an unpinned entry.
    pub fn register_slot(
        &self,
        slot: u64,
        handle: CapabilityHandle,
    ) -> Result<(), AuthorizationError> {
        lock_slots(&self.slots)?.insert(slot, handle)
    }

    /// Pins or verifies the session's application/process incarnation from the
    /// caller identity carried by the wire. The principal itself is never
    /// accepted from the wire and must match the handshake.
    ///
    /// # Errors
    ///
    /// Returns [`AuthorizationError::Denied`] when the incarnation contradicts
    /// the pinned session or a session lock is poisoned.
    pub fn runtime_caller(
        &self,
        application: ApplicationId,
        process: ProcessId,
        process_generation: Generation,
    ) -> Result<nlos_capability::service_call::RuntimeCaller, AuthorizationError> {
        let mut pinned_application = self
            .application
            .lock()
            .map_err(|_| AuthorizationError::Denied)?;
        let mut pinned_process = self
            .process
            .lock()
            .map_err(|_| AuthorizationError::Denied)?;
        match *pinned_application {
            Some(existing) if existing != application => return Err(AuthorizationError::Denied),
            None => *pinned_application = Some(application),
            _ => {}
        }
        match *pinned_process {
            Some((existing, generation))
                if existing != process || generation != process_generation =>
            {
                return Err(AuthorizationError::Denied);
            }
            None => *pinned_process = Some((process, process_generation)),
            _ => {}
        }
        Ok(nlos_capability::service_call::RuntimeCaller {
            principal: self.principal,
            application,
            process,
            process_generation,
            session: self.session,
        })
    }

    /// Resolves the exact wire slot sequence to authority handles. Unknown
    /// slots and stale generations are indistinguishably denied; duplicates
    /// are left to `authorize_call`'s typed duplicate check.
    ///
    /// # Errors
    ///
    /// Returns [`AuthorizationError`] when the slot list is too long, a slot
    /// is unknown or stale, or the slot table lock is poisoned.
    pub fn resolve_wire_handles(
        &self,
        wire: &[nlos_schema::sabi::v1::CapabilityHandle],
    ) -> Result<(Vec<CapabilityHandle>, Vec<SlotPin<'_>>), AuthorizationError> {
        if wire.len() > MAX_SERVICE_CAPABILITY_SLOTS {
            return Err(AuthorizationError::TooManyCapabilities);
        }
        let mut handles = Vec::with_capacity(wire.len());
        let mut pins = Vec::with_capacity(wire.len());
        for handle in wire {
            let generation = Generation::new(
                std::num::NonZeroU64::new(handle.generation).ok_or(AuthorizationError::Denied)?,
            );
            let resolved = {
                let mut slots = lock_slots(&self.slots)?;
                slots.resolve(handle.slot, generation)
            };
            let Some((capability, _)) = resolved else {
                return Err(AuthorizationError::Denied);
            };
            pins.push(SlotPin {
                slots: &self.slots,
                slot: handle.slot,
            });
            handles.push(capability);
        }
        Ok((handles, pins))
    }
}

fn id16(bytes: &[u8]) -> Option<[u8; 16]> {
    bytes.try_into().ok()
}

/// Builds the trusted service call binding for one wire envelope. The wire
/// caller is used only as the session-pinned application/process incarnation;
/// the security principal is the authenticated handshake principal.
///
/// # Errors
///
/// Returns [`AuthorizationError`] when the envelope has no request context,
/// the caller does not match the session, or a presented slot cannot be
/// resolved.
pub fn call_binding_for_request<'a>(
    session: &'a ServiceSession,
    envelope: &Envelope,
) -> Result<(CallBinding, Vec<SlotPin<'a>>, RuntimeCaller), AuthorizationError> {
    let Some(envelope::CommonContext::RequestContext(context)) = envelope.common_context.as_ref()
    else {
        return Err(AuthorizationError::Denied);
    };
    let caller = context.caller.as_ref().ok_or(AuthorizationError::Denied)?;
    if caller.principal_id.as_slice() != session.principal().as_bytes() {
        return Err(AuthorizationError::Denied);
    }
    let application =
        ApplicationId::from_bytes(id16(&caller.application_id).ok_or(AuthorizationError::Denied)?);
    let process =
        ProcessId::from_bytes(id16(&caller.process_id).ok_or(AuthorizationError::Denied)?);
    let process_generation = Generation::new(
        std::num::NonZeroU64::new(caller.process_generation).ok_or(AuthorizationError::Denied)?,
    );
    let runtime = session.runtime_caller(application, process, process_generation)?;
    let (capabilities, pins) = session.resolve_wire_handles(&context.capability_handles)?;
    let idempotency_key = if context.idempotency_key.is_empty() {
        None
    } else {
        Some(IdempotencyKey::from_bytes(
            id16(&context.idempotency_key).ok_or(AuthorizationError::Denied)?,
        ))
    };
    let deadline_monotonic_ns =
        (context.deadline_monotonic_ns != 0).then_some(context.deadline_monotonic_ns);
    Ok((
        CallBinding {
            caller: runtime,
            idempotency_key,
            deadline_monotonic_ns,
            capabilities,
        },
        pins,
        runtime,
    ))
}

/// Host-managed registrations copied into every new session for one principal.
/// This registry is configuration/state owned by the daemon embedding, never
/// wire mutable state.
pub type ServiceCapabilityRegistrations = BTreeMap<u64, CapabilityHandle>;

/// Current trusted daemon time for service libraries.
#[must_use]
pub fn service_time(now_monotonic_ns: u64, now_wall_ms: i64) -> ServiceTime {
    ServiceTime {
        wall_ms: u64::try_from(now_wall_ms).unwrap_or(0),
        monotonic_ns: now_monotonic_ns,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PURPOSE_SERVICE_BLOB_REFERENCE, PURPOSE_SERVICE_LLM_GATEWAY, PURPOSE_SERVICE_TOOL_SANDBOX,
    };
    use sha2::{Digest, Sha256};

    fn domain_digest(label: &str) -> [u8; 32] {
        Sha256::digest(label.as_bytes()).into()
    }

    #[test]
    fn purpose_digests_match_domain_strings() {
        assert_eq!(
            PURPOSE_SERVICE_LLM_GATEWAY,
            domain_digest("nlos/service-purpose/v1/llm_gateway")
        );
        assert_eq!(
            PURPOSE_SERVICE_TOOL_SANDBOX,
            domain_digest("nlos/service-purpose/v1/tool_sandbox")
        );
        assert_eq!(
            PURPOSE_SERVICE_BLOB_REFERENCE,
            domain_digest("nlos/service-purpose/v1/blob_reference")
        );
    }
}
