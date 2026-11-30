//! Daemon-mounted `tool_sandbox` channel (ADR-0028 decision 4).
//!
//! The wasm sandbox library is unchanged. The daemon injects the host binary,
//! the static registration manifest, the clock, the capability authorizer,
//! the operation journal, and the service limits. Production never searches
//! `PATH` or the daemon executable's directory for a wasm host: an explicit
//! host path is required, and a missing mount fails closed.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nlos_capability::CapabilityAuthority;
use nlos_capability::service_call::{AuthorizationError, CallBinding, ServiceMethod};
use nlos_schema::sabi::v1::{
    Envelope, OperationLifecycleState, OperationReference, OperationStatus, ReceiptReference,
    RetryDirective, SabiErrorCode, SabiFailure, SabiResponseContext, envelope,
};
use nlos_schema::{
    REQUEST_ID_BYTES, decode_cancel_operation_request, decode_query_operation_request,
    encode_operation_status, operation_control_schema_identity,
};
use nlos_types::{Generation, NamespaceId, OperationId};
use nlos_wasm_sandbox::profile::SandboxProfile;
use nlos_wasm_sandbox::tool_operation_store::{
    JournalToolOperationStore, ToolJournalLimits, ToolOperation, ToolOperationHandle,
    ToolOperationState,
};
use nlos_wasm_sandbox::tool_service::{
    LIST_TOOLS, SERVICE_NAME, ToolRegistration, ToolSandboxService, ToolServiceClock,
    ToolServiceError, ToolServiceLimits,
};

use crate::auth::operation_control::ToolOperationBridge;
use crate::service_auth::{
    AuthorityServiceAuthorizer, ServiceSession, call_binding_for_request, namespace_is_within,
    presented_namespace_targets, service_time,
};

/// Static registration metadata used to route a call. The wasm path is never
/// taken from the wire.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ToolRoute {
    /// Host-assigned registration id.
    pub id: [u8; 16],
    /// Namespace the registration serves.
    pub namespace: NamespaceId,
}

/// Why a wasm host or registry manifest was rejected.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolMountError(String);

impl std::fmt::Display for ToolMountError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl std::error::Error for ToolMountError {}

impl ToolMountError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

/// Checks that `host` is an explicit, absolute, regular file. Unix rejects a
/// symlink and any mode that is group- or world-writable. This function does
/// not search `PATH`.
///
/// # Errors
///
/// Returns [`ToolMountError`] when the path is relative, missing, not a
/// regular file, a symlink, or writable by group or other.
pub fn validate_wasm_host(host: &Path) -> Result<PathBuf, ToolMountError> {
    if !host.is_absolute() {
        return Err(ToolMountError::new(
            "wasm sandbox host must be an absolute path",
        ));
    }
    let listed = std::fs::symlink_metadata(host)
        .map_err(|_| ToolMountError::new("wasm sandbox host is not available"))?;
    if listed.file_type().is_symlink() {
        return Err(ToolMountError::new(
            "wasm sandbox host must not be a symlink",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if listed.permissions().mode() & 0o022 != 0 {
            return Err(ToolMountError::new(
                "wasm sandbox host must not be group- or world-writable",
            ));
        }
    }
    let canonical = host
        .canonicalize()
        .map_err(|_| ToolMountError::new("wasm sandbox host cannot be canonicalized"))?;
    if !canonical.is_file() {
        return Err(ToolMountError::new(
            "wasm sandbox host must be a regular file",
        ));
    }
    Ok(canonical)
}

/// Parses a static tool registry manifest.
///
/// Each registration is three records:
///
/// ```text
/// registration <32 hex id> <32 hex namespace> <generation>
/// artifact <absolute path>
/// tool <name> <entrypoint> <epoch ticks> <tick interval ms>
/// ```
///
/// Blank lines and `#` comments are ignored. Epoch ticks and the tick
/// interval must both be non-zero. The artifact path is not loaded here.
///
/// # Errors
///
/// Returns [`ToolMountError`] when a record is malformed, repeated, or incomplete.
#[allow(clippy::too_many_lines)]
pub fn parse_tool_registry_manifest(
    manifest: &str,
) -> Result<Vec<ToolRegistration>, ToolMountError> {
    let mut registrations = Vec::new();
    let mut current: Option<PartialRegistration> = None;
    for (index, raw) in manifest.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let keyword = parts.next().ok_or_else(|| {
            ToolMountError::new(format!("tool manifest line {} is empty", index + 1))
        })?;
        match keyword {
            "registration" => {
                if let Some(finished) = current.take() {
                    registrations.push(finished.finish()?);
                }
                let id = hex32(parts.next(), "registration id")?;
                let namespace = hex32(parts.next(), "registration namespace")?;
                let generation = positive_u64(parts.next(), "registration generation")?;
                if parts.next().is_some() {
                    return Err(ToolMountError::new(
                        "tool registration record has trailing fields",
                    ));
                }
                current = Some(PartialRegistration {
                    id,
                    namespace: NamespaceId::from_bytes(namespace),
                    generation: Generation::new(std::num::NonZeroU64::new(generation).ok_or_else(
                        || ToolMountError::new("tool registration generation must be non-zero"),
                    )?),
                    artifact: None,
                    tools: Vec::new(),
                });
            }
            "artifact" => {
                let path = parts
                    .next()
                    .ok_or_else(|| ToolMountError::new("tool artifact record is missing a path"))?;
                if parts.next().is_some() {
                    return Err(ToolMountError::new(
                        "tool artifact record has trailing fields",
                    ));
                }
                let path = PathBuf::from(path);
                if !path.is_absolute() {
                    return Err(ToolMountError::new("tool artifact path must be absolute"));
                }
                let registration = current.as_mut().ok_or_else(|| {
                    ToolMountError::new("tool artifact record has no registration")
                })?;
                if registration.artifact.is_some() {
                    return Err(ToolMountError::new(
                        "tool registration has more than one artifact",
                    ));
                }
                registration.artifact = Some(path);
            }
            "tool" => {
                let name = parts
                    .next()
                    .ok_or_else(|| ToolMountError::new("tool record is missing a name"))?;
                let entrypoint = parts
                    .next()
                    .ok_or_else(|| ToolMountError::new("tool record is missing an entrypoint"))?;
                let ticks = positive_u64(parts.next(), "epoch ticks")?;
                let interval = positive_u64(parts.next(), "tick interval")?;
                if parts.next().is_some() {
                    return Err(ToolMountError::new("tool record has trailing fields"));
                }
                if entrypoint == "__nlos_tool_catalog__" {
                    return Err(ToolMountError::new(
                        "tool entrypoint must not be the catalog entrypoint",
                    ));
                }
                let registration = current
                    .as_mut()
                    .ok_or_else(|| ToolMountError::new("tool record has no registration"))?;
                registration
                    .tools
                    .push(nlos_wasm_sandbox::tool_service::RegisteredTool {
                        name: name.to_owned(),
                        entrypoint: entrypoint.to_owned(),
                        profile: SandboxProfile::deny_all().with_epoch_deadline(ticks, interval),
                    });
            }
            _ => {
                return Err(ToolMountError::new(format!(
                    "unknown tool manifest keyword on line {}",
                    index + 1
                )));
            }
        }
    }
    if let Some(finished) = current.take() {
        registrations.push(finished.finish()?);
    }
    if registrations.is_empty() {
        return Err(ToolMountError::new(
            "tool registry manifest contains no registrations",
        ));
    }
    Ok(registrations)
}

struct PartialRegistration {
    id: [u8; 16],
    namespace: NamespaceId,
    generation: Generation,
    artifact: Option<PathBuf>,
    tools: Vec<nlos_wasm_sandbox::tool_service::RegisteredTool>,
}

impl PartialRegistration {
    fn finish(self) -> Result<ToolRegistration, ToolMountError> {
        let artifact = self
            .artifact
            .ok_or_else(|| ToolMountError::new("tool registration is missing an artifact"))?;
        if self.tools.is_empty() {
            return Err(ToolMountError::new("tool registration contains no tools"));
        }
        Ok(ToolRegistration {
            id: self.id,
            namespace: self.namespace,
            generation: self.generation,
            artifact,
            tools: self.tools,
        })
    }
}

fn hex32(token: Option<&str>, field: &str) -> Result<[u8; 16], ToolMountError> {
    let token = token.ok_or_else(|| ToolMountError::new(format!("missing {field}")))?;
    let bytes = token.as_bytes();
    if bytes.len() != 32 {
        return Err(ToolMountError::new(format!(
            "{field} must be 32 hex characters"
        )));
    }
    let mut decoded = [0_u8; 16];
    for (index, byte) in decoded.iter_mut().enumerate() {
        let high = hex_nibble(bytes[index * 2])?;
        let low = hex_nibble(bytes[index * 2 + 1])?;
        *byte = (high << 4) | low;
    }
    Ok(decoded)
}

fn hex_nibble(byte: u8) -> Result<u8, ToolMountError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(ToolMountError::new("tool manifest hex field is invalid")),
    }
}

fn positive_u64(token: Option<&str>, field: &str) -> Result<u64, ToolMountError> {
    let token = token.ok_or_else(|| ToolMountError::new(format!("missing {field}")))?;
    let value = token
        .parse::<u64>()
        .map_err(|_| ToolMountError::new(format!("{field} must be a positive integer")))?;
    if value == 0 {
        return Err(ToolMountError::new(format!("{field} must be non-zero")));
    }
    Ok(value)
}

/// Live tool sandbox, with the routing table kept beside the library service.
pub struct ToolSandboxControl {
    service: ToolSandboxService,
    routes: Vec<ToolRoute>,
    authority: Arc<CapabilityAuthority>,
}

impl ToolSandboxControl {
    /// Builds the service from an explicit host and a static manifest.
    ///
    /// # Errors
    ///
    /// Returns [`ToolMountError`] when the host, manifest, journal, or
    /// library registry is rejected. The library sources are not modified.
    pub fn open(
        host: &Path,
        manifest: &str,
        authority: Arc<CapabilityAuthority>,
        authorizer: Arc<AuthorityServiceAuthorizer>,
        journal_path: &Path,
        clock: Arc<ToolServiceClock>,
    ) -> Result<Self, ToolMountError> {
        let host = validate_wasm_host(host)?;
        let registrations = parse_tool_registry_manifest(manifest)?;
        let routes = registrations
            .iter()
            .map(|registration| ToolRoute {
                id: registration.id,
                namespace: registration.namespace,
            })
            .collect::<Vec<_>>();
        let store = JournalToolOperationStore::open(journal_path, ToolJournalLimits::default())
            .map_err(|_| ToolMountError::new("tool operation journal failed to open"))?;
        let policy: Arc<dyn nlos_capability::service_call::ServiceAuthorizer> = authorizer;
        let service = ToolSandboxService::new(
            host,
            registrations,
            clock,
            policy,
            Box::new(store),
            ToolServiceLimits::default(),
        )
        .map_err(|_| ToolMountError::new("tool sandbox registry was rejected"))?;
        Ok(Self {
            service,
            routes,
            authority,
        })
    }

    #[must_use]
    pub fn routes(&self) -> &[ToolRoute] {
        &self.routes
    }

    /// Dispatches `list_tools` or `invoke_tool`.
    #[must_use]
    pub fn handle_for_ipc(
        &self,
        session: &ServiceSession,
        request: &Envelope,
        now_monotonic_ns: u64,
        now_wall_ms: i64,
    ) -> Envelope {
        let Ok((call, pins, _)) = call_binding_for_request(session, request) else {
            return failure(
                request,
                SabiErrorCode::Rights,
                "ToolSandbox session capability binding denied",
                None,
            );
        };
        let _pins = pins;
        let now = service_time(now_monotonic_ns, now_wall_ms);
        let method = match request.method.as_str() {
            LIST_TOOLS => ServiceMethod::ListTools,
            "invoke_tool" => ServiceMethod::InvokeTool,
            _ => {
                return failure(
                    request,
                    SabiErrorCode::NotSupported,
                    "unknown ToolSandbox method",
                    None,
                );
            }
        };
        let registration = match self.registration_for(&call, method, now.wall_ms) {
            Ok(registration) => registration,
            Err(error) => return failure(request, error.0, error.1, None),
        };
        match method {
            ServiceMethod::ListTools => match self.service.list_tools(registration, &call, request)
            {
                Ok(payload) => success(request, payload, None),
                Err(error) => tool_failure(request, error, None),
            },
            ServiceMethod::InvokeTool => {
                match self.service.invoke_tool(registration, &call, request) {
                    Ok(operation) => invoke_response(request, &operation),
                    Err(error) => tool_failure(request, error, None),
                }
            }
            _ => failure(
                request,
                SabiErrorCode::NotSupported,
                "unknown ToolSandbox method",
                None,
            ),
        }
    }

    fn registration_for(
        &self,
        call: &CallBinding,
        method: ServiceMethod,
        now_ms: u64,
    ) -> Result<[u8; 16], (SabiErrorCode, &'static str)> {
        match self.routes.as_slice() {
            [] => Err((
                SabiErrorCode::NotFound,
                "ToolSandbox has no registered tools",
            )),
            [route] => Ok(route.id),
            routes => {
                let granted = presented_namespace_targets(
                    &self.authority,
                    call.caller.principal,
                    &call.capabilities,
                    method,
                    now_ms,
                );
                let mut hits = Vec::new();
                for route in routes {
                    if granted
                        .iter()
                        .any(|namespace| namespace_is_within(route.namespace, *namespace))
                    {
                        hits.push(route.id);
                    }
                }
                match hits.as_slice() {
                    [id] => Ok(*id),
                    [] => Err((
                        SabiErrorCode::NotFound,
                        "ToolSandbox capability does not select a registration",
                    )),
                    _ => Err((
                        SabiErrorCode::InvalidArgument,
                        "ToolSandbox capability selects more than one registration",
                    )),
                }
            }
        }
    }

    fn project_operation(
        &self,
        call: &CallBinding,
        handle: ToolOperationHandle,
        cancel: bool,
    ) -> Result<ToolOperation, ToolServiceError> {
        if cancel {
            self.service.cancel_operation(call, handle)
        } else {
            self.service.query_operation(call, handle)
        }
    }
}

/// Adapter that lets `OperationControl` query or cancel a tool operation
/// after the sqlite operation store reports it missing.
pub struct MountedToolBridge<'a> {
    control: &'a ToolSandboxControl,
    session: &'a ServiceSession,
}

impl<'a> MountedToolBridge<'a> {
    #[must_use]
    pub const fn new(control: &'a ToolSandboxControl, session: &'a ServiceSession) -> Self {
        Self { control, session }
    }

    fn bridge(&self, request: &Envelope, cancel: bool) -> Option<Envelope> {
        let reference = if cancel {
            decode_cancel_operation_request(&request.payload)
                .ok()?
                .operation
        } else {
            decode_query_operation_request(&request.payload)
                .ok()?
                .operation
        }?;
        let id = <[u8; 16]>::try_from(reference.operation_id.as_slice()).ok()?;
        let generation = std::num::NonZeroU64::new(reference.generation)?;
        let handle = ToolOperationHandle {
            id: OperationId::from_bytes(id),
            generation: Generation::new(generation),
        };
        let (call, pins, _) = call_binding_for_request(self.session, request).ok()?;
        let _pins = pins;
        match self.control.project_operation(&call, handle, cancel) {
            Ok(operation) => Some(operation_status_envelope(request, &operation)),
            Err(ToolServiceError::Authorization(AuthorizationError::Denied)) => None,
            Err(error) => Some(tool_failure(
                request,
                error,
                Some(operation_reference(handle)),
            )),
        }
    }
}

impl ToolOperationBridge for MountedToolBridge<'_> {
    fn bridge_query(&self, request: &Envelope) -> Option<Envelope> {
        self.bridge(request, false)
    }

    fn bridge_cancel(&self, request: &Envelope) -> Option<Envelope> {
        self.bridge(request, true)
    }
}

fn operation_reference(handle: ToolOperationHandle) -> OperationReference {
    OperationReference {
        operation_id: handle.id.as_bytes().to_vec(),
        generation: handle.generation.get(),
    }
}

fn lifecycle(state: &ToolOperationState) -> OperationLifecycleState {
    match state {
        ToolOperationState::Registered => OperationLifecycleState::Registered,
        ToolOperationState::Dispatched => OperationLifecycleState::Dispatched,
        ToolOperationState::CancelRequested => OperationLifecycleState::CancelRequested,
        ToolOperationState::Completed(_) => OperationLifecycleState::Completed,
        ToolOperationState::Failed(_) => OperationLifecycleState::Failed,
        ToolOperationState::CancelledBeforeEffect => OperationLifecycleState::CancelledBeforeEffect,
        ToolOperationState::EffectUnknown { .. } => OperationLifecycleState::EffectUnknown,
    }
}

fn operation_status_envelope(request: &Envelope, operation: &ToolOperation) -> Envelope {
    let status = OperationStatus {
        schema: Some(operation_control_schema_identity()),
        operation: Some(operation_reference(operation.handle)),
        state: i32::from(lifecycle(&operation.state)),
        cancel_epoch: 0,
        receipt: None,
    };
    match encode_operation_status(&status) {
        Ok(payload) => success(request, payload, status.operation),
        Err(_) => failure(
            request,
            SabiErrorCode::Durability,
            "ToolSandbox operation status could not be encoded",
            status.operation,
        ),
    }
}

fn invoke_response(request: &Envelope, operation: &ToolOperation) -> Envelope {
    let reference = operation_reference(operation.handle);
    match &operation.state {
        ToolOperationState::Completed(result) => {
            success(request, result.wire_bytes().to_vec(), Some(reference))
        }
        _ => failure(
            request,
            SabiErrorCode::Driver,
            "ToolSandbox invocation is not completed",
            Some(reference),
        ),
    }
}

fn tool_failure(
    request: &Envelope,
    error: ToolServiceError,
    operation: Option<OperationReference>,
) -> Envelope {
    let code = match &error {
        ToolServiceError::Authorization(_)
        | ToolServiceError::BindingMismatch
        | ToolServiceError::PreparedInputDenied => SabiErrorCode::Rights,
        ToolServiceError::UnknownTool | ToolServiceError::ArtifactUnavailable => {
            SabiErrorCode::NotFound
        }
        ToolServiceError::NoHostPermit => SabiErrorCode::Quota,
        ToolServiceError::Store(_)
        | ToolServiceError::Host(_)
        | ToolServiceError::ConflictingHostLimits => SabiErrorCode::Durability,
        ToolServiceError::InvalidEnvelope
        | ToolServiceError::InvalidPayload
        | ToolServiceError::FrameTooLarge
        | ToolServiceError::UnsupportedTaskBinding
        | ToolServiceError::DigestMismatch
        | ToolServiceError::InvalidRegistry
        | ToolServiceError::InvalidCatalog
        | ToolServiceError::InlineLimit
        | ToolServiceError::InvalidJson => SabiErrorCode::InvalidArgument,
    };
    failure(request, code, error.to_string(), operation)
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

fn failure(
    request: &Envelope,
    code: SabiErrorCode,
    message: impl Into<String>,
    operation: Option<OperationReference>,
) -> Envelope {
    let mut response = request.clone();
    response.payload.clear();
    response.common_context = Some(envelope::CommonContext::ResponseContext(
        SabiResponseContext {
            correlation_id: correlation(request),
            operation,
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

fn success(
    request: &Envelope,
    payload: Vec<u8>,
    operation: Option<OperationReference>,
) -> Envelope {
    let mut response = request.clone();
    response.payload = payload;
    response.common_context = Some(envelope::CommonContext::ResponseContext(
        SabiResponseContext {
            correlation_id: correlation(request),
            operation,
            receipts: Vec::<ReceiptReference>::new(),
            failure: None,
        },
    ));
    response
}

/// Service name mounted by the daemon directory when a host is configured.
pub const SERVICE_NAME_CONST: &str = SERVICE_NAME;

#[cfg(test)]
mod tests {
    use super::{parse_tool_registry_manifest, validate_wasm_host};

    #[test]
    fn manifest_requires_absolute_artifact_and_nonzero_epoch() {
        // `/tmp/tool.wasm` is absolute on Unix and relative on Windows.
        // The parser must accept a path that `Path::is_absolute` accepts here.
        let artifact = if cfg!(windows) {
            r"C:\nlos\tool.wasm"
        } else {
            "/tmp/tool.wasm"
        };
        let manifest = format!(
            "\
registration 00112233445566778899aabbccddeeff 0102030405060708090a0b0c0d0e0f10 3
artifact {artifact}
tool echo run 2 5
"
        );
        let parsed = parse_tool_registry_manifest(&manifest).expect("manifest");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].tools.len(), 1);
        assert!(parsed[0].artifact.is_absolute());
        assert_eq!(parsed[0].artifact, std::path::Path::new(artifact));
        assert!(parse_tool_registry_manifest("tool echo run 0 1\n").is_err());
        assert!(
            parse_tool_registry_manifest(
                "registration 00112233445566778899aabbccddeeff 0102030405060708090a0b0c0d0e0f10 1\nartifact tool.wasm\ntool echo run 1 1\n"
            )
            .is_err()
        );
    }

    #[test]
    fn wasm_host_rejects_relative_paths_and_group_writable_files() {
        assert!(validate_wasm_host(std::path::Path::new("wasm-host")).is_err());
        let path = std::env::temp_dir().join(format!(
            "nlos-wasm-host-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::write(&path, b"not a real host").expect("host file");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("mode");
            assert!(validate_wasm_host(&path).is_ok());
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o777)).expect("mode");
            assert!(validate_wasm_host(&path).is_err());
        }
        let _ = std::fs::remove_file(&path);
    }
}
