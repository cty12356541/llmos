#!/usr/bin/env python3
"""Build the local SDK wheel and test it against a real daemon, entirely offline.

Run with Python 3.11+, pip 22.3+, setuptools and wheel available to the builder.
Supply a local directory with wheels for the dependencies in pyproject.toml,
including their transitive dependencies for this interpreter and platform.

    python -I -B sdk/python/scripts/verify_wheel_daemon.py \
        --daemon target/debug/system-control-daemon --wheelhouse /path/to/wheels
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import venv
from pathlib import Path

SDK = Path(__file__).resolve().parents[1]
REPO = SDK.parents[1]


def isolated_env(work: Path) -> dict[str, str]:
    # No inherited Python search paths, proxy settings, model configuration or credentials.
    env = {
        key: os.environ[key] for key in ("SystemRoot", "WINDIR") if key in os.environ
    }
    env.update(
        PATH=os.defpath,
        HOME=str(work),
        USERPROFILE=str(work),
        TMPDIR=str(work),
        TEMP=str(work),
        TMP=str(work),
        PIP_CONFIG_FILE=os.devnull,
    )
    return env


def verify(daemon: Path, wheelhouse: Path, work: Path) -> None:
    if work.is_relative_to(REPO):
        raise RuntimeError("verification directory must be outside the repository")
    env = isolated_env(work)
    builder = [
        sys.executable,
        "-I",
        "-B",
        "-m",
        "pip",
        "--isolated",
        "--disable-pip-version-check",
        "--no-cache-dir",
    ]
    # setuptools discovers the namespace at ../../gen/python. Stage both
    # inputs together so its build files never touch the developer checkout.
    with tempfile.TemporaryDirectory(dir=work) as staging:
        source = Path(staging) / "sdk" / "python"
        source.mkdir(parents=True)
        for filename in ("pyproject.toml", "README.md"):
            shutil.copyfile(SDK / filename, source / filename)
        ignore = shutil.ignore_patterns("__pycache__", "*.pyc")
        shutil.copytree(SDK / "nlos_sdk", source / "nlos_sdk", ignore=ignore)
        shutil.copytree(
            REPO / "gen/python/nlos", Path(staging) / "gen/python/nlos", ignore=ignore
        )
        # Fix the zip entry timestamps so two local builds can be compared.
        subprocess.run(
            [
                *builder,
                "wheel",
                "--no-index",
                "--no-build-isolation",
                "--no-deps",
                "--wheel-dir",
                str(work),
                str(source),
            ],
            env={**env, "SOURCE_DATE_EPOCH": "315532800"},
            cwd=work,
            check=True,
            timeout=120,
        )

    (wheel,) = work.glob("nlos_sdk-*.whl")
    runtime = work / "runtime"
    venv.create(runtime, with_pip=False, symlinks=os.name != "nt")
    python = runtime / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    subprocess.run(
        [
            *builder,
            "--python",
            str(python),
            "install",
            "--no-index",
            "--only-binary=:all:",
            "--no-compile",
            "--find-links",
            str(wheelhouse),
            str(wheel),
        ],
        env=env,
        cwd=work,
        check=True,
        timeout=120,
    )
    with wheel.open("rb") as archive:
        checksum = hashlib.file_digest(archive, "sha256").hexdigest()
    print(f"wheel={wheel.name} sha256={checksum}", flush=True)
    client = work / "client.py"
    shutil.copyfile(Path(__file__).with_name("wheel_daemon_client.py"), client)
    executable = work / (
        "system-control-daemon.exe" if os.name == "nt" else "system-control-daemon"
    )
    shutil.copy2(daemon, executable)
    subprocess.run(
        [str(python), "-I", "-B", str(client), str(executable)],
        cwd=work,
        env=env,
        check=True,
        timeout=90,
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--daemon", required=True, type=Path, help="built system-control-daemon"
    )
    parser.add_argument(
        "--wheelhouse", required=True, type=Path, help="offline dependency wheels"
    )
    args = parser.parse_args()
    if not args.daemon.is_file() or not args.wheelhouse.is_dir():
        parser.error("expected an executable file and a wheel directory")
    # Keep Unix domain socket paths short, including on macOS.
    with tempfile.TemporaryDirectory(
        prefix="nlos-ipc-", dir=None if os.name == "nt" else "/tmp"
    ) as tmp:
        verify(args.daemon.resolve(), args.wheelhouse.resolve(), Path(tmp).resolve())


if __name__ == "__main__":
    main()
