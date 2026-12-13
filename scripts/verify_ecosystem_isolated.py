#!/usr/bin/env python3
"""Build and exercise the four delivery roots without the host source tree.

Run cargo fetch --locked on both workspaces once to warm all target caches.
The repository checkout, host and sealer are not inputs to the copied builds.
No package archive is built, installed, signed or modified by this test.
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

EXAMPLES = Path(__file__).resolve().parents[1] / "examples"
APPS = ("field-survey-app", "knowledge-observatory-app")
DRIVERS = ("mcp-bridge-driver", "openai-compat-driver")
KIT = "ecosystem-driver-kit"


def copy_package(source: Path, dest: Path) -> None:
    # Keep the actual shipping manifests, including inherited driver settings.
    # Copying only src and the manifest also detects include! of host files.
    shutil.copytree(source / "src", dest / "src")
    shutil.copyfile(source / "Cargo.toml", dest / "Cargo.toml")
    if (source / "build.rs").exists():
        shutil.copyfile(source / "build.rs", dest / "build.rs")


def closure(workspace: Path, roots: tuple[str, ...], *, locked: bool,
            offline: bool = True) -> set[tuple[str, str, str | None]]:
    # Include all targets. A platform-specific [patch] can replace a registry
    # dependency with local host code even when declarations look harmless.
    workspace = workspace.resolve(strict=True)
    cmd = ["cargo", "metadata", "--format-version", "1", "--all-features"]
    if locked:
        cmd.append("--locked")
    if offline:
        cmd.append("--offline")
    meta = json.loads(subprocess.check_output(cmd, cwd=workspace))
    packages = {p["id"]: p for p in meta["packages"]}
    edges = {n["id"]: n["dependencies"] for n in meta["resolve"]["nodes"]}
    manifests = {Path(pkg["manifest_path"]).resolve(): key for key, pkg in packages.items()}
    todo = []
    for name in roots:
        key = manifests[workspace / name / "Cargo.toml"]
        if packages[key]["name"] != name:
            raise ValueError(f"manifest does not declare {name}")
        todo.append(key)
    kit = workspace / KIT / "Cargo.toml"
    seen = set()
    graph = set()
    while todo:
        key = todo.pop()
        if key in seen:
            continue
        seen.add(key)
        pkg = packages[key]
        for child in edges[key]:
            dep = packages[child]
            local_kit = (pkg["name"] in DRIVERS and pkg["source"] is None
                         and dep["name"] == KIT and Path(dep["manifest_path"]).resolve() == kit)
            if dep["name"].startswith(("nlos-", "nlos_")) or (
                dep["source"] is None and not local_kit
            ):
                raise ValueError(f"unexpected dependency: {pkg['name']} -> "
                                 f"{dep['name']} ({dep['manifest_path']})")
            todo.append(child)
        graph.add((pkg["name"], pkg["version"], pkg["source"]))
    return graph


def exercise(binary: Path, cases: tuple[tuple[str, str], ...]) -> None:
    def invoke(data: str) -> subprocess.CompletedProcess:
        return subprocess.run([str(binary)], input=data.encode(), cwd=binary.parent,
                              capture_output=True, timeout=20, check=False)

    outputs = set()
    for data, expected in cases:
        result = invoke(data)
        result.check_returncode()
        body, marker, checksum = result.stdout.rpartition(b"sha256=")
        if (not marker or expected.encode() not in body
                or checksum != hashlib.sha256(body).hexdigest().encode() + b"\n"):
            raise ValueError(f"{binary.name}: wrong report or digest")
        outputs.add(result.stdout)
    bad = invoke(cases[0][0] * 2)
    if len(outputs) != len(cases) or bad.returncode != 2 or bad.stdout or not bad.stderr:
        raise ValueError(f"{binary.name}: expected distinct output and rejection of duplicate IDs")
    print(f"{binary.name}: two different reports, both digests verified, duplicates rejected")


def verify() -> None:
    platform = next(line.split()[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host: "))
    with tempfile.TemporaryDirectory(prefix="llmos-examples-") as tmp:
        root = Path(tmp).resolve()
        if EXAMPLES.parent in root.parents:
            raise ValueError("TMPDIR must be outside the checkout")
        shutil.copyfile(EXAMPLES.parent / "rust-toolchain.toml", root / "rust-toolchain.toml")
        target = root / "target"
        env = dict(os.environ, CARGO_TARGET_DIR=str(target))
        for family, members in (("apps", APPS), ("drivers", (*DRIVERS, KIT))):
            source = EXAMPLES / f"ecosystem-{family}"
            dest = root / family
            roots = APPS if family == "apps" else DRIVERS
            original = closure(source, roots, locked=True)
            for name in members:
                copy_package(source / name, dest / name)
            if family == "drivers":
                shutil.copyfile(source / "Cargo.toml", dest / "Cargo.toml")
            else:
                # Both app manifests are standalone. Group them without host
                # siblings and prune only the temporary copy of their lock.
                (dest / "Cargo.toml").write_text(
                    f'[workspace]\nresolver = "3"\nmembers = {json.dumps(members)}\n',
                    encoding="utf-8",
                )
            shutil.copyfile(source / "Cargo.lock", dest / "Cargo.lock")
            if closure(dest, roots, locked=(family == "drivers")) != original:
                raise ValueError(f"{family}: resolved packages changed outside the checkout")
            for action in ("test", "build"):
                subprocess.run(["cargo", action, "--workspace", "--frozen", "--all-features"],
                               cwd=dest, env=env, check=True)
            print(f"{family}: offline build and tests passed ({platform})")

        suffix = ".exe" if os.name == "nt" else ""
        exercise(target / "debug" / (APPS[0] + suffix), (
            ("north\tgate\tissue\tloose hinge\nnorth\tmeter\tok\tstable\n",
             "records=2 routes=1 ok=1 issue=1 pending=0\n"),
            ("南线\tP-42\tpending\t复核阀门\n", "check\tP-42\tpending\t复核阀门\n"),
        ))
        exercise(target / "debug" / (APPS[1] + suffix), (
            ("a\tField\tCheck gate. Safe.\nb\tOps\tGate secure.\n",
             "term\tgate\ta\t1\nterm\tgate\tb\t1\n"),
            ("doc-93\t记录\t已复核。下一步归档。\n", "summary\tdoc-93\t记录\t已复核。\n"),
        ))


if __name__ == "__main__":
    verify()
