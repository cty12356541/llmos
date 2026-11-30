//! `system-control-daemon` — resident `system_control` daemon over one
//! state root (`daemon` feature, cross-platform).
//!
//! The binary is a thin shell around [`nlos_system_control::daemon`]: it
//! parses the options, assembles every real authority under `--root`, starts
//! the `TaskAuthorityCommitRecoveryWorker`, binds the two endpoints, and
//! serves them until the shutdown signal. The desktop GUI connects to the
//! authenticated endpoint (ADR-0011 handshake); the `system-control-cli`
//! binary connects to the plain endpoint. See the library module
//! documentation for the exact assembly, fail-closed executor posture, and
//! the per-exchange handler construction.
//!
//! # Usage
//!
//! ```text
//! system-control-daemon --root <DIR> [--auth-socket <PATH>] [--plain-socket <PATH>] [--identity-key-file <PATH>] [--operator-key-file <PATH>]
//! ```
//!
//! - `--root` — state root; every authority is opened under it and both
//!   endpoint paths default into it: `system-control-auth.sock` /
//!   `system-control-plain.sock` on Unix (owner-only sockets under `<root>`),
//!   `\\.\pipe\llmos-system-control-{auth|plain}-<root-digest>` named pipes
//!   on Windows (see the library module for the derivation rules).
//! - `--auth-socket` / `--plain-socket` — explicit endpoint path override,
//!   used verbatim in the host OS form (Unix socket path on Unix,
//!   `\\.\pipe\...` pipe name on Windows).
//! - `--identity-key-file` — optional 0600 file holding one trimmed line of
//!   64 hex characters, the Ed25519 seed in the desktop client's key-file
//!   format. When given, the daemon bootstraps (idempotently, key-derived)
//!   the matching principal in `<root>/identity` so a client holding the
//!   same seed can authenticate. Without it the daemon serves whatever
//!   principals already exist in the identity authority.
//! - `--operator-key-file` — optional ADR-0022 operator root-issuance key
//!   file (same 64-hex Ed25519 seed format; on Unix the file must carry
//!   owner-only `0600` permission bits — anything wider fails closed at
//!   startup with a typed error). When given, the daemon opens the
//!   capability authority under `<root>/capability` and issues — or, on a
//!   restart with the same key, idempotently replays — one root capability
//!   binding the operator principal over the root namespace. Without it the
//!   issuance step never runs and the capability face stays closed (the
//!   fail-closed default).
//! - `--provision-service-capabilities` — requires `--operator-key-file` and
//!   a purpose-unbound root. Delegates one purpose-bound child per mounted
//!   v1.1 service and copies those handles into new sessions of the operator
//!   principal at fixed slots (`llm_gateway` 1, `tool_sandbox` 2,
//!   `blob_reference` 3). The unbound root is not inserted, and wire slot
//!   integers are never capability ids. The `READY` line's `service_caps`
//!   field names each `service:slot:capability_id:generation`.
//! - `--provision-llm-root` — requires `--enable-llm-gateway` and the
//!   operator key. The first authenticated gateway call from the operator
//!   principal opens a host-limited root account for that caller's
//!   application. Other principals stay unprovisioned. This does not invent
//!   a child session.
//! - `--llm-model-price <MODEL>` — optional, repeatable. Installs one
//!   host-priced model (version 1, 1024 output tokens, 1 microcredit per
//!   kilotoken). Without it `llm_chat` stays fail-closed on an empty price
//!   table.
//! - `--register-llm-child <APP:PROCESS:GENERATION:SESSION>` — optional.
//!   Registers one managed child of the operator before any request is
//!   accepted. `APP`, `PROCESS`, and `SESSION` are 32 hex characters and
//!   must be non-zero. `GENERATION` is a positive decimal integer. Requires
//!   `--provision-llm-root`. The `READY` line reports the same identity in
//!   `llm_child`. Wire selectors that do not match this identity do not
//!   create a child.
//!
//! # Output and exit contract
//!
//! After both endpoints are bound the daemon prints one `READY` line with
//! both endpoint paths, the bootstrapped principal (if any), and the
//! operator root issuance receipt (if the step ran) for script probing. The
//! shutdown signal (SIGINT/SIGTERM on Unix, Ctrl+C on Windows)
//! stops the accept loops (an idle accept window is bounded by the
//! transport's 5s timeout), stops the recovery worker and the
//! materialization driver, removes the socket
//! files on Unix (Windows pipe names leave no filesystem artifact), prints
//! `STOPPED`, and exits 0. A startup failure prints one typed error line
//! and exits 2.

#[cfg(feature = "daemon")]
use std::path::PathBuf;
use std::process::ExitCode;
#[cfg(feature = "daemon")]
use std::sync::Arc;
#[cfg(feature = "daemon")]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "daemon")]
use nlos_system_control::daemon::{
    DaemonOptions, assemble, serve_authenticated_endpoint, serve_plain_endpoint,
};

#[cfg(feature = "daemon")]
const USAGE: &str = "usage: system-control-daemon --root <DIR> \
[--auth-socket <PATH>] [--plain-socket <PATH>] [--identity-key-file <PATH>] [--operator-key-file <PATH>] \
[--provision-service-capabilities] [--provision-llm-root] [--llm-model-price <MODEL>] \
[--register-llm-child <APP:PROCESS:GENERATION:SESSION>] \
[--enable-llm-gateway] [--llm-keypool-config <PATH>] \
[--wasm-sandbox-host <PATH>] [--tool-registry-manifest <PATH>] \
[--workspace-root <PATH>] [--workspace-id <HEX32>] [--workspace-namespace <HEX32>] [--workspace-revision <N>]";

#[cfg(feature = "daemon")]
enum ParseFailure {
    Help,
    Error(&'static str),
}

#[cfg(feature = "daemon")]
struct ParsedArguments {
    options: DaemonOptions,
}

#[cfg(feature = "daemon")]
#[allow(clippy::too_many_lines)]
fn parsed_arguments() -> Result<ParsedArguments, ParseFailure> {
    let mut arguments = std::env::args().skip(1);
    let mut root: Option<PathBuf> = None;
    let mut auth_socket: Option<PathBuf> = None;
    let mut plain_socket: Option<PathBuf> = None;
    let mut identity_key_file: Option<PathBuf> = None;
    let mut operator_key_file: Option<PathBuf> = None;
    let mut provision_service_capabilities = false;
    let mut provision_llm_root = false;
    let mut llm_priced_models: Vec<String> = Vec::new();
    let mut llm_child_session: Option<nlos_system_control::daemon::LlmChildSessionSpec> = None;
    let mut enable_llm_gateway = false;
    let mut llm_keypool_config: Option<PathBuf> = None;
    let mut wasm_sandbox_host: Option<PathBuf> = None;
    let mut tool_registry_manifest: Option<PathBuf> = None;
    let mut workspace_root: Option<PathBuf> = None;
    let mut workspace_id: Option<String> = None;
    let mut workspace_namespace: Option<String> = None;
    let mut workspace_revision: Option<String> = None;
    while let Some(flag) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or(ParseFailure::Error("missing value after flag"))
        };
        match flag.as_str() {
            "--help" | "-h" => return Err(ParseFailure::Help),
            "--root" => root = Some(PathBuf::from(value()?)),
            "--auth-socket" => auth_socket = Some(PathBuf::from(value()?)),
            "--plain-socket" => plain_socket = Some(PathBuf::from(value()?)),
            "--identity-key-file" => identity_key_file = Some(PathBuf::from(value()?)),
            "--operator-key-file" => operator_key_file = Some(PathBuf::from(value()?)),
            "--provision-service-capabilities" => provision_service_capabilities = true,
            "--provision-llm-root" => provision_llm_root = true,
            "--llm-model-price" => llm_priced_models.push(value()?),
            "--register-llm-child" => {
                if llm_child_session.is_some() {
                    return Err(ParseFailure::Error(
                        "llm child session is already registered",
                    ));
                }
                llm_child_session = Some(parse_llm_child(&value()?)?);
            }
            "--enable-llm-gateway" => enable_llm_gateway = true,
            "--llm-keypool-config" => llm_keypool_config = Some(PathBuf::from(value()?)),
            "--wasm-sandbox-host" => wasm_sandbox_host = Some(PathBuf::from(value()?)),
            "--tool-registry-manifest" => tool_registry_manifest = Some(PathBuf::from(value()?)),
            "--workspace-root" => workspace_root = Some(PathBuf::from(value()?)),
            "--workspace-id" => workspace_id = Some(value()?),
            "--workspace-namespace" => workspace_namespace = Some(value()?),
            "--workspace-revision" => workspace_revision = Some(value()?),
            _ => return Err(ParseFailure::Error("unknown flag")),
        }
    }
    let Some(root) = root else {
        return Err(ParseFailure::Error("--root is required"));
    };
    if llm_keypool_config.is_some() && !enable_llm_gateway {
        return Err(ParseFailure::Error(
            "--llm-keypool-config requires --enable-llm-gateway",
        ));
    }
    if wasm_sandbox_host.is_some() != tool_registry_manifest.is_some() {
        return Err(ParseFailure::Error(
            "tool sandbox requires both --wasm-sandbox-host and --tool-registry-manifest",
        ));
    }
    let workspace_flags = [
        workspace_root.is_some(),
        workspace_id.is_some(),
        workspace_namespace.is_some(),
        workspace_revision.is_some(),
    ];
    if workspace_flags.iter().any(|present| *present)
        && !workspace_flags.iter().all(|present| *present)
    {
        return Err(ParseFailure::Error(
            "workspace mount requires --workspace-root, --workspace-id, --workspace-namespace, and --workspace-revision",
        ));
    }
    let mut options = DaemonOptions::new(root);
    if let Some(path) = auth_socket {
        options = options.with_auth_socket(path);
    }
    if let Some(path) = plain_socket {
        options = options.with_plain_socket(path);
    }
    if let Some(path) = identity_key_file {
        options = options.with_identity_key_file(path);
    }
    if let Some(path) = operator_key_file {
        options = options.with_operator_key_file(path);
    }
    if provision_service_capabilities {
        options = options.with_provision_service_capabilities();
    }
    if provision_llm_root {
        options = options.with_provision_llm_root_account();
    }
    for model in llm_priced_models {
        options = options.with_llm_priced_model(model);
    }
    if let Some(child) = llm_child_session {
        options = options.with_llm_child_session(child);
    }
    if enable_llm_gateway {
        options = options.with_llm_gateway_discover(llm_keypool_config);
    }
    if let Some(path) = wasm_sandbox_host {
        options = options.with_wasm_sandbox_host(path);
    }
    if let Some(path) = tool_registry_manifest {
        options = options.with_tool_registry_manifest(path);
    }
    if let (Some(root), Some(id), Some(namespace), Some(revision)) = (
        workspace_root,
        workspace_id,
        workspace_namespace,
        workspace_revision,
    ) {
        let revision = revision
            .parse::<u64>()
            .ok()
            .and_then(std::num::NonZeroU64::new)
            .ok_or(ParseFailure::Error(
                "--workspace-revision must be a positive integer",
            ))?;
        options = options.with_workspace(nlos_system_control::daemon::WorkspaceMount {
            root,
            workspace: nlos_types::WorkspaceId::from_bytes(decode_hex16(&id)?),
            namespace: nlos_types::NamespaceId::from_bytes(decode_hex16(&namespace)?),
            revision: nlos_types::Generation::new(revision),
        });
    }
    Ok(ParsedArguments { options })
}

#[cfg(feature = "daemon")]
fn decode_hex16(text: &str) -> Result<[u8; 16], ParseFailure> {
    decode_hex_id(text, "workspace id and namespace must be 32 hex characters")
}

#[cfg(feature = "daemon")]
fn parse_llm_child(
    text: &str,
) -> Result<nlos_system_control::daemon::LlmChildSessionSpec, ParseFailure> {
    let mut parts = text.split(':');
    let Some(application) = parts.next() else {
        return Err(ParseFailure::Error("llm child session flag is malformed"));
    };
    let Some(process) = parts.next() else {
        return Err(ParseFailure::Error("llm child session flag is malformed"));
    };
    let Some(generation) = parts.next() else {
        return Err(ParseFailure::Error("llm child session flag is malformed"));
    };
    let Some(session) = parts.next() else {
        return Err(ParseFailure::Error("llm child session flag is malformed"));
    };
    if parts.next().is_some() {
        return Err(ParseFailure::Error("llm child session flag is malformed"));
    }
    let application = decode_hex_id(application, "llm child id must be 32 hex characters")?;
    let process = decode_hex_id(process, "llm child id must be 32 hex characters")?;
    let session = decode_hex_id(session, "llm child id must be 32 hex characters")?;
    if application == [0; 16] || process == [0; 16] || session == [0; 16] {
        return Err(ParseFailure::Error(
            "llm child application, process, and session must be non-zero",
        ));
    }
    let generation = generation
        .parse::<u64>()
        .ok()
        .and_then(std::num::NonZeroU64::new)
        .ok_or(ParseFailure::Error(
            "llm child generation must be a positive integer",
        ))?;
    Ok(nlos_system_control::daemon::LlmChildSessionSpec {
        application: nlos_types::ApplicationId::from_bytes(application),
        process: nlos_types::ProcessId::from_bytes(process),
        process_generation: nlos_types::Generation::new(generation),
        session: nlos_types::SessionId::from_bytes(session),
    })
}

#[cfg(feature = "daemon")]
fn decode_hex_id(text: &str, error: &'static str) -> Result<[u8; 16], ParseFailure> {
    let bytes = text.as_bytes();
    if bytes.len() != 32 {
        return Err(ParseFailure::Error(error));
    }
    let mut decoded = [0_u8; 16];
    for (index, byte) in decoded.iter_mut().enumerate() {
        let high = hex_nibble(bytes[index * 2], error)?;
        let low = hex_nibble(bytes[index * 2 + 1], error)?;
        *byte = (high << 4) | low;
    }
    Ok(decoded)
}

#[cfg(feature = "daemon")]
fn hex_nibble(byte: u8, error: &'static str) -> Result<u8, ParseFailure> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(ParseFailure::Error(error)),
    }
}

/// Waits for SIGINT/SIGTERM on Unix, falling back to Ctrl-C only when a
/// signal handler cannot be installed.
#[cfg(unix)]
async fn wait_for_shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};

    let interrupt = signal(SignalKind::interrupt());
    let terminate = signal(SignalKind::terminate());
    match (interrupt, terminate) {
        (Ok(mut interrupt), Ok(mut terminate)) => {
            tokio::select! {
                _ = interrupt.recv() => {},
                _ = terminate.recv() => {},
            }
        }
        // A signal-handler installation failure must not strand the daemon;
        // falling back to Ctrl-C only is the narrowest degradation.
        (Err(error), _) | (_, Err(error)) => {
            eprintln!("system-control-daemon: signal handler unavailable: {error}");
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}

/// Waits for Ctrl+C (the Windows console control signal). There is no
/// SIGTERM analogue to deliver to a console-less service process, so the
/// console break is the one shutdown source.
#[cfg(windows)]
async fn wait_for_shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(feature = "daemon")]
#[tokio::main]
async fn main() -> ExitCode {
    let parsed = match parsed_arguments() {
        Ok(parsed) => parsed,
        Err(ParseFailure::Help) => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        Err(ParseFailure::Error(reason)) => {
            eprintln!("system-control-daemon: {reason}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let (daemon, endpoints) = match assemble(parsed.options, tokio::runtime::Handle::current()) {
        Ok(assembled) => assembled,
        Err(error) => {
            eprintln!("system-control-daemon: assembly failed: {error}");
            return ExitCode::from(2);
        }
    };
    println!(
        "READY service=system_control root={} auth_socket={} plain_socket={} principal={} operator_root_receipt={} service_caps={} llm_child={}",
        daemon.root.display(),
        daemon.auth_socket_path.display(),
        daemon.plain_socket_path.display(),
        daemon
            .bootstrapped_principal_hex
            .as_deref()
            .unwrap_or("none"),
        daemon.operator_root.as_ref().map_or_else(
            || "none".to_owned(),
            |issuance| { hex(issuance.receipt.receipt_id.as_bytes()) }
        ),
        daemon.service_capability_summary(),
        daemon.llm_child_summary(),
    );

    let stop = Arc::new(AtomicBool::new(false));
    let authenticated = tokio::spawn(serve_authenticated_endpoint(
        Arc::clone(&daemon),
        endpoints.listener_authenticated,
        Arc::clone(&stop),
    ));
    let plain = tokio::spawn(serve_plain_endpoint(
        Arc::clone(&daemon),
        endpoints.listener_plain,
        Arc::clone(&stop),
    ));

    wait_for_shutdown_signal().await;
    stop.store(true, Ordering::Relaxed);
    let _ = authenticated.await;
    let _ = plain.await;
    daemon.stop_worker();
    daemon.stop_materialization();
    // Unix closes its filesystem lifecycle: remove the socket files the
    // binds created. Windows named pipes leave no filesystem artifact —
    // the kernel reclaims the pipe name when the last handle closes.
    #[cfg(unix)]
    {
        let _ = std::fs::remove_file(&daemon.auth_socket_path);
        let _ = std::fs::remove_file(&daemon.plain_socket_path);
    }
    println!("STOPPED service=system_control");
    ExitCode::SUCCESS
}

#[cfg(feature = "daemon")]
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

#[cfg(not(feature = "daemon"))]
fn main() -> ExitCode {
    eprintln!(
        "system-control-daemon: build it with --features daemon to get the \
         resident daemon endpoints"
    );
    ExitCode::from(2)
}
