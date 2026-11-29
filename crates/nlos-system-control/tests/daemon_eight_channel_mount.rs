//! ADR-0028 eight-channel daemon mount.
//!
//! The five frozen channels stay mounted. `llm_gateway`, `tool_sandbox`, and
//! `blob_reference` are `NOT_SUPPORTED` until host configuration is present,
//! and a configured channel without an authenticated principal is `RIGHTS`.

#![cfg(feature = "daemon")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nlos_schema::sabi::v1::{
    CallerIdentity, Envelope, LocalTransportKind, NegotiateServiceRequest, SabiErrorCode,
    SabiRequestContext, SchemaIdentity, envelope,
};
use nlos_schema::{
    SABI_BLOB_REFERENCE_SCHEMA, SABI_ENVELOPE_SCHEMA, SABI_LLM_GATEWAY_SCHEMA,
    SABI_SYSTEM_CONTROL_SCHEMA, SABI_TOOL_SANDBOX_SCHEMA, decode_negotiate_service_response,
    encode_negotiate_service_request, service_directory_schema_identity,
};
use nlos_system_control::control::{ControlCommand, build_request_envelope};
use nlos_system_control::daemon::{DaemonOptions, WorkspaceMount, assemble, dispatch_exchange};
use nlos_types::{Generation, NamespaceId, PrincipalId, WorkspaceId};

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
