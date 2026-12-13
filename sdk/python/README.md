# `nlos-sdk` — NLOS Python SABI SDK

Python client SDK for NLOS SABI local RPC (`LocalRpcClient`), trusted-bootstrap `ServiceDirectoryClient` negotiation, and common request/response metadata validation (`validate_request_context`, `validate_response_context`).

## Installation

Install in editable mode from an NLOS repository checkout so external applications can import `nlos_sdk` (and generated `nlos.sabi.v1.*` protobuf bindings under `<repo_root>/gen/python`) without manual `sys.path.insert` hacks:

```bash
pip install -e sdk/python
```

Or with `uv`:

```bash
uv pip install -e sdk/python
# Or inside an external project's pyproject.toml / uv environment:
uv add --editable /path/to/llmos/sdk/python
```

When imported from an editable repository checkout, `nlos_sdk` automatically resolves `<repo_root>/gen/python` on `sys.path` if `nlos.sabi.v1` is not already installed.

## Wheel Distribution (L-012)

The wheel embeds the generated `nlos.sabi.v1.*` bindings straight from the pinned buf output (`buf.build/protocolbuffers/python:v33.4`) via a multi-root `[tool.setuptools.packages.find]`, so an installed wheel needs no source checkout:

```bash
python3 sdk/python/scripts/verify_wheel.py   # build → zero-drift parity vs gen/ → fresh-venv import chain
```

Notes:

- The `where` roots are resolved relative to `sdk/python/pyproject.toml`; wheels must be built from a repository checkout, and only the wheel format is supported (an sdist cannot carry the out-of-tree `gen/python` root).
- `protobuf` is pinned to `==6.33.4`, matching the generator pinned in `buf.gen.yaml` and `requirements-schema.txt`; the generated `_pb2.py` runtime check rejects older runtimes.

## Test a wheel against a local daemon

Run this from the repository root in Bash on macOS or Linux, or Git Bash on
Windows. Use the repository's Rust toolchain and Python 3.11+ with `venv` and
pip 22.3+. CI uses Python 3.13. Set `PYTHON` to select a specific interpreter.
Cargo and `pip download` may need network access during preparation.

```bash
(
  set -e
  cargo build --locked -p nlos-system-control --features daemon --bin system-control-daemon
  scratch="$(mktemp -d)"
  trap 'rm -rf -- "$scratch"' EXIT
  requirements=sdk/python/scripts/requirements-verify.txt
  builder="$scratch/builder"
  wheels="$scratch/wheels"
  interpreter="${PYTHON:-python3}"
  py="$builder/bin/python"
  daemon="${CARGO_TARGET_DIR:-target}/debug/system-control-daemon"
  if [[ "$OSTYPE" == msys* ]]; then
    interpreter="${PYTHON:-python}"
    py="$builder/Scripts/python.exe"
    daemon="$daemon.exe"
  fi
  "$interpreter" -I -B -m venv "$builder"
  "$py" -I -B -m pip download --only-binary=:all: -d "$wheels" -r "$requirements"
  "$py" -I -B -m pip install --no-index --find-links "$wheels" -r "$requirements"
  "$py" -I -B sdk/python/scripts/verify_wheel_daemon.py --daemon "$daemon" --wheelhouse "$wheels"
)
```

The fresh builder installs all pinned dependencies, including `packaging`.
The verifier builds the SDK offline from a temporary source copy and installs
only local wheels into a separate environment outside the checkout.
The [client](scripts/wheel_daemon_client.py) authenticates with a fresh test
identity, negotiates the channel service, rejects a stale write, retries a
write with the same key and reconnects. Expect `replayed=1 reconnected=1
received=1 bytes=22`. A missing dependency fails the installation. Temporary
state, the test key, both environments and the downloaded wheels are removed
on exit. The caller's Python environment and Cargo build outputs are retained.

This checks a local development build. Registry distribution, other services
and recovery after a daemon restart require separate tests.

## Windows Event Loop Requirement (`ProactorEventLoop`)

On Windows (`sys.platform == "win32"`), NLOS local IPC uses Windows Named Pipes (`\\.\pipe\...`), which require `asyncio.ProactorEventLoop` (`create_pipe_connection`).

- Python 3.8+ on Windows defaults to `WindowsProactorEventLoopPolicy()`.
- If a host framework or test runner overrides the event loop policy to `WindowsSelectorEventLoopPolicy()` / `SelectorEventLoop`, `LocalRpcClient.connect()` will fail fast with `IpcError("UNSUPPORTED_PLATFORM", ...)` naming the active loop class.
- Restore the proactor policy before starting the loop:

```python
import asyncio
import sys

if sys.platform == "win32":
    asyncio.set_event_loop_policy(asyncio.WindowsProactorEventLoopPolicy())
```
