"""Thin SABI v1.0 client for ``nlos.sabi.BlobReference``.

ADR-0028 decision 2A (W82-R5): the client deterministically computes the
``mint_input_digest``/``read_input_digest``/``release_input_digest`` input
digests and the ``mint_command_message``/``release_command_message`` signed
preimages byte-for-byte identically to ``blob_model.rs``. The daemon never
signs on a caller's behalf (ADR-0010). ``mint_reference`` and
``release_reference`` require an :class:`Ed25519Signer` and a
:class:`BlobCommandScope` (per call, or configured on the client). A scope
``issued_at_ms`` of ``0`` is resolved to a concrete wall-clock value before
any digest or proof bytes are produced, and that concrete value is what the
wire scope and the hash both carry.
"""

from __future__ import annotations

import hashlib
import hmac
import secrets
from dataclasses import dataclass, field
from typing import Any

from ._client_base import (
    DEFAULT_PROCESS_GENERATION,
    MAX_CONTROL_PAYLOAD_BYTES,
    SabiServiceClientBase,
    SabiServiceError,
    default_deadline_monotonic_ns,
    default_wall_ms,
    require_bounded_str,
    require_bytes_len,
    require_uint,
)
from ._signing import ED25519_SIGNATURE_BYTES, Ed25519Signer
from .common import CommonSemanticsError, MethodSemantics, _ensure_gen_python_path
from .local_rpc import IpcError

_ensure_gen_python_path()

from nlos.sabi.v1 import blob_reference_pb2 as _blob_pb  # noqa: E402

BLOB_REFERENCE_SCHEMA = "nlos.sabi.BlobReference"
BLOB_REFERENCE_MAJOR = 1
BLOB_REFERENCE_MINOR = 0
BLOB_REFERENCE_SERVICE = "blob_reference"

MAX_BLOB_CHUNK_BYTES = 65_408
MAX_BLOB_FRAME_BYTES = MAX_CONTROL_PAYLOAD_BYTES
BLOB_URI_SCHEME = "nlos-blob://"

MINT_REFERENCE_METHOD = "mint_reference"
READ_REFERENCE_METHOD = "read_reference"
RELEASE_REFERENCE_METHOD = "release_reference"

_MUTATION_SEMANTICS = MethodSemantics(side_effecting=True, long_running=False)
_LONG_RUNNING_MUTATION_SEMANTICS = MethodSemantics(
    side_effecting=True, long_running=True
)

_ID_BYTES = 16
_SHA256_BYTES = 32
_U32_MAX = (1 << 32) - 1
_U64_MAX = (1 << 64) - 1


def _require_non_zero_id(field_name: str, value: Any) -> bytes:
    raw = require_bytes_len(field_name, value, _ID_BYTES)
    if not any(raw):
        raise CommonSemanticsError(
            "INVALID_ID",
            f"{field_name} must not be all zeros",
        )
    return raw


def format_blob_uri(reference_id: bytes) -> str:
    """Format a 16-byte ``BlobReference`` ID as an ``nlos-blob://`` URI."""

    raw = _require_non_zero_id("reference_id", reference_id)
    return f"{BLOB_URI_SCHEME}{raw.hex()}"


def parse_blob_uri(uri: str) -> bytes:
    """Parse an ``nlos-blob://<32-hex>`` or ``nlosref://<32-hex>`` URI strictly."""

    if not isinstance(uri, str) or "\0" in uri:
        raise IpcError("INVALID_ARGUMENT", "blob URI must be a valid string")
    if uri.startswith(BLOB_URI_SCHEME):
        hex_part = uri[len(BLOB_URI_SCHEME) :]
    elif uri.startswith("nlosref://"):
        hex_part = uri[len("nlosref://") :]
    else:
        raise IpcError(
            "INVALID_ARGUMENT",
            "blob URI scheme must be nlos-blob:// or nlosref://",
        )
    if (
        len(hex_part) != _ID_BYTES * 2
        or any(ch not in "0123456789abcdefABCDEF" for ch in hex_part)
    ):
        raise IpcError("INVALID_ARGUMENT", "blob URI must contain 32 hex characters")
    raw = bytes.fromhex(hex_part)
    if not any(raw):
        raise IpcError("INVALID_ID", "blob URI reference_id must not be all zeros")
    return raw


@dataclass(frozen=True, slots=True)
class _TrackedToken:
    block_bytes: int
    recipient_principal_id: bytes


@dataclass(frozen=True, slots=True)
class MintReferenceRequest:
    """Typed request parameters for ``BlobReference.mint_reference``."""

    path_handle: str
    file_digest_sha256: bytes
    size_bytes: int
    max_reads: int
    max_chunk_bytes: int
    valid_until_ms: int
    recipient_principal_id: bytes


@dataclass(frozen=True, slots=True)
class MintReferenceResult:
    """Outcome of ``BlobReference.mint_reference``."""

    reference_id: bytes
    minted_at_ms: int
    recipient_principal_id: bytes = b""
    max_chunk_bytes: int = 0

    def to_uri(self) -> str:
        """Render ``reference_id`` as an ``nlos-blob://`` URI."""

        return format_blob_uri(self.reference_id)

    def __repr__(self) -> str:
        return (
            f"MintReferenceResult(reference_id=<{len(self.reference_id)} bytes>, "
            f"minted_at_ms={self.minted_at_ms}, "
            f"max_chunk_bytes={self.max_chunk_bytes})"
        )


@dataclass(frozen=True, slots=True)
class ReadReferenceRequest:
    """Typed request parameters for ``BlobReference.read_reference``."""

    reference_id: bytes
    offset: int
    length_bytes: int


@dataclass(frozen=True, slots=True)
class ReadReferenceResult:
    """Verified chunk returned by ``BlobReference.read_reference``."""

    chunk: bytes = field(repr=False)
    offset: int
    chunk_digest_sha256: bytes = field(repr=False)

    def __repr__(self) -> str:
        # Never expose raw blob bytes or chunk bytes in repr/log formatting.
        return (
            f"ReadReferenceResult(offset={self.offset}, "
            f"chunk_bytes={len(self.chunk)})"
        )

    def __str__(self) -> str:
        return self.__repr__()


@dataclass(frozen=True, slots=True)
class ReleaseReferenceRequest:
    """Typed request parameters for ``BlobReference.release_reference``."""

    reference_id: bytes


@dataclass(frozen=True, slots=True)
class ReleaseReferenceResult:
    """Outcome of ``BlobReference.release_reference``."""

    released: bool


# ---------------------------------------------------------------------------
# ADR-0028 decision 2A: deterministic input digests and signed command
# messages, byte-for-byte aligned with crates/nlos-capability/src/blob_model.rs.
#
# Canonical construction rules mirrored from the Rust reference:
#   * ``field(bytes)`` writes the u64 big-endian byte length followed by the
#     raw bytes (used for variable-length byte fields only);
#   * fixed 16-byte ids and u64 big-endian integers are written raw;
#   * ``scope_fields`` = workspace_id ++ namespace_id ++ revision ++
#     source_capability_id ++ source_generation ++ issued_at_ms;
#   * ``actor_fields`` = principal ++ application ++ process ++
#     process_generation ++ idempotency_key (no length prefixes);
#   * command message = SHA-256("nlos/capability/command/v1" ++ kind ++
#     actor_fields ++ scope_fields ++ request_fields) where kind is the
#     single byte 0x04 (mint) or 0x05 (release);
#   * input digests = SHA-256(domain ++ scope_fields ++ request_fields) for
#     mint/release, resp. SHA-256(domain ++ field(reference_id) ++ offset ++
#     length_bytes) for read; the Ed25519 signature signs the 32-byte command
#     message digest directly (Rust ``verify_strict`` semantics, RFC 8032).
# ---------------------------------------------------------------------------

COMMAND_MESSAGE_DOMAIN = b"nlos/capability/command/v1"
COMMAND_KIND_MINT = 4
COMMAND_KIND_RELEASE = 5
MINT_INPUT_DOMAIN = b"nlos/blob/mint/input/v1"
READ_INPUT_DOMAIN = b"nlos/blob/read/input/v1"
RELEASE_INPUT_DOMAIN = b"nlos/blob/release/input/v1"


@dataclass(frozen=True, slots=True)
class BlobCommandScope:
    """Signer-supplied scope bound into mint/release command proofs (ADR-0028 2A).

    ``workspace_id``/``namespace_id``/``workspace_revision`` pin the workspace
    binding; ``source_capability_id``/``source_capability_generation`` must
    match the daemon-resolved session capability presented in the envelope;
    ``issued_at_ms`` is the signer claim timestamp (checked ``<=`` server wall
    time). Digest helpers hash that integer literally, including zero, the
    same way Rust ``scope_fields`` does. ``issued_at_ms == 0`` is only a
    client sentinel: :func:`resolve_blob_command_scope` substitutes the wall
    clock *before* hashing and the concrete value is written into the proof.
    Retrying callers must reuse that concrete scope. Passing zero again
    samples a new clock and changes the digest. The scope carries no
    authorization weight on its own.
    """

    workspace_id: bytes
    namespace_id: bytes
    workspace_revision: int
    source_capability_id: bytes
    source_capability_generation: int
    issued_at_ms: int = 0


@dataclass(frozen=True, slots=True)
class BlobCommandActor:
    """Authenticated caller identity bound into signed command messages."""

    principal_id: bytes
    application_id: bytes
    process_id: bytes
    process_generation: int


def _u64be(value: int) -> bytes:
    return value.to_bytes(8, "big")


def _validate_scope(scope: BlobCommandScope) -> BlobCommandScope:
    if not isinstance(scope, BlobCommandScope):
        raise CommonSemanticsError(
            "INVALID_COMMAND_SCOPE",
            "command scope must be a BlobCommandScope",
        )
    workspace = require_bytes_len(
        "command_scope.workspace_id", scope.workspace_id, _ID_BYTES
    )
    namespace = require_bytes_len(
        "command_scope.namespace_id", scope.namespace_id, _ID_BYTES
    )
    source = require_bytes_len(
        "command_scope.source_capability_id", scope.source_capability_id, _ID_BYTES
    )
    revision = require_uint(
        "command_scope.workspace_revision",
        scope.workspace_revision,
        minimum=1,
        code="INVALID_GENERATION",
    )
    source_generation = require_uint(
        "command_scope.source_capability_generation",
        scope.source_capability_generation,
        minimum=1,
        code="INVALID_GENERATION",
    )
    issued_at = require_uint(
        "command_scope.issued_at_ms", scope.issued_at_ms, minimum=0
    )
    return BlobCommandScope(
        workspace_id=workspace,
        namespace_id=namespace,
        workspace_revision=revision,
        source_capability_id=source,
        source_capability_generation=source_generation,
        issued_at_ms=issued_at,
    )


def resolve_blob_command_scope(
    scope: BlobCommandScope, *, now_ms: int | None = None
) -> BlobCommandScope:
    """Validate ``scope`` and materialize a concrete ``issued_at_ms``.

    Rust ``scope_fields`` hashes ``issued_at_ms`` as a raw big-endian u64,
    with no sentinel. A zero value means "fill now" only at this client
    boundary: the returned scope is the one mixed into digests, command
    messages, and ``BlobCommandScopeWire``. Callers retrying an operation
    must pass that returned scope (or any scope whose ``issued_at_ms`` is
    already non-zero) so the bytes stay stable.
    """

    validated = _validate_scope(scope)
    if validated.issued_at_ms != 0:
        return validated
    filled = (
        default_wall_ms()
        if now_ms is None
        else require_uint("now_ms", now_ms, minimum=1)
    )
    return BlobCommandScope(
        workspace_id=validated.workspace_id,
        namespace_id=validated.namespace_id,
        workspace_revision=validated.workspace_revision,
        source_capability_id=validated.source_capability_id,
        source_capability_generation=validated.source_capability_generation,
        issued_at_ms=filled,
    )


def _validate_actor(actor: BlobCommandActor) -> BlobCommandActor:
    if not isinstance(actor, BlobCommandActor):
        raise CommonSemanticsError(
            "INVALID_COMMAND_ACTOR",
            "command actor must be a BlobCommandActor",
        )
    generation = require_uint(
        "actor.process_generation",
        actor.process_generation,
        minimum=1,
        code="INVALID_GENERATION",
    )
    return BlobCommandActor(
        principal_id=require_bytes_len("actor.principal_id", actor.principal_id, _ID_BYTES),
        application_id=require_bytes_len(
            "actor.application_id", actor.application_id, _ID_BYTES
        ),
        process_id=require_bytes_len("actor.process_id", actor.process_id, _ID_BYTES),
        process_generation=generation,
    )


def _require_u64(field_name: str, value: int) -> int:
    return require_uint(field_name, value, minimum=0, maximum=_U64_MAX)


def _hash_field(hasher: Any, data: bytes) -> None:
    hasher.update(_u64be(len(data)))
    hasher.update(data)


def _scope_update(hasher: Any, scope: BlobCommandScope) -> None:
    hasher.update(scope.workspace_id)
    hasher.update(scope.namespace_id)
    hasher.update(_u64be(scope.workspace_revision))
    hasher.update(scope.source_capability_id)
    hasher.update(_u64be(scope.source_capability_generation))
    hasher.update(_u64be(scope.issued_at_ms))


def _actor_update(
    hasher: Any, actor: BlobCommandActor, idempotency_key: bytes
) -> None:
    hasher.update(actor.principal_id)
    hasher.update(actor.application_id)
    hasher.update(actor.process_id)
    hasher.update(_u64be(actor.process_generation))
    hasher.update(idempotency_key)


def _validate_mint_request_fields(request: MintReferenceRequest) -> None:
    if not isinstance(request.path_handle, str) or not request.path_handle:
        raise CommonSemanticsError(
            "INVALID_PATH_HANDLE", "mint request path_handle must be a non-empty string"
        )
    require_bytes_len(
        "mint request file_digest_sha256", request.file_digest_sha256, _SHA256_BYTES
    )
    require_bytes_len(
        "mint request recipient_principal_id",
        request.recipient_principal_id,
        _ID_BYTES,
    )
    for name, value in (
        ("size_bytes", request.size_bytes),
        ("max_reads", request.max_reads),
        ("max_chunk_bytes", request.max_chunk_bytes),
        ("valid_until_ms", request.valid_until_ms),
    ):
        _require_u64(f"mint request {name}", value)


def _mint_fields_update(
    hasher: Any, request: MintReferenceRequest, scope: BlobCommandScope
) -> None:
    _scope_update(hasher, scope)
    _hash_field(hasher, request.path_handle.encode("utf-8"))
    _hash_field(hasher, bytes(request.file_digest_sha256))
    _hash_field(hasher, bytes(request.recipient_principal_id))
    for value in (
        request.size_bytes,
        request.max_reads,
        request.max_chunk_bytes,
        request.valid_until_ms,
    ):
        hasher.update(_u64be(value))


def _release_fields_update(
    hasher: Any, request: ReleaseReferenceRequest, scope: BlobCommandScope
) -> None:
    _scope_update(hasher, scope)
    _hash_field(hasher, bytes(request.reference_id))


def _validate_release_request_fields(request: ReleaseReferenceRequest) -> None:
    require_bytes_len(
        "release request reference_id", request.reference_id, _ID_BYTES
    )


def _validate_read_request_fields(request: ReadReferenceRequest) -> None:
    require_bytes_len("read request reference_id", request.reference_id, _ID_BYTES)
    _require_u64("read request offset", request.offset)
    _require_u64("read request length_bytes", request.length_bytes)


def _validate_idempotency_key_bytes(idempotency_key: bytes) -> bytes:
    return require_bytes_len("idempotency_key", idempotency_key, _ID_BYTES)


def mint_input_digest(
    request: MintReferenceRequest, scope: BlobCommandScope
) -> bytes:
    """Compute the canonical ``blob_reference.mint_reference`` input digest.

    Byte-for-byte identical to Rust ``mint_input_digest`` in
    ``crates/nlos-capability/src/blob_model.rs``: SHA-256 over
    ``"nlos/blob/mint/input/v1" ++ scope_fields ++ mint request fields``.
    """

    scope = _validate_scope(scope)
    _validate_mint_request_fields(request)
    hasher = hashlib.sha256()
    hasher.update(MINT_INPUT_DOMAIN)
    _mint_fields_update(hasher, request, scope)
    return hasher.digest()


def read_input_digest(request: ReadReferenceRequest) -> bytes:
    """Compute the canonical ``blob_reference.read_reference`` input digest.

    Byte-for-byte identical to Rust ``read_input_digest``: SHA-256 over
    ``"nlos/blob/read/input/v1" ++ field(reference_id) ++ offset ++
    length_bytes`` (no scope or actor binding).
    """

    _validate_read_request_fields(request)
    hasher = hashlib.sha256()
    hasher.update(READ_INPUT_DOMAIN)
    _hash_field(hasher, bytes(request.reference_id))
    hasher.update(_u64be(request.offset))
    hasher.update(_u64be(request.length_bytes))
    return hasher.digest()


def release_input_digest(
    request: ReleaseReferenceRequest, scope: BlobCommandScope
) -> bytes:
    """Compute the canonical ``blob_reference.release_reference`` input digest.

    Byte-for-byte identical to Rust ``release_input_digest``: SHA-256 over
    ``"nlos/blob/release/input/v1" ++ scope_fields ++ field(reference_id)``.
    """

    scope = _validate_scope(scope)
    _validate_release_request_fields(request)
    hasher = hashlib.sha256()
    hasher.update(RELEASE_INPUT_DOMAIN)
    _release_fields_update(hasher, request, scope)
    return hasher.digest()


def mint_command_message(
    actor: BlobCommandActor,
    idempotency_key: bytes,
    request: MintReferenceRequest,
    scope: BlobCommandScope,
) -> bytes:
    """Compute the 32-byte signed command preimage for ``mint_reference``.

    Byte-for-byte identical to Rust ``mint_command_message`` (command kind
    ``4``): SHA-256 over ``"nlos/capability/command/v1" ++ 0x04 ++
    actor_fields ++ scope_fields ++ mint request fields``. The Ed25519
    signature signs these 32 bytes directly.
    """

    actor = _validate_actor(actor)
    scope = _validate_scope(scope)
    key = _validate_idempotency_key_bytes(idempotency_key)
    _validate_mint_request_fields(request)
    hasher = hashlib.sha256()
    hasher.update(COMMAND_MESSAGE_DOMAIN)
    hasher.update(bytes([COMMAND_KIND_MINT]))
    _actor_update(hasher, actor, key)
    _mint_fields_update(hasher, request, scope)
    return hasher.digest()


def release_command_message(
    actor: BlobCommandActor,
    idempotency_key: bytes,
    request: ReleaseReferenceRequest,
    scope: BlobCommandScope,
) -> bytes:
    """Compute the 32-byte signed command preimage for ``release_reference``.

    Byte-for-byte identical to Rust ``release_command_message`` (command kind
    ``5``) with the same framing as :func:`mint_command_message`.
    """

    actor = _validate_actor(actor)
    scope = _validate_scope(scope)
    key = _validate_idempotency_key_bytes(idempotency_key)
    _validate_release_request_fields(request)
    hasher = hashlib.sha256()
    hasher.update(COMMAND_MESSAGE_DOMAIN)
    hasher.update(bytes([COMMAND_KIND_RELEASE]))
    _actor_update(hasher, actor, key)
    _release_fields_update(hasher, request, scope)
    return hasher.digest()


def _precheck_input_digest(
    method: str, computed: bytes, override: bytes | None
) -> bytes:
    """Fail closed client-side when an explicit digest override mismatches.

    The daemon rejects an empty or wrong ``proposal_or_input_digest_sha256``
    with ``BlobError::BindingMismatch``; this precheck surfaces the same
    contract violation before any bytes cross the wire.
    """

    if len(computed) != _SHA256_BYTES or not any(computed):
        raise CommonSemanticsError(
            "BINDING_MISMATCH",
            f"{method} computed input digest is malformed",
        )
    if override is not None:
        candidate = bytes(override)
        if len(candidate) != _SHA256_BYTES or not hmac.compare_digest(
            candidate, computed
        ):
            raise CommonSemanticsError(
                "BINDING_MISMATCH",
                f"{method} explicit proposal_or_input_digest_sha256 does not match "
                "the deterministically computed input digest",
            )
    return computed


def _scope_wire(scope: BlobCommandScope) -> _blob_pb.BlobCommandScopeWire:
    return _blob_pb.BlobCommandScopeWire(
        workspace_id=scope.workspace_id,
        namespace_id=scope.namespace_id,
        workspace_revision=scope.workspace_revision,
        source_capability_id=scope.source_capability_id,
        source_capability_generation=scope.source_capability_generation,
        issued_at_ms=scope.issued_at_ms,
    )


def _proof_wire(
    scope: BlobCommandScope, signer_principal_id: bytes, signature: bytes
) -> _blob_pb.BlobCommandProofWire:
    return _blob_pb.BlobCommandProofWire(
        scope=_scope_wire(scope),
        signer_principal_id=signer_principal_id,
        signature=signature,
    )


_COMMAND_SIGNER_UNSET = object()


class BlobReferenceError(SabiServiceError):
    """Typed SABI failure returned by ``BlobReference``."""


class BlobReferenceClient(SabiServiceClientBase):
    """High-level SABI client for ``nlos.sabi.BlobReference`` (``v1.0``)."""

    _service_name = BLOB_REFERENCE_SERVICE
    _schema_name = BLOB_REFERENCE_SCHEMA
    _schema_major = BLOB_REFERENCE_MAJOR
    _schema_minor = BLOB_REFERENCE_MINOR
    _max_payload_bytes = MAX_BLOB_FRAME_BYTES
    _error_type = BlobReferenceError

    def __init__(
        self,
        *args: Any,
        command_signer: Ed25519Signer | None = None,
        command_scope: BlobCommandScope | None = None,
        **kwargs: Any,
    ) -> None:
        super().__init__(*args, **kwargs)
        if command_signer is not None and not isinstance(command_signer, Ed25519Signer):
            raise CommonSemanticsError(
                "INVALID_COMMAND_SIGNER",
                "command_signer must be an Ed25519Signer",
            )
        self._command_signer = command_signer
        self._command_scope = (
            None if command_scope is None else _validate_scope(command_scope)
        )
        self._known_tokens: dict[bytes, _TrackedToken] = {}

    @classmethod
    async def connect_authenticated(
        cls,
        endpoint: str,
        *,
        signer: Any,
        principal_id: bytes,
        command_signer: Any = _COMMAND_SIGNER_UNSET,
        command_scope: BlobCommandScope | None = None,
        **kwargs: Any,
    ) -> BlobReferenceClient:
        """Handshake, then default the command signer to that same key.

        Pass ``command_signer=None`` to leave mint/release fail-closed until a
        signer is supplied per call. ``command_scope`` stays unset unless the
        caller provides one; a missing scope still fails closed.
        """

        resolved_signer = (
            signer if command_signer is _COMMAND_SIGNER_UNSET else command_signer
        )
        return await super().connect_authenticated(
            endpoint,
            signer=signer,
            principal_id=principal_id,
            command_signer=resolved_signer,
            command_scope=command_scope,
            **kwargs,
        )

    def _command_actor(self) -> BlobCommandActor:
        return BlobCommandActor(
            principal_id=self._principal_id,
            application_id=self._application_id,
            process_id=self._process_id,
            process_generation=self._process_generation,
        )

    def _bind_command(
        self,
        *,
        command_signer: Ed25519Signer | None,
        command_scope: BlobCommandScope | None,
        allow_missing_command_proof: bool,
        now_ms: int | None,
    ) -> tuple[Ed25519Signer | None, BlobCommandScope | None]:
        signer = self._command_signer if command_signer is None else command_signer
        scope = self._command_scope if command_scope is None else command_scope
        if signer is not None and not isinstance(signer, Ed25519Signer):
            raise CommonSemanticsError(
                "INVALID_COMMAND_SIGNER",
                "command_signer must be an Ed25519Signer",
            )
        resolved_scope = (
            None if scope is None else resolve_blob_command_scope(scope, now_ms=now_ms)
        )
        if not allow_missing_command_proof and (
            signer is None or resolved_scope is None
        ):
            raise CommonSemanticsError(
                "MISSING_COMMAND_PROOF",
                "blob mint/release requires an Ed25519Signer and BlobCommandScope; "
                "pass command_signer and command_scope or configure them on the "
                "client. The daemon never signs on the caller's behalf.",
            )
        return signer, resolved_scope

    def _sign_command(self, signer: Ed25519Signer, message: bytes) -> bytes:
        signature = signer.sign(message)
        if (
            not isinstance(signature, (bytes, bytearray, memoryview))
            or len(signature) != ED25519_SIGNATURE_BYTES
        ):
            raise CommonSemanticsError(
                "INVALID_COMMAND_SIGNATURE",
                "Ed25519 command signature must be 64 bytes",
            )
        return bytes(signature)

    def register_token_metadata(
        self,
        reference_id: bytes,
        *,
        block_bytes: int,
        recipient_principal_id: bytes,
    ) -> None:
        """Record local token metadata so reads verify holder and block alignment."""

        ref = _require_non_zero_id("reference_id", reference_id)
        block = require_uint(
            "block_bytes",
            block_bytes,
            minimum=1,
            maximum=MAX_BLOB_CHUNK_BYTES,
            code="INVALID_CHUNK_SIZE",
        )
        recipient = _require_non_zero_id(
            "recipient_principal_id", recipient_principal_id
        )
        self._known_tokens[ref] = _TrackedToken(
            block_bytes=block,
            recipient_principal_id=recipient,
        )

    async def mint_reference(
        self,
        path_handle: str,
        file_digest_sha256: bytes,
        size_bytes: int,
        *,
        max_reads: int = 1,
        max_chunk_bytes: int = MAX_BLOB_CHUNK_BYTES,
        valid_until_ms: int | None = None,
        recipient_principal_id: bytes | None = None,
        idempotency_key: bytes | None = None,
        deadline_monotonic_ns: int | None = None,
        correlation_id: bytes | None = None,
        command_signer: Ed25519Signer | None = None,
        command_scope: BlobCommandScope | None = None,
        proposal_or_input_digest_sha256: bytes | None = None,
        allow_missing_command_proof: bool = False,
        now_ms: int | None = None,
        retry_of: Exception | None = None,
    ) -> MintReferenceResult:
        """Mint a holder-bound read-only ``BlobReference`` token.

        Fills ``proposal_or_input_digest_sha256`` from
        :func:`mint_input_digest` and attaches a ``command_proof`` over
        :func:`mint_command_message`. Missing signer or scope fails closed
        unless ``allow_missing_command_proof`` is set for a negative test.
        """

        if recipient_principal_id is None:
            raise CommonSemanticsError(
                "MISSING_RECIPIENT_PRINCIPAL",
                "BlobReference.mint_reference requires a 16-byte recipient_principal_id",
            )
        resolved_recipient = _require_non_zero_id(
            "recipient_principal_id", recipient_principal_id
        )
        resolved_path = require_bounded_str(
            "path_handle", path_handle, max_bytes=4096
        )
        resolved_digest = require_bytes_len(
            "file_digest_sha256",
            file_digest_sha256,
            _SHA256_BYTES,
            code="INVALID_DIGEST",
        )
        resolved_size = require_uint("size_bytes", size_bytes, minimum=0)
        resolved_max_reads = require_uint(
            "max_reads", max_reads, minimum=1, maximum=_U32_MAX
        )
        if isinstance(max_chunk_bytes, bool) or not isinstance(max_chunk_bytes, int):
            raise IpcError("INVALID_CHUNK_SIZE", "max_chunk_bytes must be an integer")
        if max_chunk_bytes <= 0:
            raise IpcError(
                "INVALID_CHUNK_SIZE",
                "max_chunk_bytes must be at least 1",
            )
        if max_chunk_bytes > MAX_BLOB_CHUNK_BYTES:
            raise IpcError(
                "FRAME_TOO_LARGE",
                f"max_chunk_bytes={max_chunk_bytes} exceeds MAX_BLOB_CHUNK_BYTES "
                f"({MAX_BLOB_CHUNK_BYTES})",
            )

        resolved_valid_until = (
            default_wall_ms() + 60_000
            if valid_until_ms is None
            else require_uint("valid_until_ms", valid_until_ms, minimum=1)
        )
        resolved_key = (
            secrets.token_bytes(_ID_BYTES)
            if idempotency_key is None
            else _require_non_zero_id("idempotency_key", idempotency_key)
        )
        resolved_deadline = (
            default_deadline_monotonic_ns()
            if deadline_monotonic_ns is None
            else deadline_monotonic_ns
        )

        signer, scope = self._bind_command(
            command_signer=command_signer,
            command_scope=command_scope,
            allow_missing_command_proof=allow_missing_command_proof,
            now_ms=now_ms,
        )
        mint_request = MintReferenceRequest(
            path_handle=resolved_path,
            file_digest_sha256=resolved_digest,
            size_bytes=resolved_size,
            max_reads=resolved_max_reads,
            max_chunk_bytes=max_chunk_bytes,
            valid_until_ms=resolved_valid_until,
            recipient_principal_id=resolved_recipient,
        )
        proof = None
        input_digest = b""
        if scope is not None:
            input_digest = _precheck_input_digest(
                MINT_REFERENCE_METHOD,
                mint_input_digest(mint_request, scope),
                proposal_or_input_digest_sha256,
            )
            if signer is not None:
                proof = _proof_wire(
                    scope,
                    self._principal_id,
                    self._sign_command(
                        signer,
                        mint_command_message(
                            self._command_actor(),
                            resolved_key,
                            mint_request,
                            scope,
                        ),
                    ),
                )
        elif proposal_or_input_digest_sha256 is not None:
            input_digest = require_bytes_len(
                "proposal_or_input_digest_sha256",
                proposal_or_input_digest_sha256,
                _SHA256_BYTES,
                code="INVALID_PROPOSAL_DIGEST",
            )
        msg = _blob_pb.MintReferenceRequest(
            schema=self._new_schema_identity(),
            path_handle=resolved_path,
            file_digest_sha256=resolved_digest,
            size_bytes=resolved_size,
            max_reads=resolved_max_reads,
            max_chunk_bytes=max_chunk_bytes,
            valid_until_ms=resolved_valid_until,
            recipient_principal_id=resolved_recipient,
        )
        if proof is not None:
            msg.command_proof.CopyFrom(proof)
        payload, _ = await self._call(
            MINT_REFERENCE_METHOD,
            msg.SerializeToString(),
            _LONG_RUNNING_MUTATION_SEMANTICS,
            idempotency_key=resolved_key,
            deadline_monotonic_ns=resolved_deadline,
            require_deadline=True,
            correlation_id=correlation_id,
            proposal_or_input_digest_sha256=input_digest,
            retry_of=retry_of,
        )
        res = self._parse_result(
            _blob_pb.MintReferenceResult, payload, MINT_REFERENCE_METHOD
        )
        ref_id = bytes(res.reference_id)
        if len(ref_id) != _ID_BYTES or not any(ref_id):
            raise IpcError(
                "COMPATIBILITY",
                "BlobReference.mint_reference returned malformed reference_id",
            )
        self._known_tokens[ref_id] = _TrackedToken(
            block_bytes=max_chunk_bytes,
            recipient_principal_id=resolved_recipient,
        )
        return MintReferenceResult(
            reference_id=ref_id,
            minted_at_ms=int(res.minted_at_ms),
            recipient_principal_id=resolved_recipient,
            max_chunk_bytes=max_chunk_bytes,
        )

    async def read_reference(
        self,
        reference_id: bytes,
        offset: int = 0,
        length_bytes: int = MAX_BLOB_CHUNK_BYTES,
        *,
        block_bytes: int | None = None,
        expected_holder_principal_id: bytes | None = None,
        idempotency_key: bytes | None = None,
        deadline_monotonic_ns: int = 0,
        correlation_id: bytes | None = None,
        proposal_or_input_digest_sha256: bytes | None = None,
        retry_of: Exception | None = None,
    ) -> ReadReferenceResult:
        """Read and SHA-256 verify one aligned blob chunk within the 64 KiB frame cap.

        Always sends the canonical :func:`read_input_digest`. An explicit
        digest that does not match fails closed before the call.
        """

        resolved_ref = _require_non_zero_id("reference_id", reference_id)
        resolved_offset = require_uint("offset", offset, minimum=0)
        resolved_length = require_uint(
            "length_bytes",
            length_bytes,
            minimum=1,
            maximum=MAX_BLOB_CHUNK_BYTES,
            code="INVALID_CHUNK_SIZE",
        )

        tracked = self._known_tokens.get(resolved_ref)
        expected_holder = (
            _require_non_zero_id(
                "expected_holder_principal_id", expected_holder_principal_id
            )
            if expected_holder_principal_id is not None
            else (tracked.recipient_principal_id if tracked is not None else None)
        )
        if expected_holder is not None and not hmac.compare_digest(
            self._principal_id, expected_holder
        ):
            raise CommonSemanticsError(
                "HOLDER_MISMATCH",
                "caller principal does not match blob reference recipient_principal_id",
            )

        resolved_block = (
            require_uint(
                "block_bytes",
                block_bytes,
                minimum=1,
                maximum=MAX_BLOB_CHUNK_BYTES,
                code="INVALID_CHUNK_SIZE",
            )
            if block_bytes is not None
            else (tracked.block_bytes if tracked is not None else None)
        )
        if resolved_block is not None and resolved_offset % resolved_block != 0:
            raise IpcError(
                "UNALIGNED_OFFSET",
                f"offset={resolved_offset} must align to block_bytes={resolved_block}",
            )

        resolved_key = (
            secrets.token_bytes(_ID_BYTES)
            if idempotency_key is None
            else _require_non_zero_id("idempotency_key", idempotency_key)
        )
        read_request = ReadReferenceRequest(
            reference_id=resolved_ref,
            offset=resolved_offset,
            length_bytes=resolved_length,
        )
        input_digest = _precheck_input_digest(
            READ_REFERENCE_METHOD,
            read_input_digest(read_request),
            proposal_or_input_digest_sha256,
        )
        msg = _blob_pb.ReadReferenceRequest(
            schema=self._new_schema_identity(),
            reference_id=resolved_ref,
            offset=resolved_offset,
            length_bytes=resolved_length,
        )
        payload, _ = await self._call(
            READ_REFERENCE_METHOD,
            msg.SerializeToString(),
            _MUTATION_SEMANTICS,
            idempotency_key=resolved_key,
            deadline_monotonic_ns=deadline_monotonic_ns,
            correlation_id=correlation_id,
            proposal_or_input_digest_sha256=input_digest,
            retry_of=retry_of,
        )
        res = self._parse_result(
            _blob_pb.ReadReferenceResult, payload, READ_REFERENCE_METHOD
        )
        chunk = bytes(res.chunk)
        if int(res.offset) != resolved_offset:
            raise IpcError(
                "COMPATIBILITY",
                f"BlobReference.read_reference returned offset={res.offset}, "
                f"expected {resolved_offset}",
            )
        if (
            len(chunk) > MAX_BLOB_CHUNK_BYTES
            or len(chunk) > resolved_length
            or (resolved_block is not None and len(chunk) > resolved_block)
        ):
            raise IpcError(
                "FRAME_TOO_LARGE",
                f"BlobReference.read_reference chunk has {len(chunk)} bytes, "
                f"exceeding permitted bound",
            )
        digest = bytes(res.chunk_digest_sha256)
        if len(digest) != _SHA256_BYTES:
            raise IpcError(
                "COMPATIBILITY",
                "BlobReference.read_reference returned malformed chunk_digest_sha256",
            )
        computed = hashlib.sha256(chunk).digest()
        if not hmac.compare_digest(computed, digest):
            # Never format raw chunk or digest bytes into exception messages.
            raise IpcError(
                "INTEGRITY_ERROR",
                f"blob chunk SHA-256 verification failed at offset={resolved_offset} "
                f"(chunk_bytes={len(chunk)})",
            )
        return ReadReferenceResult(
            chunk=chunk,
            offset=int(res.offset),
            chunk_digest_sha256=digest,
        )

    async def release_reference(
        self,
        reference_id: bytes,
        *,
        idempotency_key: bytes | None = None,
        deadline_monotonic_ns: int = 0,
        correlation_id: bytes | None = None,
        command_signer: Ed25519Signer | None = None,
        command_scope: BlobCommandScope | None = None,
        proposal_or_input_digest_sha256: bytes | None = None,
        allow_missing_command_proof: bool = False,
        now_ms: int | None = None,
        retry_of: Exception | None = None,
    ) -> ReleaseReferenceResult:
        """Explicitly release a previously minted ``BlobReference`` token.

        Fills ``proposal_or_input_digest_sha256`` from
        :func:`release_input_digest` and attaches a ``command_proof`` over
        :func:`release_command_message`. Missing signer or scope fails closed
        unless ``allow_missing_command_proof`` is set for a negative test.
        """

        resolved_ref = _require_non_zero_id("reference_id", reference_id)
        resolved_key = (
            secrets.token_bytes(_ID_BYTES)
            if idempotency_key is None
            else _require_non_zero_id("idempotency_key", idempotency_key)
        )
        signer, scope = self._bind_command(
            command_signer=command_signer,
            command_scope=command_scope,
            allow_missing_command_proof=allow_missing_command_proof,
            now_ms=now_ms,
        )
        release_request = ReleaseReferenceRequest(reference_id=resolved_ref)
        proof = None
        input_digest = b""
        if scope is not None:
            input_digest = _precheck_input_digest(
                RELEASE_REFERENCE_METHOD,
                release_input_digest(release_request, scope),
                proposal_or_input_digest_sha256,
            )
            if signer is not None:
                proof = _proof_wire(
                    scope,
                    self._principal_id,
                    self._sign_command(
                        signer,
                        release_command_message(
                            self._command_actor(),
                            resolved_key,
                            release_request,
                            scope,
                        ),
                    ),
                )
        elif proposal_or_input_digest_sha256 is not None:
            input_digest = require_bytes_len(
                "proposal_or_input_digest_sha256",
                proposal_or_input_digest_sha256,
                _SHA256_BYTES,
                code="INVALID_PROPOSAL_DIGEST",
            )
        msg = _blob_pb.ReleaseReferenceRequest(
            schema=self._new_schema_identity(),
            reference_id=resolved_ref,
        )
        if proof is not None:
            msg.command_proof.CopyFrom(proof)
        payload, _ = await self._call(
            RELEASE_REFERENCE_METHOD,
            msg.SerializeToString(),
            _MUTATION_SEMANTICS,
            idempotency_key=resolved_key,
            deadline_monotonic_ns=deadline_monotonic_ns,
            correlation_id=correlation_id,
            proposal_or_input_digest_sha256=input_digest,
            retry_of=retry_of,
        )
        res = self._parse_result(
            _blob_pb.ReleaseReferenceResult, payload, RELEASE_REFERENCE_METHOD
        )
        self._known_tokens.pop(resolved_ref, None)
        return ReleaseReferenceResult(released=bool(res.released))


__all__ = [
    "BLOB_REFERENCE_MAJOR",
    "BLOB_REFERENCE_MINOR",
    "BLOB_REFERENCE_SCHEMA",
    "BLOB_REFERENCE_SERVICE",
    "BLOB_URI_SCHEME",
    "BlobCommandActor",
    "BlobCommandScope",
    "BlobReferenceClient",
    "BlobReferenceError",
    "DEFAULT_PROCESS_GENERATION",
    "MAX_BLOB_CHUNK_BYTES",
    "MAX_BLOB_FRAME_BYTES",
    "MINT_REFERENCE_METHOD",
    "MintReferenceRequest",
    "MintReferenceResult",
    "READ_REFERENCE_METHOD",
    "RELEASE_REFERENCE_METHOD",
    "ReadReferenceRequest",
    "ReadReferenceResult",
    "ReleaseReferenceRequest",
    "ReleaseReferenceResult",
    "format_blob_uri",
    "mint_command_message",
    "mint_input_digest",
    "parse_blob_uri",
    "read_input_digest",
    "release_command_message",
    "release_input_digest",
    "resolve_blob_command_scope",
]
