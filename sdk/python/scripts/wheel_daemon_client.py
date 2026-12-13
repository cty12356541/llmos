"""Out-of-tree consumer launched in a clean venv by verify_wheel_daemon.py."""

from __future__ import annotations

import asyncio
import os
import secrets
import sys
from contextlib import suppress
from dataclasses import asdict
from importlib.metadata import version
from pathlib import Path

from nlos_sdk import (
    ChannelClient,
    ChannelControlError,
    Ed25519Signer,
    ServiceDirectoryClient,
    SessionIdentity,
    connect_authenticated,
)
from nlos_sdk.channel import RETRY_DIRECTIVE_DO_NOT_RETRY, SABI_ERROR_CODE_FENCED


def check(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def check_install() -> None:
    runtime = Path(sys.prefix).resolve()
    check(
        sys.flags.isolated and sys.prefix != sys.base_prefix,
        "expected an isolated venv",
    )
    check(
        runtime.parent == Path.cwd() == Path(__file__).resolve().parent,
        "unexpected work directory",
    )
    loaded = set()
    for name, module in sys.modules.copy().items():
        if name == "nlos_sdk" or name.startswith(("nlos_sdk.", "nlos.sabi.v1.")):
            origin = Path(module.__file__).resolve()
            check(
                origin.is_relative_to(runtime),
                f"unexpected module origin for {name}: {origin}",
            )
            loaded.add(name)
    check(
        {"nlos_sdk", "nlos.sabi.v1.channel_control_pb2"} <= loaded,
        "missing installed modules",
    )
    print(f"nlos-sdk={version('nlos-sdk')} isolated_imports={len(loaded)}", flush=True)


async def exercise(
    endpoint: str, signer: Ed25519Signer, identity: SessionIdentity
) -> str:
    caller = asdict(identity)
    rpc = await connect_authenticated(endpoint, signer, identity.principal_id)
    payload = b"survey-07\tgate\tpending"
    try:
        requirement = ChannelClient.service_requirement()
        binding = await ServiceDirectoryClient(rpc, **caller).negotiate(requirement)
        check(
            binding.candidate.service == requirement.service
            and binding.candidate.version.major == requirement.major,
            "wrong negotiated service",
        )
        client = ChannelClient(rpc, **caller)
        previous = await client.create_channel(4096)
        channel_id = previous.channel_id
        current = await client.rotate_channel(
            channel_id,
            previous.generation,
            expected_fencing_token=previous.fencing_token,
        )
        check(
            current.generation == previous.generation + 1, "generation did not advance"
        )
        before = await client.inspect_queue(channel_id)
        try:
            await client.enqueue(
                channel_id, previous.generation, previous.fencing_token, b"stale"
            )
        except ChannelControlError as error:
            check(
                error.code == SABI_ERROR_CODE_FENCED
                and error.retry == RETRY_DIRECTIVE_DO_NOT_RETRY,
                "expected a non-retryable FENCED response",
            )
        else:
            raise RuntimeError("old generation was accepted")
        check(
            await client.inspect_queue(channel_id) == before,
            "rejected write changed the queue",
        )

        key = secrets.token_bytes(16)
        args = (channel_id, current.generation, current.fencing_token, payload)
        entry = await client.enqueue(*args, idempotency_key=key)
        replay = await client.enqueue(*args, idempotency_key=key)
        check(
            not entry.replayed
            and replay.replayed
            and entry.sequence == replay.sequence,
            "idempotent replay did not return the original sequence",
        )
    finally:
        await rpc.close()

    rpc = await connect_authenticated(endpoint, signer, identity.principal_id)
    try:
        records = await ChannelClient(rpc, **caller).receive(channel_id)
        check(
            len(records) == 1
            and records[0].sequence == entry.sequence
            and records[0].payload == payload
            and records[0].generation == current.generation,
            "unexpected delivery after reconnect",
        )
        return (
            f"PASS service={requirement.service} generation={current.generation} "
            f"stale=FENCED retry=DO_NOT_RETRY sequence={entry.sequence} replayed=1 "
            f"reconnected=1 received={len(records)} bytes={len(payload)}"
        )
    finally:
        await rpc.close()


async def main(binary: str) -> None:
    check_install()
    seed = secrets.token_bytes(32)
    key = Path.cwd() / "identity.seed"
    with open(os.open(key, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as output:
        output.write(seed.hex() + "\n")
    if os.name == "nt":
        base = rf"\\.\pipe\nlos-sdk-{secrets.token_hex(8)}"
        auth, plain = base + "-auth", base + "-plain"
    else:
        auth, plain = str(Path.cwd() / "auth.sock"), str(Path.cwd() / "plain.sock")
    process = await asyncio.create_subprocess_exec(
        binary,
        "--root",
        str(Path.cwd() / "state"),
        "--auth-socket",
        auth,
        "--plain-socket",
        plain,
        "--identity-key-file",
        str(key),
        stdout=asyncio.subprocess.PIPE,
    )
    try:
        line = (await asyncio.wait_for(process.stdout.readline(), timeout=30)).decode()
        check(
            line.startswith("READY service=system_control "),
            "daemon did not report readiness",
        )
        principal = bytes.fromhex(line.split(" principal=", 1)[1].split()[0])
        identity = SessionIdentity.derive(principal)
        async with asyncio.timeout(30):
            result = await exercise(auth, Ed25519Signer(seed), identity)
    finally:
        if process.returncode is None:
            with suppress(ProcessLookupError):
                process.terminate()
        try:
            await asyncio.wait_for(process.wait(), timeout=10)
        except TimeoutError:
            process.kill()
            await process.wait()
            raise
    if os.name != "nt":
        check(process.returncode == 0, f"daemon shutdown returned {process.returncode}")
    print(result)


if __name__ == "__main__":
    asyncio.run(main(sys.argv[1]))
