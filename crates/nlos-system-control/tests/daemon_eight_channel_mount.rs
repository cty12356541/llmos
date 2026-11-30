//! ADR-0028 eight-channel daemon mount.
//!
//! The five frozen channels stay mounted. `llm_gateway`, `tool_sandbox`, and
//! `blob_reference` are `NOT_SUPPORTED` until host configuration is present,
//! and a configured channel without an authenticated principal is `RIGHTS`.

#![cfg(feature = "daemon")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nlos_capability::CapabilityTarget;
use nlos_schema::sabi::v1::{
    AttenuateBudgetRequest, CallerIdentity, CapabilityHandle as WireCapabilityHandle, Envelope,
    LlmUsageWire, LocalTransportKind, NegotiateServiceRequest, QueryBudgetRequest, SabiErrorCode,
    SabiRequestContext, SchemaIdentity, envelope,
};
use nlos_schema::{
    SABI_BLOB_REFERENCE_SCHEMA, SABI_ENVELOPE_SCHEMA, SABI_LLM_GATEWAY_SCHEMA,
    SABI_SYSTEM_CONTROL_SCHEMA, SABI_TOOL_SANDBOX_SCHEMA, decode_attenuate_budget_result,
    decode_negotiate_service_response, decode_query_budget_result, encode_attenuate_budget_request,
    encode_negotiate_service_request, encode_query_budget_request, llm_gateway_schema_identity,
    service_directory_schema_identity,
};
use nlos_system_control::control::{ControlCommand, build_request_envelope};
use nlos_system_control::daemon::{
    DaemonOptions, LlmChildSessionSpec, SystemControlDaemon, WorkspaceMount, assemble,
    dispatch_exchange,
};
use nlos_system_control::service_auth::{
    PURPOSE_SERVICE_BLOB_REFERENCE, PURPOSE_SERVICE_LLM_GATEWAY, PURPOSE_SERVICE_TOOL_SANDBOX,
    SERVICE_CAPABILITY_SLOT_BLOB_REFERENCE, SERVICE_CAPABILITY_SLOT_LLM_GATEWAY,
    SERVICE_CAPABILITY_SLOT_TOOL_SANDBOX,
};
use nlos_types::{
    ApplicationId, Generation, NamespaceId, PrincipalId, ProcessId, SessionId, WorkspaceId,
};

static NEXT_PATH: AtomicU64 = AtomicU64::new(0);

struct TempRoot(PathBuf);

impl TempRoot {
    fn new(label: &str) -> Self {
        let sequence = NEXT_PATH.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "nlos-w82-mount-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self(path)
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn socket(label: &str) -> PathBuf {
    let sequence = NEXT_PATH.fetch_add(1, Ordering::Relaxed);
    #[cfg(unix)]
    {
        std::env::temp_dir().join(format!(
            "nlos-w82-{label}-{}-{sequence}.sock",
            std::process::id()
        ))
    }
    #[cfg(windows)]
    {
        PathBuf::from(format!(
            r"\\.\pipe\nlos-w82-{label}-{}-{sequence}",
            std::process::id()
        ))
    }
}

fn failure(envelope: &Envelope) -> Option<(i32, String)> {
    match envelope.common_context.as_ref() {
        Some(envelope::CommonContext::ResponseContext(context)) => context
            .failure
            .as_ref()
            .map(|failure| (failure.code, failure.safe_message.clone())),
        _ => None,
    }
}

fn code(error: SabiErrorCode) -> i32 {
    i32::from(error)
}

fn negotiate(service: &str, schema_name: &str) -> Envelope {
    let kind = if cfg!(unix) {
        LocalTransportKind::UnixSocket
    } else {
        LocalTransportKind::WindowsNamedPipe
    };
    Envelope {
        schema: Some(SchemaIdentity {
            name: SABI_ENVELOPE_SCHEMA.to_owned(),
            major: 1,
            minor: 1,
            critical_extension_ids: Vec::new(),
            non_critical_extension_ids: Vec::new(),
        }),
        request_id: vec![0x41; 16],
        service: "service_directory".to_owned(),
        method: "negotiate".to_owned(),
        common_context: Some(envelope::CommonContext::RequestContext(
            SabiRequestContext {
                caller: Some(CallerIdentity {
                    principal_id: vec![0x31; 16],
                    application_id: vec![0x32; 16],
                    process_id: vec![0x33; 16],
                    process_generation: 1,
                }),
                activity_context: Vec::new(),
                task_execution_binding: None,
                correlation_id: vec![0x42; 16],
                idempotency_key: Vec::new(),
                deadline_monotonic_ns: u64::MAX,
                capability_handles: Vec::new(),
                reservation_handle: None,
                proposal_or_input_digest_sha256: Vec::new(),
            },
        )),
        payload: encode_negotiate_service_request(&NegotiateServiceRequest {
            schema: Some(service_directory_schema_identity()),
            service: service.to_owned(),
            schema_name: schema_name.to_owned(),
            major: 1,
            minimum_minor: 0,
            required_feature_ids: Vec::new(),
            supported_transport_kinds: vec![kind.into()],
        })
        .expect("negotiate payload"),
    }
}

fn negotiated_binding(envelope: &Envelope) -> bool {
    let Ok(response) = decode_negotiate_service_response(&envelope.payload) else {
        return false;
    };
    matches!(
        response.result,
        Some(nlos_schema::sabi::v1::negotiate_service_response::Result::Binding(_))
    )
}

fn bare_service(service: &str, principal: [u8; 16]) -> Envelope {
    Envelope {
        schema: Some(SchemaIdentity {
            name: SABI_ENVELOPE_SCHEMA.to_owned(),
            major: 1,
            minor: 1,
            critical_extension_ids: Vec::new(),
            non_critical_extension_ids: Vec::new(),
        }),
        request_id: vec![0x51; 16],
        service: service.to_owned(),
        method: "query_budget".to_owned(),
        common_context: Some(envelope::CommonContext::RequestContext(
            SabiRequestContext {
                caller: Some(CallerIdentity {
                    principal_id: principal.to_vec(),
                    application_id: vec![2; 16],
                    process_id: vec![3; 16],
                    process_generation: 1,
                }),
                activity_context: Vec::new(),
                task_execution_binding: None,
                correlation_id: vec![0x52; 16],
                idempotency_key: Vec::new(),
                deadline_monotonic_ns: 0,
                capability_handles: Vec::new(),
                reservation_handle: None,
                proposal_or_input_digest_sha256: Vec::new(),
            },
        )),
        payload: Vec::new(),
    }
}

struct Stop(std::sync::Arc<nlos_system_control::daemon::SystemControlDaemon>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.stop_worker();
        self.0.stop_materialization();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unconfigured_v11_channels_fail_closed_and_health_still_serves() {
    let root = TempRoot::new("closed");
    let options = DaemonOptions::new(&root.0)
        .with_auth_socket(socket("auth-closed"))
        .with_plain_socket(socket("plain-closed"));
    let (daemon, _endpoints) =
        assemble(options, tokio::runtime::Handle::current()).expect("assemble");
    let _stop = Stop(std::sync::Arc::clone(&daemon));

    for (service, schema) in [
        ("llm_gateway", SABI_LLM_GATEWAY_SCHEMA),
        ("tool_sandbox", SABI_TOOL_SANDBOX_SCHEMA),
        ("blob_reference", SABI_BLOB_REFERENCE_SCHEMA),
    ] {
        let response =
            dispatch_exchange(daemon.as_ref(), None, &bare_service(service, [1; 16])).await;
        let (observed, _) = failure(&response).expect("unconfigured failure");
        assert_eq!(observed, code(SabiErrorCode::NotSupported), "{service}");
        let directory = dispatch_exchange(daemon.as_ref(), None, &negotiate(service, schema)).await;
        assert!(
            failure(&directory).is_none(),
            "{service} negotiate transport"
        );
        assert!(
            !negotiated_binding(&directory),
            "{service} must not be offered"
        );
    }

    let health = dispatch_exchange(
        daemon.as_ref(),
        None,
        &build_request_envelope(&ControlCommand::InspectHealth).expect("health envelope"),
    )
    .await;
    assert!(failure(&health).is_none(), "health: {:?}", failure(&health));
    let directory = dispatch_exchange(
        daemon.as_ref(),
        None,
        &negotiate("system_control", SABI_SYSTEM_CONTROL_SCHEMA),
    )
    .await;
    assert!(
        negotiated_binding(&directory),
        "system_control stays mounted"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn configured_v11_channels_are_offered_and_require_a_principal() {
    let root = TempRoot::new("open");
    let host = root.0.join("wasm-host");
    fs::write(&host, b"not-executed").expect("wasm host");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&host, fs::Permissions::from_mode(0o755)).expect("host mode");
    }
    let artifact = root.0.join("tool.wasm");
    fs::write(&artifact, b"\0asm").expect("artifact");
    let workspace = root.0.join("workspace");
    fs::create_dir_all(&workspace).expect("workspace");
    let manifest = root.0.join("tools.manifest");
    fs::write(
        &manifest,
        format!(
            "registration 00112233445566778899aabbccddeeff 0102030405060708090a0b0c0d0e0f10 1\nartifact {}\ntool echo run 1 1\n",
            artifact.display()
        ),
    )
    .expect("manifest");
    let options = DaemonOptions::new(&root.0)
        .with_auth_socket(socket("auth-open"))
        .with_plain_socket(socket("plain-open"))
        .with_embedded_llm_gateway()
        .with_wasm_sandbox_host(&host)
        .with_tool_registry_manifest(&manifest)
        .with_workspace(WorkspaceMount {
            root: workspace,
            workspace: WorkspaceId::from_bytes([9; 16]),
            namespace: NamespaceId::from_bytes([8; 16]),
            revision: Generation::INITIAL,
        });
    let (daemon, _endpoints) =
        assemble(options, tokio::runtime::Handle::current()).expect("assemble mounted daemon");
    let _stop = Stop(std::sync::Arc::clone(&daemon));

    for (service, schema) in [
        ("llm_gateway", SABI_LLM_GATEWAY_SCHEMA),
        ("tool_sandbox", SABI_TOOL_SANDBOX_SCHEMA),
        ("blob_reference", SABI_BLOB_REFERENCE_SCHEMA),
    ] {
        let directory = dispatch_exchange(daemon.as_ref(), None, &negotiate(service, schema)).await;
        assert!(
            negotiated_binding(&directory),
            "{service} directory offer missing: {:?}",
            failure(&directory)
        );
        let anonymous =
            dispatch_exchange(daemon.as_ref(), None, &bare_service(service, [1; 16])).await;
        let (observed, _) = failure(&anonymous).expect("anonymous failure");
        assert_eq!(observed, code(SabiErrorCode::Rights), "{service}");
    }

    let principal = PrincipalId::from_bytes([1; 16]);
    let response = dispatch_exchange(
        daemon.as_ref(),
        Some(principal),
        &bare_service("llm_gateway", [1; 16]),
    )
    .await;
    let (observed, message) = failure(&response).expect("unprovisioned account");
    assert_eq!(observed, code(SabiErrorCode::Rights));
    assert!(
        message.contains("no provisioned account"),
        "unexpected llm failure: {message}"
    );
}

fn write_operator_key(root: &std::path::Path) -> PathBuf {
    let path = root.join("operator.key");
    fs::write(&path, "11".repeat(32)).expect("operator key");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("key mode");
    }
    path
}

#[derive(Clone, Copy)]
struct WireCaller {
    application: [u8; 16],
    process: [u8; 16],
    idempotency: [u8; 16],
}

fn parent_caller(idempotency: [u8; 16]) -> WireCaller {
    WireCaller {
        application: [0x21; 16],
        process: [0x22; 16],
        idempotency,
    }
}

fn service_envelope(
    principal: PrincipalId,
    method: &str,
    slot: u64,
    generation: u64,
    payload: Vec<u8>,
) -> Envelope {
    service_envelope_as(
        principal,
        method,
        slot,
        generation,
        payload,
        parent_caller([0x63; 16]),
    )
}

fn service_envelope_as(
    principal: PrincipalId,
    method: &str,
    slot: u64,
    generation: u64,
    payload: Vec<u8>,
    caller: WireCaller,
) -> Envelope {
    Envelope {
        schema: Some(SchemaIdentity {
            name: SABI_ENVELOPE_SCHEMA.to_owned(),
            major: 1,
            minor: 1,
            critical_extension_ids: Vec::new(),
            non_critical_extension_ids: Vec::new(),
        }),
        request_id: vec![0x61; 16],
        service: "llm_gateway".to_owned(),
        method: method.to_owned(),
        common_context: Some(envelope::CommonContext::RequestContext(
            SabiRequestContext {
                caller: Some(CallerIdentity {
                    principal_id: principal.as_bytes().to_vec(),
                    application_id: caller.application.to_vec(),
                    process_id: caller.process.to_vec(),
                    process_generation: 1,
                }),
                activity_context: Vec::new(),
                task_execution_binding: None,
                correlation_id: vec![0x62; 16],
                idempotency_key: caller.idempotency.to_vec(),
                deadline_monotonic_ns: 0,
                capability_handles: vec![WireCapabilityHandle { slot, generation }],
                reservation_handle: None,
                proposal_or_input_digest_sha256: Vec::new(),
            },
        )),
        payload,
    }
}

fn wall_ms() -> u64 {
    u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_millis(),
    )
    .expect("wall ms")
}

fn prepare_provisioned_files(root: &std::path::Path) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let host = root.join("wasm-host");
    fs::write(&host, b"not-executed").expect("wasm host");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&host, fs::Permissions::from_mode(0o755)).expect("host mode");
    }
    let artifact = root.join("tool.wasm");
    fs::write(&artifact, b"\0asm").expect("artifact");
    let workspace = root.join("workspace");
    fs::create_dir_all(&workspace).expect("workspace");
    let manifest = root.join("tools.manifest");
    fs::write(
        &manifest,
        format!(
            "registration 00112233445566778899aabbccddeeff 0102030405060708090a0b0c0d0e0f10 1\nartifact {}\ntool echo run 1 1\n",
            artifact.display()
        ),
    )
    .expect("manifest");
    (host, manifest, write_operator_key(root), workspace)
}

fn assert_delegated_service_capabilities(daemon: &SystemControlDaemon, now: u64) -> PrincipalId {
    let root_record = daemon.operator_root.as_ref().expect("operator root").record;
    assert!(root_record.purpose_digest.is_none());
    let caps = &daemon.provisioned_service_capabilities;
    assert_eq!(caps.len(), 3);
    assert!(
        caps.iter().all(|capability| {
            capability.handle.capability_id != root_record.handle.capability_id
        })
    );
    let authority = daemon.capabilities.as_ref().expect("capability authority");
    for capability in caps {
        let record = authority
            .inspect_active(capability.handle, now)
            .expect("active service capability");
        assert_eq!(record.holder, root_record.holder);
        assert!(record.call_limit.is_none());
        assert!(record.purpose_digest.is_some());
        match capability.service {
            "llm_gateway" => {
                assert_eq!(capability.slot, SERVICE_CAPABILITY_SLOT_LLM_GATEWAY);
                assert_eq!(record.purpose_digest, Some(PURPOSE_SERVICE_LLM_GATEWAY));
                assert_eq!(
                    record.target,
                    CapabilityTarget::Namespace(NamespaceId::from_bytes([0; 16]))
                );
            }
            "tool_sandbox" => {
                assert_eq!(capability.slot, SERVICE_CAPABILITY_SLOT_TOOL_SANDBOX);
                assert_eq!(record.purpose_digest, Some(PURPOSE_SERVICE_TOOL_SANDBOX));
            }
            "blob_reference" => {
                assert_eq!(capability.slot, SERVICE_CAPABILITY_SLOT_BLOB_REFERENCE);
                assert_eq!(record.purpose_digest, Some(PURPOSE_SERVICE_BLOB_REFERENCE));
                assert_eq!(
                    record.target,
                    CapabilityTarget::Namespace(NamespaceId::from_bytes([8; 16]))
                );
            }
            other => panic!("unexpected service {other}"),
        }
    }
    root_record.holder
}

fn query_payload() -> Vec<u8> {
    encode_query_budget_request(&QueryBudgetRequest {
        schema: Some(llm_gateway_schema_identity()),
    })
    .expect("query payload")
}

fn attenuate_payload(now: u64) -> Vec<u8> {
    attenuate_payload_for(now, &[], &[])
}

fn attenuate_payload_for(now: u64, process: &[u8], session: &[u8]) -> Vec<u8> {
    encode_attenuate_budget_request(&AttenuateBudgetRequest {
        schema: Some(llm_gateway_schema_identity()),
        child_limit: Some(LlmUsageWire {
            api_calls: 1,
            prompt_tokens: 1,
            completion_tokens: 1,
            total_tokens: 2,
            cost_microcredits: 1,
        }),
        valid_until_ms: now.saturating_add(60_000),
        child_process_id: process.to_vec(),
        child_session_id: session.to_vec(),
        child_principal_id: Vec::new(),
    })
    .expect("attenuate payload")
}

fn usage_api_calls(envelope: &Envelope, field: &str) -> u64 {
    let budget = decode_query_budget_result(&envelope.payload).expect("query result");
    let usage = match field {
        "limit" => budget.limit,
        "remaining" => budget.remaining,
        _ => panic!("unknown usage field {field}"),
    };
    usage.expect(field).api_calls
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn provisioned_service_slots_authorize_query_budget_without_binding_the_root() {
    let root = TempRoot::new("prov");
    let (host, manifest, key, workspace) = prepare_provisioned_files(&root.0);
    let options = DaemonOptions::new(&root.0)
        .with_auth_socket(socket("auth-prov"))
        .with_plain_socket(socket("plain-prov"))
        .with_operator_key_file(&key)
        .with_provision_service_capabilities()
        .with_provision_llm_root_account()
        .with_embedded_llm_gateway()
        .with_wasm_sandbox_host(&host)
        .with_tool_registry_manifest(&manifest)
        .with_workspace(WorkspaceMount {
            root: workspace,
            workspace: WorkspaceId::from_bytes([9; 16]),
            namespace: NamespaceId::from_bytes([8; 16]),
            revision: Generation::INITIAL,
        });
    let (daemon, _endpoints) =
        assemble(options, tokio::runtime::Handle::current()).expect("assemble provisioned daemon");
    let _stop = Stop(std::sync::Arc::clone(&daemon));
    let now = wall_ms();
    let holder = assert_delegated_service_capabilities(daemon.as_ref(), now);
    let llm = daemon
        .provisioned_service_capabilities
        .iter()
        .find(|capability| capability.service == "llm_gateway")
        .expect("llm capability");
    let slot = llm.slot;
    let generation = llm.handle.generation.get();

    let query = dispatch_exchange(
        daemon.as_ref(),
        Some(holder),
        &service_envelope(holder, "query_budget", slot, generation, query_payload()),
    )
    .await;
    assert!(
        failure(&query).is_none(),
        "query_budget: {:?}",
        failure(&query)
    );
    let budget = decode_query_budget_result(&query.payload).expect("query result");
    assert!(budget.limit.is_some() && budget.remaining.is_some());

    let stranger_id = PrincipalId::from_bytes([0x44; 16]);
    let stranger = dispatch_exchange(
        daemon.as_ref(),
        Some(stranger_id),
        &service_envelope(
            stranger_id,
            "query_budget",
            slot,
            generation,
            query_payload(),
        ),
    )
    .await;
    let (observed, message) = failure(&stranger).expect("stranger denied");
    assert_eq!(observed, code(SabiErrorCode::Rights));
    assert!(
        message.contains("no provisioned account") || message.contains("binding denied"),
        "unexpected stranger failure: {message}"
    );

    let attenuate = dispatch_exchange(
        daemon.as_ref(),
        Some(holder),
        &service_envelope(
            holder,
            "attenuate_budget",
            slot,
            generation,
            attenuate_payload(now),
        ),
    )
    .await;
    let (observed, message) = failure(&attenuate).expect("unregistered child");
    assert_eq!(observed, code(SabiErrorCode::NotFound));
    assert!(
        message.contains("not registered"),
        "attenuate invented a child: {message}"
    );
}

async fn expect_unregistered(
    daemon: &SystemControlDaemon,
    principal: PrincipalId,
    request: &Envelope,
) {
    let response = dispatch_exchange(daemon, Some(principal), request).await;
    let (observed, message) = failure(&response).expect("unregistered child");
    assert_eq!(observed, code(SabiErrorCode::NotFound));
    assert!(message.contains("not registered"), "{message}");
}

async fn expect_success(
    daemon: &SystemControlDaemon,
    principal: PrincipalId,
    request: &Envelope,
) -> Envelope {
    let response = dispatch_exchange(daemon, Some(principal), request).await;
    assert!(failure(&response).is_none(), "{:?}", failure(&response));
    response
}

fn assemble_registered_child(
    root: &std::path::Path,
    child_process: [u8; 16],
    child_session: [u8; 16],
) -> std::sync::Arc<SystemControlDaemon> {
    let (host, manifest, key, workspace) = prepare_provisioned_files(root);
    let options = DaemonOptions::new(root)
        .with_auth_socket(socket("auth-child"))
        .with_plain_socket(socket("plain-child"))
        .with_operator_key_file(&key)
        .with_provision_service_capabilities()
        .with_provision_llm_root_account()
        .with_embedded_llm_gateway()
        .with_llm_child_session(LlmChildSessionSpec {
            application: ApplicationId::from_bytes([0x21; 16]),
            process: ProcessId::from_bytes(child_process),
            process_generation: Generation::INITIAL,
            session: SessionId::from_bytes(child_session),
        })
        .with_wasm_sandbox_host(&host)
        .with_tool_registry_manifest(&manifest)
        .with_workspace(WorkspaceMount {
            root: workspace,
            workspace: WorkspaceId::from_bytes([9; 16]),
            namespace: NamespaceId::from_bytes([8; 16]),
            revision: Generation::INITIAL,
        });
    assemble(options, tokio::runtime::Handle::current())
        .expect("assemble child daemon")
        .0
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn registered_child_attenuation_is_visible_to_that_child_only() {
    let root = TempRoot::new("child");
    let child_process = [0x23_u8; 16];
    let child_session = [0x24_u8; 16];
    let daemon = assemble_registered_child(&root.0, child_process, child_session);
    let _stop = Stop(std::sync::Arc::clone(&daemon));
    let now = wall_ms();
    let holder = assert_delegated_service_capabilities(daemon.as_ref(), now);
    let llm = daemon
        .provisioned_service_capabilities
        .iter()
        .find(|capability| capability.service == "llm_gateway")
        .expect("llm capability");
    let slot = llm.slot;
    let generation = llm.handle.generation.get();
    let parent = expect_success(
        daemon.as_ref(),
        holder,
        &service_envelope(holder, "query_budget", slot, generation, query_payload()),
    )
    .await;
    assert_eq!(usage_api_calls(&parent, "remaining"), 10_000);
    expect_unregistered(
        daemon.as_ref(),
        holder,
        &service_envelope_as(
            holder,
            "attenuate_budget",
            slot,
            generation,
            attenuate_payload_for(now, &child_process, &[0x99; 16]),
            parent_caller([0x65; 16]),
        ),
    )
    .await;
    expect_unregistered(
        daemon.as_ref(),
        holder,
        &service_envelope(
            holder,
            "attenuate_budget",
            slot,
            generation,
            attenuate_payload(now),
        ),
    )
    .await;
    let granted = expect_success(
        daemon.as_ref(),
        holder,
        &service_envelope_as(
            holder,
            "attenuate_budget",
            slot,
            generation,
            attenuate_payload_for(now, &child_process, &child_session),
            parent_caller([0x64; 16]),
        ),
    )
    .await;
    let attenuated = decode_attenuate_budget_result(&granted.payload).expect("attenuate result");
    assert_eq!(attenuated.granted_limit.expect("granted").api_calls, 1);
    let child = expect_success(
        daemon.as_ref(),
        holder,
        &service_envelope_as(
            holder,
            "query_budget",
            slot,
            generation,
            query_payload(),
            WireCaller {
                application: [0x21; 16],
                process: child_process,
                idempotency: [0x66; 16],
            },
        ),
    )
    .await;
    assert_eq!(usage_api_calls(&child, "limit"), 1);
    assert_eq!(usage_api_calls(&child, "remaining"), 1);
    let parent_after = expect_success(
        daemon.as_ref(),
        holder,
        &service_envelope(holder, "query_budget", slot, generation, query_payload()),
    )
    .await;
    // Child grants are separate accounts. The parent root stays at its host
    // limit until the child spends; the child must not see that root.
    assert_eq!(usage_api_calls(&parent_after, "remaining"), 10_000);
    assert_eq!(usage_api_calls(&parent_after, "limit"), 10_000);
}
