"""ADR-0028 2A/3A client wiring: canonical digests, command proofs, child selectors.

Digest hex constants were computed by the Rust functions in
``crates/nlos-capability/src/blob_model.rs`` (``mint_input_digest``,
``mint_command_message``, ``read_input_digest``, ``release_input_digest``,
``release_command_message``) for the fixed actor, scope, and requests below.
"""

from __future__ import annotations

import hashlib
import sys
import unittest
from pathlib import Path

_SDK_PY = str(Path(__file__).resolve().parents[1])
if _SDK_PY not in sys.path:
    sys.path.insert(0, _SDK_PY)

from nacl.signing import VerifyKey  # noqa: E402

from nlos_sdk import (  # noqa: E402
    BlobCommandActor,
    BlobCommandScope,
    BlobReferenceClient,
    ChildBudgetReceipt,
    CommonSemanticsError,
    Ed25519Signer,
    IpcError,
    LlmGatewayClient,
    LlmUsage,
    child_budget_receipt,
    default_deadline_monotonic_ns,
    mint_command_message,
    mint_input_digest,
    normalize_child_budget_selectors,
    read_input_digest,
    release_command_message,
    release_input_digest,
    resolve_blob_command_scope,
)
from nlos_sdk.common import _ensure_gen_python_path  # noqa: E402

_ensure_gen_python_path()

from nlos.sabi.v1 import blob_reference_pb2 as _blob_pb  # noqa: E402
from nlos.sabi.v1 import envelope_pb2 as _env_pb  # noqa: E402
from nlos.sabi.v1 import llm_gateway_pb2 as _llm_pb  # noqa: E402

_EPOCH = (
    Path(__file__).resolve().parents[3]
    / "schema/golden/epochs/v1.1-int-20261121"
)

# Rust blob_model.rs output for _VECTOR_SCOPE / _VECTOR_ACTOR / _VECTOR_KEY.
_MINT_INPUT = bytes.fromhex(
    "a20f5b25f67fb709b2bbd675dfc02bbaa12937c6874bf8aed3905fad7f3a1e18"
)
_MINT_CMD = bytes.fromhex(
    "b9be877f841bb68d49c652ccf7974a5093087c8729c2a0aee0ddfa890f542f33"
)
_MINT_INPUT_ISSUED0 = bytes.fromhex(
    "290c6adf38e6abe64ea0dab09d34b27c6fd47d8c50a9429de0e580ae0f8a343e"
)
_READ_INPUT = bytes.fromhex(
    "12fbb8b03395e6d63931697544f91e7d7217078373890f213b005fe66d6ab218"
)
_RELEASE_INPUT = bytes.fromhex(
    "0745311daea504b671c54a6d5dc6eff8742b34531bc7b5203cbf91bff4bcafe9"
)
_RELEASE_CMD = bytes.fromhex(
    "1cfc687335477ccd943c597d948a80f960d08c9165d5038d79dae13a631ce326"
)
_RELEASE_INPUT_ISSUED0 = bytes.fromhex(
    "e35483e18a6dae7ac1ac06b1cfbf6a86800827726179cc6b3b70e069a8caa41f"
)

_ISSUED_AT = 1_799_999_999_000
_VECTOR_KEY = b"\x21" * 16


def _id(byte: int) -> bytes:
    return bytes([byte]) * 16


def _vector_scope(issued_at_ms: int = _ISSUED_AT) -> BlobCommandScope:
    return BlobCommandScope(
        workspace_id=_id(0x51),
        namespace_id=_id(0x52),
        workspace_revision=7,
        source_capability_id=_id(0x53),
        source_capability_generation=3,
        issued_at_ms=issued_at_ms,
    )


def _vector_actor() -> BlobCommandActor:
    return BlobCommandActor(
        principal_id=_id(0x54),
        application_id=_id(0x11),
        process_id=_id(0x12),
        process_generation=1,
    )


def _mint_request():
    from nlos_sdk.blob_reference import MintReferenceRequest

    return MintReferenceRequest(
        path_handle="voice/fixture.wav",
        file_digest_sha256=b"\x33" * 32,
        size_bytes=70_000,
        max_reads=4,
        max_chunk_bytes=65_408,
        valid_until_ms=1_800_000_000_000,
        recipient_principal_id=_id(0x22),
    )


def _release_request():
    from nlos_sdk.blob_reference import ReleaseReferenceRequest

    return ReleaseReferenceRequest(reference_id=_id(0x61))


def _read_request():
    from nlos_sdk.blob_reference import ReadReferenceRequest

    return ReadReferenceRequest(reference_id=_id(0x61), offset=16, length_bytes=32)


def _epoch_bytes(name: str) -> bytes:
    return bytes.fromhex((_EPOCH / name).read_text(encoding="utf-8").strip())


def _blob_schema() -> _env_pb.SchemaIdentity:
    return _env_pb.SchemaIdentity(name="nlos.sabi.BlobReference", major=1)


def _llm_schema() -> _env_pb.SchemaIdentity:
    return _env_pb.SchemaIdentity(name="nlos.sabi.LlmGateway", major=1)


def _accept(req: _env_pb.ExchangeRequest, payload: bytes) -> _env_pb.ExchangeResponse:
    resp = _env_pb.ExchangeResponse()
    resp.envelope.schema.CopyFrom(
        _env_pb.SchemaIdentity(name="nlos.sabi.Envelope", major=1, minor=1)
    )
    resp.envelope.request_id = req.envelope.request_id
    resp.envelope.service = req.envelope.service
    resp.envelope.method = req.envelope.method
    resp.envelope.payload = payload
    ctx = resp.envelope.response_context
    ctx.correlation_id = req.envelope.request_context.correlation_id
    ctx.receipts.add().receipt_id = _id(0x44)
    return resp


class DigestParityTests(unittest.TestCase):
    def test_python_digests_match_rust_vectors(self) -> None:
        scope = _vector_scope()
        actor = _vector_actor()
        mint = _mint_request()
        release = _release_request()
        self.assertEqual(mint_input_digest(mint, scope), _MINT_INPUT)
        self.assertEqual(
            mint_command_message(actor, _VECTOR_KEY, mint, scope), _MINT_CMD
        )
        self.assertEqual(read_input_digest(_read_request()), _READ_INPUT)
        self.assertEqual(release_input_digest(release, scope), _RELEASE_INPUT)
        self.assertEqual(
            release_command_message(actor, _VECTOR_KEY, release, scope),
            _RELEASE_CMD,
        )

    def test_issued_at_zero_is_hashed_literally_until_resolved(self) -> None:
        literal = _vector_scope(0)
        self.assertEqual(
            mint_input_digest(_mint_request(), literal), _MINT_INPUT_ISSUED0
        )
        self.assertEqual(
            release_input_digest(_release_request(), literal),
            _RELEASE_INPUT_ISSUED0,
        )
        resolved = resolve_blob_command_scope(literal, now_ms=_ISSUED_AT)
        self.assertEqual(resolved.issued_at_ms, _ISSUED_AT)
        self.assertEqual(mint_input_digest(_mint_request(), resolved), _MINT_INPUT)
        again = resolve_blob_command_scope(resolved, now_ms=_ISSUED_AT + 50)
        self.assertEqual(again.issued_at_ms, _ISSUED_AT)
        other = resolve_blob_command_scope(literal, now_ms=_ISSUED_AT + 50)
        self.assertNotEqual(
            mint_input_digest(_mint_request(), other),
            mint_input_digest(_mint_request(), resolved),
        )


class BlobClientWireTests(unittest.IsolatedAsyncioTestCase):
    def _client(self, signer: Ed25519Signer | None) -> BlobReferenceClient:
        return BlobReferenceClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x54),
            application_id=_id(0x11),
            process_id=_id(0x12),
            process_generation=1,
            command_signer=signer,
            command_scope=_vector_scope(),
        )

    async def test_mint_read_release_fill_digest_and_proof(self) -> None:
        seed = bytes(range(32))
        signer = Ed25519Signer(seed)
        seen: list[_env_pb.ExchangeRequest] = []

        async def exchange(request: _env_pb.ExchangeRequest) -> _env_pb.ExchangeResponse:
            seen.append(request)
            method = request.envelope.method
            if method == "mint_reference":
                payload = _blob_pb.MintReferenceResult(
                    schema=_blob_schema(),
                    reference_id=_id(0x61),
                    minted_at_ms=100,
                ).SerializeToString()
            elif method == "read_reference":
                chunk = b"\x10\x20"
                payload = _blob_pb.ReadReferenceResult(
                    schema=_blob_schema(),
                    chunk=chunk,
                    offset=16,
                    chunk_digest_sha256=hashlib.sha256(chunk).digest(),
                ).SerializeToString()
            else:
                payload = _blob_pb.ReleaseReferenceResult(
                    schema=_blob_schema(), released=True
                ).SerializeToString()
            return _accept(request, payload)

        client = self._client(signer)
        client._exchange = exchange  # type: ignore[method-assign]
        minted = await client.mint_reference(
            "voice/fixture.wav",
            b"\x33" * 32,
            70_000,
            max_reads=4,
            max_chunk_bytes=65_408,
            valid_until_ms=1_800_000_000_000,
            recipient_principal_id=_id(0x22),
            idempotency_key=_VECTOR_KEY,
            deadline_monotonic_ns=default_deadline_monotonic_ns(),
        )
        self.assertEqual(minted.reference_id, _id(0x61))
        # The mint recipient is 0x22 while the signer principal is 0x54, matching
        # the Rust vector. Read from an untracked client so the holder check does
        # not reject that split before the digest is attached.
        reader = BlobReferenceClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x22),
            application_id=_id(0x11),
            process_id=_id(0x12),
        )
        reader._exchange = exchange  # type: ignore[method-assign]
        await reader.read_reference(_id(0x61), offset=16, length_bytes=32)
        await client.release_reference(_id(0x61), idempotency_key=_VECTOR_KEY)

        mint_env = seen[0].envelope
        self.assertEqual(mint_env.request_context.proposal_or_input_digest_sha256, _MINT_INPUT)
        mint_msg = _blob_pb.MintReferenceRequest.FromString(mint_env.payload)
        self.assertTrue(mint_msg.HasField("command_proof"))
        proof = mint_msg.command_proof
        self.assertEqual(proof.signer_principal_id, _id(0x54))
        self.assertEqual(proof.scope.issued_at_ms, _ISSUED_AT)
        self.assertEqual(proof.signature, signer.sign(_MINT_CMD))
        VerifyKey(signer.public_key).verify(_MINT_CMD, proof.signature)

        read_env = seen[1].envelope
        self.assertEqual(read_env.request_context.proposal_or_input_digest_sha256, _READ_INPUT)

        release_env = seen[2].envelope
        self.assertEqual(
            release_env.request_context.proposal_or_input_digest_sha256, _RELEASE_INPUT
        )
        release_msg = _blob_pb.ReleaseReferenceRequest.FromString(release_env.payload)
        self.assertEqual(release_msg.command_proof.signature, signer.sign(_RELEASE_CMD))
        VerifyKey(signer.public_key).verify(_RELEASE_CMD, release_msg.command_proof.signature)

    async def test_zero_issued_at_is_filled_before_the_digest(self) -> None:
        signer = Ed25519Signer(bytes(range(32)))
        seen: list[_env_pb.ExchangeRequest] = []

        async def exchange(request: _env_pb.ExchangeRequest) -> _env_pb.ExchangeResponse:
            seen.append(request)
            payload = _blob_pb.MintReferenceResult(
                schema=_blob_schema(),
                reference_id=_id(0x61),
                minted_at_ms=100,
            ).SerializeToString()
            return _accept(request, payload)

        client = BlobReferenceClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x54),
            application_id=_id(0x11),
            process_id=_id(0x12),
            command_signer=signer,
        )
        client._exchange = exchange  # type: ignore[method-assign]
        await client.mint_reference(
            "voice/fixture.wav",
            b"\x33" * 32,
            70_000,
            max_reads=4,
            max_chunk_bytes=65_408,
            valid_until_ms=1_800_000_000_000,
            recipient_principal_id=_id(0x22),
            idempotency_key=_VECTOR_KEY,
            deadline_monotonic_ns=default_deadline_monotonic_ns(),
            command_scope=_vector_scope(0),
            now_ms=_ISSUED_AT,
        )
        env = seen[0].envelope
        self.assertEqual(env.request_context.proposal_or_input_digest_sha256, _MINT_INPUT)
        self.assertNotEqual(
            env.request_context.proposal_or_input_digest_sha256, _MINT_INPUT_ISSUED0
        )
        minted = _blob_pb.MintReferenceRequest.FromString(env.payload)
        self.assertEqual(minted.command_proof.scope.issued_at_ms, _ISSUED_AT)

    async def test_missing_signer_fails_closed_and_override_must_match(self) -> None:
        client = BlobReferenceClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x54),
            application_id=_id(0x11),
            process_id=_id(0x12),
        )
        called = False

        async def exchange(request: _env_pb.ExchangeRequest) -> _env_pb.ExchangeResponse:
            nonlocal called
            called = True
            return _accept(request, b"")

        client._exchange = exchange  # type: ignore[method-assign]
        with self.assertRaises(CommonSemanticsError) as missing:
            await client.mint_reference(
                "voice/fixture.wav",
                b"\x33" * 32,
                70_000,
                max_reads=4,
                max_chunk_bytes=65_408,
                valid_until_ms=1_800_000_000_000,
                recipient_principal_id=_id(0x22),
                idempotency_key=_VECTOR_KEY,
                deadline_monotonic_ns=default_deadline_monotonic_ns(),
                command_scope=_vector_scope(),
            )
        self.assertEqual(missing.exception.code, "MISSING_COMMAND_PROOF")
        self.assertFalse(called)

        signer = Ed25519Signer(bytes(range(32)))
        signed = self._client(signer)
        signed._exchange = exchange  # type: ignore[method-assign]
        with self.assertRaises(CommonSemanticsError) as mismatch:
            await signed.mint_reference(
                "voice/fixture.wav",
                b"\x33" * 32,
                70_000,
                max_reads=4,
                max_chunk_bytes=65_408,
                valid_until_ms=1_800_000_000_000,
                recipient_principal_id=_id(0x22),
                idempotency_key=_VECTOR_KEY,
                deadline_monotonic_ns=default_deadline_monotonic_ns(),
                proposal_or_input_digest_sha256=b"\x01" * 32,
            )
        self.assertEqual(mismatch.exception.code, "BINDING_MISMATCH")
        self.assertFalse(called)

    async def test_allow_missing_proof_omits_signature_but_keeps_digest(self) -> None:
        seen: list[_env_pb.ExchangeRequest] = []

        async def exchange(request: _env_pb.ExchangeRequest) -> _env_pb.ExchangeResponse:
            seen.append(request)
            payload = _blob_pb.ReleaseReferenceResult(
                schema=_blob_schema(), released=True
            ).SerializeToString()
            return _accept(request, payload)

        client = BlobReferenceClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x54),
            application_id=_id(0x11),
            process_id=_id(0x12),
            command_scope=_vector_scope(),
        )
        client._exchange = exchange  # type: ignore[method-assign]
        released = await client.release_reference(
            _id(0x61),
            idempotency_key=_VECTOR_KEY,
            allow_missing_command_proof=True,
        )
        self.assertTrue(released.released)
        env = seen[0].envelope
        self.assertEqual(env.request_context.proposal_or_input_digest_sha256, _RELEASE_INPUT)
        message = _blob_pb.ReleaseReferenceRequest.FromString(env.payload)
        self.assertFalse(message.HasField("command_proof"))


class LlmChildSelectorTests(unittest.IsolatedAsyncioTestCase):
    async def test_attenuate_matches_golden_selectors_and_leaves_digest_empty(self) -> None:
        seen: list[_env_pb.ExchangeRequest] = []
        golden_request = _epoch_bytes(
            "nlos.sabi.LlmGateway.AttenuateBudgetRequest-child-selectors-v1.1.hex"
        )
        golden_result = _epoch_bytes(
            "nlos.sabi.LlmGateway.AttenuateBudgetResult-binding-receipt-v1.1.hex"
        )

        async def exchange(request: _env_pb.ExchangeRequest) -> _env_pb.ExchangeResponse:
            seen.append(request)
            return _accept(request, golden_result)

        client = LlmGatewayClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x54),
            application_id=_id(0x11),
            process_id=_id(0x12),
        )
        client._exchange = exchange  # type: ignore[method-assign]
        result = await client.attenuate_budget(
            LlmUsage(
                api_calls=100,
                prompt_tokens=200_000,
                completion_tokens=50_000,
                total_tokens=250_000,
                cost_microcredits=1_500_000,
            ),
            valid_until_ms=1_800_000_000_000,
            child_process_id=_id(0x71),
            child_session_id=_id(0x72),
            child_principal_id=_id(0x73),
            idempotency_key=_VECTOR_KEY,
            deadline_monotonic_ns=default_deadline_monotonic_ns(),
        )
        env = seen[0].envelope
        self.assertEqual(env.payload, golden_request)
        self.assertEqual(env.request_context.proposal_or_input_digest_sha256, b"")
        self.assertEqual(result.child_account_id, _id(0x74))
        self.assertEqual(result.child_binding_digest, b"\x75" * 32)
        self.assertEqual(
            child_budget_receipt(result),
            ChildBudgetReceipt(
                child_account_id=_id(0x74),
                child_binding_digest=b"\x75" * 32,
            ),
        )
        decoded = _llm_pb.AttenuateBudgetResult.FromString(golden_result)
        self.assertEqual(decoded.child_account_id, result.child_account_id)

    async def test_bad_selector_and_bad_receipt_fail_closed(self) -> None:
        client = LlmGatewayClient(
            "/tmp/nlos-adr0028-unused.sock",
            principal_id=_id(0x54),
            application_id=_id(0x11),
            process_id=_id(0x12),
        )

        async def exchange(request: _env_pb.ExchangeRequest) -> _env_pb.ExchangeResponse:
            bad = _llm_pb.AttenuateBudgetResult(
                schema=_llm_schema(),
                granted_limit=_llm_pb.LlmUsageWire(total_tokens=1),
                valid_until_ms=1,
                child_account_id=b"\x01" * 15,
            )
            return _accept(request, bad.SerializeToString())

        client._exchange = exchange  # type: ignore[method-assign]
        with self.assertRaises(CommonSemanticsError) as bad_id:
            await client.attenuate_budget(
                LlmUsage(total_tokens=1),
                child_process_id=b"\x71" * 15,
                idempotency_key=_VECTOR_KEY,
                deadline_monotonic_ns=default_deadline_monotonic_ns(),
            )
        self.assertEqual(bad_id.exception.code, "INVALID_ID")
        with self.assertRaises(IpcError) as bad_receipt:
            await client.attenuate_budget(
                LlmUsage(total_tokens=1),
                idempotency_key=_VECTOR_KEY,
                deadline_monotonic_ns=default_deadline_monotonic_ns(),
            )
        self.assertEqual(bad_receipt.exception.code, "COMPATIBILITY")
        self.assertEqual(
            normalize_child_budget_selectors().child_process_id, b""
        )


if __name__ == "__main__":
    unittest.main()
