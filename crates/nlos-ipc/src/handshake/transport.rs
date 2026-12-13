//! ADR-0011 transport wiring: composes the transport-agnostic handshake
//! primitives with the framed platform transport — the Unix-domain socket
//! on Unix and the named pipe on Windows. Both platform streams implement
//! `AsyncRead + AsyncWrite + Unpin`, so [`FramedIo`] frames them with the
//! exact same wire bytes; only transport acquisition (bind/accept/connect)
//! and the endpoint-path byte encoding fed into the channel binding are
//! platform-dispatched.
//!
//! [`authenticated_serve_one`] accepts one connection, runs the
//! OS-credential pre-gate, then the challenge-response handshake, and only
//! then enters the existing [`serve_one`] semantics. [`authenticated_connect`]
//! connects, answers the challenge, and returns a [`FramedIo`] ready for
//! [`LocalRpcClient`](crate::LocalRpcClient) or [`serve_one`].
//!
//! Fail-closed invariants:
//!
//! * Every handshake failure is a typed [`HandshakeError`] and the
//!   connection is dropped before any request byte is dispatched. There is
//!   no session state to clean up.
//! * The one-time nonce is consumed by [`verify_attestation`] *before*
//!   signature verification. A consumed nonce is never returned to the
//!   registry, so a failed handshake burns its nonce by design: a replayed
//!   attestation cannot re-enter verification.
//! * Both ends derive the channel binding from the same endpoint path via
//!   [`endpoint_channel_binding`]; the server verifies against its local
//!   derivation only.
//! * Any frame other than a well-formed attestation received during the
//!   handshake is a typed [`HandshakeError::Schema`] rejection.
//! * The nonce registry is bounded with oldest-first displacement: at
//!   capacity a new challenge evicts the oldest never-consumed nonce, so
//!   repeated half-open handshakes cannot disable the endpoint; a late
//!   attestation for the displaced nonce fails closed as unknown.
//!
//! The server's fresh nonce bytes come from the caller-supplied
//! `next_nonce` generator: this crate deliberately carries no randomness
//! dependency, so production wiring injects an OS-quality RNG and tests
//! inject deterministic generators.

use std::future::Future;
use std::path::Path;
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;

use nlos_identity::IdentityAuthority;
use nlos_schema::{HANDSHAKE_NONCE_BYTES, HANDSHAKE_SIGNATURE_BYTES, ValidatedExchangeRequest};
use nlos_types::PrincipalId;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncWrite};
#[cfg(unix)]
use tokio::net::UnixStream;
#[cfg(windows)]
use tokio::net::windows::named_pipe::NamedPipeClient;

use super::{
    HandshakeError, HandshakeNonceRegistry, VerifiedPrincipalHandshake, attestation_nonce,
    client_attestation, decode_attestation_wire, decode_challenge_wire, encode_attestation_wire,
    encode_challenge_wire, issue_challenge, principal_handshake_message, verify_attestation,
};
#[cfg(unix)]
use crate::unix::UnixListenerAdapter;
#[cfg(windows)]
use crate::windows::NamedPipeListenerAdapter;
use crate::{
    FramedIo, IpcError, OutboundResponse, PeerAuthorizer, PeerIdentity, ServedConnection,
    TransportConfig, serve_connection, serve_one,
};

/// Domain separator keeping endpoint-derived channel bindings distinct from
/// every other SHA-256 domain in the system.
const CHANNEL_BINDING_DOMAIN: &[u8] = b"llmos/ipc-channel-binding/v1";

/// Derives the channel binding both ends of one local endpoint agree on: a
/// domain-separated SHA-256 over the endpoint path bytes. The fixed 32-byte
/// output always satisfies the handshake binding bounds regardless of path
/// length. Callers on both ends must pass the same resolved endpoint path
/// (for example the ServiceDirectory-resolved socket path or pipe name).
///
/// The path bytes keep each platform's native encoding — the raw bytes of
/// the OS string on Unix, the UTF-16 code units of the pipe name on
/// Windows. Both ends of one endpoint always run on the same OS, so the
/// encodings never mix on one wire.
#[must_use]
pub fn endpoint_channel_binding(path: &Path) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(CHANNEL_BINDING_DOMAIN);
    hasher.update(endpoint_path_bytes(path));
    hasher.finalize().into()
}

/// Endpoint-path bytes hashed into the channel binding (see
/// [`endpoint_channel_binding`]).
#[cfg(unix)]
fn endpoint_path_bytes(path: &Path) -> Vec<u8> {
    path.as_os_str().as_bytes().to_vec()
}

/// Endpoint-path bytes hashed into the channel binding (see
/// [`endpoint_channel_binding`]).
#[cfg(windows)]
fn endpoint_path_bytes(path: &Path) -> Vec<u8> {
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_ne_bytes)
        .collect()
}

/// Server-side holder for one authenticated endpoint: the locally derived
/// channel binding plus the one-time nonce registry.
#[derive(Debug)]
pub struct ServerHandshakeContext {
    binding: Vec<u8>,
    nonces: HandshakeNonceRegistry,
}

impl ServerHandshakeContext {
    /// Derives the binding from `endpoint` and creates a registry holding
    /// at most `nonce_capacity` outstanding nonces.
    ///
    /// # Errors
    ///
    /// Returns [`HandshakeError::InvalidConfig`] for a zero capacity.
    pub fn new(endpoint: &Path, nonce_capacity: usize) -> Result<Self, HandshakeError> {
        Ok(Self {
            binding: endpoint_channel_binding(endpoint).to_vec(),
            nonces: HandshakeNonceRegistry::new(nonce_capacity)?,
        })
    }

    #[must_use]
    pub fn binding(&self) -> &[u8] {
        &self.binding
    }

    #[must_use]
    pub const fn nonces(&self) -> &HandshakeNonceRegistry {
        &self.nonces
    }
}

/// Outcome of one [`authenticated_serve_one`] cycle: the principal identity
/// the handshake verified, and the post-handshake serve result.
#[derive(Debug)]
pub struct AuthenticatedServeOutcome {
    verified: VerifiedPrincipalHandshake,
    served: Result<(), IpcError>,
}

impl AuthenticatedServeOutcome {
    #[must_use]
    pub const fn verified(&self) -> &VerifiedPrincipalHandshake {
        &self.verified
    }

    #[must_use = "the served result must be inspected before dropping the outcome"]
    pub const fn served(&self) -> &Result<(), IpcError> {
        &self.served
    }

    pub fn into_parts(self) -> (VerifiedPrincipalHandshake, Result<(), IpcError>) {
        (self.verified, self.served)
    }
}

/// Accepts one connection, authorizes its OS credential pre-gate, runs the
/// challenge-response handshake against the caller's `endpoint_binding`,
/// and then serves exactly one exchange with the existing [`serve_one`]
/// semantics. The authorizer deliberately runs twice: once before the
/// handshake (fail fast, zero nonce side effects) and once inside
/// [`serve_one`] (unchanged existing behavior).
///
/// On any handshake failure the connection is closed and the typed
/// [`HandshakeError`] is returned. The one-time nonce is consumed before
/// signature verification and is never returned to the registry, so failed
/// handshakes burn their nonce by design.
///
/// # Errors
///
/// Fails closed with a typed [`HandshakeError`] for pre-gate denial,
/// challenge/attestation transport failures (including timeouts), schema
/// violations (including any non-attestation frame), wrong or replayed
/// nonces, channel-binding drift, unknown principals, revoked or invalid
/// keys, and bad signatures. The post-handshake serve result is reported in
/// [`AuthenticatedServeOutcome::served`], not as a handshake error.
#[cfg(unix)]
#[allow(clippy::too_many_arguments)]
pub async fn authenticated_serve_one<A, H, F, N>(
    listener: &UnixListenerAdapter,
    config: TransportConfig,
    identity: &IdentityAuthority,
    nonces: &HandshakeNonceRegistry,
    endpoint_binding: &[u8],
    authorizer: &A,
    handler: H,
    next_nonce: N,
    verified_at_ms: u64,
) -> Result<AuthenticatedServeOutcome, HandshakeError>
where
    A: PeerAuthorizer,
    H: FnOnce(ValidatedExchangeRequest) -> F,
    F: Future<Output = Result<OutboundResponse, IpcError>>,
    N: FnMut() -> [u8; HANDSHAKE_NONCE_BYTES],
{
    authenticated_serve_one_with_principal(
        listener,
        config,
        identity,
        nonces,
        endpoint_binding,
        authorizer,
        |_, request| handler(request),
        next_nonce,
        verified_at_ms,
    )
    .await
}

/// Accepts one connection, authorizes its OS credential pre-gate, runs the
/// challenge-response handshake against the caller's `endpoint_binding`,
/// and then serves exactly one exchange with the existing [`serve_one`]
/// semantics. The authorizer deliberately runs twice: once before the
/// handshake (fail fast, zero nonce side effects) and once inside
/// [`serve_one`] (unchanged existing behavior).
///
/// On any handshake failure the connection is closed and the typed
/// [`HandshakeError`] is returned. The one-time nonce is consumed before
/// signature verification and is never returned to the registry, so failed
/// handshakes burn their nonce by design.
///
/// # Errors
///
/// Fails closed with a typed [`HandshakeError`] for pre-gate denial,
/// challenge/attestation transport failures (including timeouts), schema
/// violations (including any non-attestation frame), wrong or replayed
/// nonces, channel-binding drift, unknown principals, revoked or invalid
/// keys, and bad signatures. The post-handshake serve result is reported in
/// [`AuthenticatedServeOutcome::served`], not as a handshake error.
#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
pub async fn authenticated_serve_one<A, H, F, N>(
    listener: &mut NamedPipeListenerAdapter,
    config: TransportConfig,
    identity: &IdentityAuthority,
    nonces: &HandshakeNonceRegistry,
    endpoint_binding: &[u8],
    authorizer: &A,
    handler: H,
    next_nonce: N,
    verified_at_ms: u64,
) -> Result<AuthenticatedServeOutcome, HandshakeError>
where
    A: PeerAuthorizer,
    H: FnOnce(ValidatedExchangeRequest) -> F,
    F: Future<Output = Result<OutboundResponse, IpcError>>,
    N: FnMut() -> [u8; HANDSHAKE_NONCE_BYTES],
{
    authenticated_serve_one_with_principal(
        listener,
        config,
        identity,
        nonces,
        endpoint_binding,
        authorizer,
        |_, request| handler(request),
        next_nonce,
        verified_at_ms,
    )
    .await
}

/// Like [`authenticated_serve_one`], passing the verified connection identity
/// to the handler before dispatch, as [`authenticated_serve_connection`] does.
/// The identity authenticates the connection, not an individual command.
///
/// # Errors
///
/// Same handshake, authorization and transport failures as [`authenticated_serve_one`].
#[allow(clippy::too_many_arguments)]
pub async fn authenticated_serve_one_with_principal<A, H, F, N>(
    #[cfg(unix)] listener: &UnixListenerAdapter,
    #[cfg(windows)] listener: &mut NamedPipeListenerAdapter,
    config: TransportConfig,
    identity: &IdentityAuthority,
    nonces: &HandshakeNonceRegistry,
    endpoint_binding: &[u8],
    authorizer: &A,
    handler: H,
    next_nonce: N,
    verified_at_ms: u64,
) -> Result<AuthenticatedServeOutcome, HandshakeError>
where
    A: PeerAuthorizer,
    H: FnOnce(VerifiedPrincipalHandshake, ValidatedExchangeRequest) -> F,
    F: Future<Output = Result<OutboundResponse, IpcError>>,
    N: FnMut() -> [u8; HANDSHAKE_NONCE_BYTES],
{
    let (stream, peer) = listener.accept(config).await.map_err(transport_failure)?;
    authenticated_exchange(
        stream,
        peer,
        config,
        identity,
        nonces,
        endpoint_binding,
        authorizer,
        handler,
        next_nonce,
        verified_at_ms,
    )
    .await
}

/// Platform-neutral authenticated serving core: the OS credential pre-gate,
/// the challenge-response handshake, and the [`serve_one`] semantics, in
/// exactly that order. Both platform wrappers delegate here after their
/// platform-specific accept, so the handshake bytes and failure order are
/// identical on every platform.
#[allow(clippy::too_many_arguments)]
async fn authenticated_exchange<S, A, H, F, N>(
    stream: S,
    peer: PeerIdentity,
    config: TransportConfig,
    identity: &IdentityAuthority,
    nonces: &HandshakeNonceRegistry,
    endpoint_binding: &[u8],
    authorizer: &A,
    handler: H,
    mut next_nonce: N,
    verified_at_ms: u64,
) -> Result<AuthenticatedServeOutcome, HandshakeError>
where
    S: AsyncRead + AsyncWrite + Unpin,
    A: PeerAuthorizer,
    H: FnOnce(VerifiedPrincipalHandshake, ValidatedExchangeRequest) -> F,
    F: Future<Output = Result<OutboundResponse, IpcError>>,
    N: FnMut() -> [u8; HANDSHAKE_NONCE_BYTES],
{
    authorizer
        .authorize(&peer)
        .map_err(HandshakeError::PeerAuthorization)?;

    let mut framed = FramedIo::new(stream, config);
    let challenge = issue_challenge(nonces, next_nonce())?;
    framed
        .send(&encode_challenge_wire(&challenge)?)
        .await
        .map_err(transport_failure)?;
    let attestation_wire = framed.receive().await.map_err(transport_failure)?;
    let attestation = decode_attestation_wire(&attestation_wire)?;

    // From here the single-use nonce is consumed even if verification then
    // fails; it is intentionally never returned to the registry.
    let verified = verify_attestation(
        identity,
        nonces,
        &attestation,
        endpoint_binding,
        verified_at_ms,
    )?;

    let served = serve_one(framed.into_inner(), config, peer, authorizer, |request| {
        handler(verified, request)
    })
    .await;
    Ok(AuthenticatedServeOutcome { verified, served })
}

/// Outcome of one [`authenticated_serve_connection`] cycle: the principal
/// identity the handshake verified, and the multi-round serve result (rounds
/// served plus how the connection ended, or the typed error that dropped it).
#[derive(Debug)]
pub struct AuthenticatedServeConnectionOutcome {
    verified: VerifiedPrincipalHandshake,
    served: Result<ServedConnection, IpcError>,
}

impl AuthenticatedServeConnectionOutcome {
    #[must_use]
    pub const fn verified(&self) -> &VerifiedPrincipalHandshake {
        &self.verified
    }

    #[must_use = "the served result must be inspected before dropping the outcome"]
    pub const fn served(&self) -> &Result<ServedConnection, IpcError> {
        &self.served
    }

    pub fn into_parts(
        self,
    ) -> (
        VerifiedPrincipalHandshake,
        Result<ServedConnection, IpcError>,
    ) {
        (self.verified, self.served)
    }
}

/// Serves ONE already-accepted authenticated connection with BOUNDED
/// multi-round semantics: the OS credential pre-gate, one challenge-response
/// handshake (exactly the [`authenticated_serve_one`] wire order and
/// fail-closed invariants — the nonce is consumed before signature
/// verification and burned on failure), and then the
/// [`serve_connection`](crate::serve_connection) loop until the client closes
/// or the connection idle timeout expires.
///
/// The handshake runs once per connection; the verified principal is threaded
/// into `handler_factory`, whose returned per-round handler serves every
/// exchange on that connection (the pattern `nlos-wait-control`'s
/// authenticated variant demonstrates: request paths that bind mutation
/// idempotency keys derive them from the connection's verified principal).
///
/// Transport acquisition stays with the caller (a daemon that serves each
/// connection on its own task accepts the platform stream itself), so this
/// function is platform-neutral: one definition, no listener asymmetry.
///
/// # Errors
///
/// Fails closed with a typed [`HandshakeError`] for pre-gate denial,
/// challenge/attestation transport failures (including timeouts), schema
/// violations (including any non-attestation frame), wrong or replayed
/// nonces, channel-binding drift, unknown principals, revoked or invalid
/// keys, and bad signatures. The post-handshake multi-round result is
/// reported in [`AuthenticatedServeConnectionOutcome::served`], not as a
/// handshake error.
#[allow(clippy::too_many_arguments)]
pub async fn authenticated_serve_connection<S, A, HF, H, F, N>(
    stream: S,
    peer: PeerIdentity,
    config: TransportConfig,
    identity: &IdentityAuthority,
    nonces: &HandshakeNonceRegistry,
    endpoint_binding: &[u8],
    authorizer: &A,
    idle_timeout: Duration,
    handler_factory: HF,
    next_nonce: N,
    verified_at_ms: u64,
) -> Result<AuthenticatedServeConnectionOutcome, HandshakeError>
where
    S: AsyncRead + AsyncWrite + Unpin,
    A: PeerAuthorizer,
    HF: FnOnce(VerifiedPrincipalHandshake) -> H,
    H: FnMut(ValidatedExchangeRequest) -> F,
    F: Future<Output = Result<OutboundResponse, IpcError>>,
    N: FnMut() -> [u8; HANDSHAKE_NONCE_BYTES],
{
    authenticated_connection_exchange(
        stream,
        peer,
        config,
        identity,
        nonces,
        endpoint_binding,
        authorizer,
        idle_timeout,
        handler_factory,
        next_nonce,
        verified_at_ms,
    )
    .await
}

/// Platform-neutral multi-round authenticated serving core: the OS credential
/// pre-gate, the challenge-response handshake, and the
/// [`serve_connection`](crate::serve_connection) loop, in exactly that order.
/// The wire bytes and failure order match [`authenticated_exchange`] up to the
/// verified attestation; only the tail differs (bounded rounds instead of one
/// exchange).
#[allow(clippy::too_many_arguments)]
async fn authenticated_connection_exchange<S, A, HF, H, F, N>(
    stream: S,
    peer: PeerIdentity,
    config: TransportConfig,
    identity: &IdentityAuthority,
    nonces: &HandshakeNonceRegistry,
    endpoint_binding: &[u8],
    authorizer: &A,
    idle_timeout: Duration,
    handler_factory: HF,
    mut next_nonce: N,
    verified_at_ms: u64,
) -> Result<AuthenticatedServeConnectionOutcome, HandshakeError>
where
    S: AsyncRead + AsyncWrite + Unpin,
    A: PeerAuthorizer,
    HF: FnOnce(VerifiedPrincipalHandshake) -> H,
    H: FnMut(ValidatedExchangeRequest) -> F,
    F: Future<Output = Result<OutboundResponse, IpcError>>,
    N: FnMut() -> [u8; HANDSHAKE_NONCE_BYTES],
{
    authorizer
        .authorize(&peer)
        .map_err(HandshakeError::PeerAuthorization)?;

    let mut framed = FramedIo::new(stream, config);
    let challenge = issue_challenge(nonces, next_nonce())?;
    framed
        .send(&encode_challenge_wire(&challenge)?)
        .await
        .map_err(transport_failure)?;
    let attestation_wire = framed.receive().await.map_err(transport_failure)?;
    let attestation = decode_attestation_wire(&attestation_wire)?;

    // From here the single-use nonce is consumed even if verification then
    // fails; it is intentionally never returned to the registry.
    let verified = verify_attestation(
        identity,
        nonces,
        &attestation,
        endpoint_binding,
        verified_at_ms,
    )?;

    let handler = handler_factory(verified);
    let served = serve_connection(
        framed.into_inner(),
        config,
        peer,
        authorizer,
        idle_timeout,
        handler,
    )
    .await;
    Ok(AuthenticatedServeConnectionOutcome { verified, served })
}

/// Connects to the Unix socket at `path`, answers the server's challenge on
/// behalf of `principal` by signing the handshake digest through the
/// caller-provided `sign` callback, and returns the framed connection ready
/// for authenticated exchanges.
///
/// The channel binding is derived from `path` via
/// [`endpoint_channel_binding`]; the server must expect the same derivation
/// (see [`ServerHandshakeContext::new`]).
///
/// # Errors
///
/// Fails closed with a typed [`HandshakeError`] for transport failures
/// (including connect/read/write timeouts), malformed or schema-invalid
/// challenges, and signer rejections.
#[cfg(unix)]
pub async fn authenticated_connect<S>(
    path: impl AsRef<Path>,
    config: TransportConfig,
    principal: PrincipalId,
    sign: S,
) -> Result<FramedIo<UnixStream>, HandshakeError>
where
    S: Fn(&[u8; 32]) -> Result<[u8; HANDSHAKE_SIGNATURE_BYTES], HandshakeError>,
{
    let path = path.as_ref();
    let channel_binding = endpoint_channel_binding(path);
    let (stream, _peer) = crate::unix::connect(path, config)
        .await
        .map_err(transport_failure)?;
    answer_challenge(stream, config, principal, &channel_binding, sign).await
}

/// Connects to the named pipe at `path`, answers the server's challenge on
/// behalf of `principal` by signing the handshake digest through the
/// caller-provided `sign` callback, and returns the framed connection ready
/// for authenticated exchanges.
///
/// The channel binding is derived from `path` via
/// [`endpoint_channel_binding`]; the server must expect the same derivation
/// (see [`ServerHandshakeContext::new`]).
///
/// # Errors
///
/// Fails closed with a typed [`HandshakeError`] for transport failures
/// (including connect/read/write timeouts), malformed or schema-invalid
/// challenges, and signer rejections.
#[cfg(windows)]
pub async fn authenticated_connect<S>(
    path: impl AsRef<Path>,
    config: TransportConfig,
    principal: PrincipalId,
    sign: S,
) -> Result<FramedIo<NamedPipeClient>, HandshakeError>
where
    S: Fn(&[u8; 32]) -> Result<[u8; HANDSHAKE_SIGNATURE_BYTES], HandshakeError>,
{
    let path = path.as_ref();
    let channel_binding = endpoint_channel_binding(path);
    let (stream, _peer) = crate::windows::connect(path, config)
        .await
        .map_err(transport_failure)?;
    answer_challenge(stream, config, principal, &channel_binding, sign).await
}

/// Platform-neutral client half of the handshake: receive the challenge,
/// sign the digest through the caller's callback, and send the attestation.
/// Both platform wrappers delegate here after their platform-specific
/// connect, so the handshake bytes and failure order are identical on every
/// platform.
async fn answer_challenge<St, S>(
    stream: St,
    config: TransportConfig,
    principal: PrincipalId,
    channel_binding: &[u8],
    sign: S,
) -> Result<FramedIo<St>, HandshakeError>
where
    St: AsyncRead + AsyncWrite + Unpin,
    S: Fn(&[u8; 32]) -> Result<[u8; HANDSHAKE_SIGNATURE_BYTES], HandshakeError>,
{
    let mut framed = FramedIo::new(stream, config);

    let challenge_wire = framed.receive().await.map_err(transport_failure)?;
    let challenge = decode_challenge_wire(&challenge_wire)?;
    let nonce = attestation_nonce(&challenge.nonce)?;
    let digest = principal_handshake_message(&nonce, principal, channel_binding);
    let signature = sign(&digest)?;
    let attestation = client_attestation(principal, &challenge, channel_binding, signature)?;
    framed
        .send(&encode_attestation_wire(&attestation)?)
        .await
        .map_err(transport_failure)?;
    Ok(framed)
}

fn transport_failure(error: IpcError) -> HandshakeError {
    HandshakeError::Transport(error)
}
