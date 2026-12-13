#!/usr/bin/env python3
"""Stage E E7 (W81-E7A, [ROAD-E-001]) Reproducible Upgrade Matrix Runner.

Mechanically verifies:
1. Pre-run SHA-256 and byte-length snapshot of all 16 committed sealed `N-1`
   baseline files across the 2 third-party multi-component Applications
   (`knowledge-observatory-app`, `field-survey-app`) and 2 third-party userland
   Drivers (`mcp-bridge-driver`, `openai-compat-driver`).
2. Cross-check of every frozen `v1.0.0.nlos-pkg` and `v1.1.0.nlos-pkg` against
   its committed `.v1.0.0.store-seal.txt` governance seal (`artifact = ...` and
   `# artifact = ...` lines) and canonical frozen digest table.
3. ADR-0027 §2.4 dependency isolation. Follow Cargo's local path edges from
   each delivered app and driver, including aliases and workspace dependencies.
   The sealer and host harnesses are separate from the delivered packages.
4. Execution of the detached standalone Cargo upgrade gate workspace:
   `cargo test --locked --manifest-path tests/stage_e_road_e001_upgrade_gate/Cargo.toml`
5. Post-run SHA-256 and byte-length snapshot equality (`pre == post`,
   `zero_recompile_verified == True`): 0 bytes modified, recompiled, or
   re-signed across all 16 sealed `N-1` baseline files.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from types import ModuleType
from typing import Any


def _load_ecosystem_audit() -> ModuleType:
    # CI also loads this runner by file under an arbitrary module name.
    # The dependency gate must come from this checkout in every invocation.
    path = Path(__file__).resolve().with_name("verify_ecosystem_isolated.py")
    spec = importlib.util.spec_from_file_location("_road_e001_ecosystem_audit", path)
    if spec is None or spec.loader is None:
        raise ImportError(f"cannot load ecosystem audit from {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_audit = _load_ecosystem_audit()
APPS, DRIVERS, closure = _audit.APPS, _audit.DRIVERS, _audit.closure

GATE_MANIFEST_REL = "tests/stage_e_road_e001_upgrade_gate/Cargo.toml"

# Adding unit tests to the host must not mask a missing or ignored upgrade case.
REQUIRED_TESTS = {
    "step_a_frozen_n1_baseline_seals_certifications_and_cas_promotions_verify",
    "step_c_kabi_internal_refactor_insulates_frozen_n1_sabi_wire_responses",
    "step_c_compat_ver_002_rejects_unknown_major_critical_ext_and_tombstones_while_preserving_unknown_fields",
    "h7_adversarial_tampered_frozen_package_and_forged_certification_fail_closed",
    "h7_ecosystem_manifests_remain_free_of_private_kernel_crate_dependencies",
    "manifest_audit::rejects_private_app_and_driver_edges_but_ignores_unrelated_host_members",
    "manifest_audit::rejects_resolved_registry_patches_on_native_and_other_targets",
    "metering::tests::invalid_stream_usage_and_arithmetic_overflow_never_charge",
    "metering::tests::metered_completions_charge_fail_closed_and_replay_idempotently",
    "metering::tests::every_host_budget_dimension_denies_without_mutation",
    "full_road_e001_n1_to_n_zero_recompile_cross_version_upgrade_chain",
}


def missing_cases(stdout: str) -> list[str]:
    passed = set(re.findall(r"^test (\S+) \.\.\. ok$", stdout, re.MULTILINE))
    return sorted(REQUIRED_TESTS - passed)

FROZEN_SAMPLES: tuple[dict[str, Any], ...] = (
    {
        "label": "knowledge-observatory-app",
        "kind": "application",
        "sample_dir": "examples/ecosystem-apps/knowledge-observatory-app",
        "v1_0_0_pkg": (
            "examples/ecosystem-apps/knowledge-observatory-app/sealed/"
            "knowledge-observatory-app.v1.0.0.nlos-pkg"
        ),
        "v1_0_0_sha256": "690c4e296bf3b0bedd56b17592064c04e3eac8defcf14d4d1e988e0daf4602d5",
        "v1_0_0_bytes": 2538,
        "v1_1_0_pkg": (
            "examples/ecosystem-apps/knowledge-observatory-app/sealed/"
            "knowledge-observatory-app.v1.1.0.nlos-pkg"
        ),
        "v1_1_0_sha256": "0bc978a23cc62571503bdd939aef6be76f692b5f2d61e26bb227cb0398191985",
        "v1_1_0_bytes": 2828,
        "certify_json": (
            "examples/ecosystem-apps/knowledge-observatory-app/sealed/"
            "knowledge-observatory-app.v1.0.0.certify.json"
        ),
        "store_seal": (
            "examples/ecosystem-apps/knowledge-observatory-app/sealed/"
            "knowledge-observatory-app.v1.0.0.store-seal.txt"
        ),
    },
    {
        "label": "field-survey-app",
        "kind": "application",
        "sample_dir": "examples/ecosystem-apps/field-survey-app",
        "v1_0_0_pkg": (
            "examples/ecosystem-apps/field-survey-app/sealed/"
            "field-survey-app.v1.0.0.nlos-pkg"
        ),
        "v1_0_0_sha256": "4e529d61239bec8bf289993fd7294991207842fc77620ed7cefa0f19f9d1c4eb",
        "v1_0_0_bytes": 2341,
        "v1_1_0_pkg": (
            "examples/ecosystem-apps/field-survey-app/sealed/"
            "field-survey-app.v1.1.0.nlos-pkg"
        ),
        "v1_1_0_sha256": "59f219d130fd1845c9d307e6e2e799ca11dbf8e1fe3d05b5f663e16d292111c2",
        "v1_1_0_bytes": 2618,
        "certify_json": (
            "examples/ecosystem-apps/field-survey-app/sealed/"
            "field-survey-app.v1.0.0.certify.json"
        ),
        "store_seal": (
            "examples/ecosystem-apps/field-survey-app/sealed/"
            "field-survey-app.v1.0.0.store-seal.txt"
        ),
    },
    {
        "label": "mcp-bridge-driver",
        "kind": "driver",
        "sample_dir": "examples/ecosystem-drivers/mcp-bridge-driver",
        "v1_0_0_pkg": (
            "examples/ecosystem-drivers/mcp-bridge-driver/sealed/"
            "mcp-bridge-driver.v1.0.0.nlos-pkg"
        ),
        "v1_0_0_sha256": "6bff8ec8aeaff6d478eabbb6dbca97e062660fb711b719ff13ec9c67ec1fe83d",
        "v1_0_0_bytes": 2327,
        "v1_1_0_pkg": (
            "examples/ecosystem-drivers/mcp-bridge-driver/sealed/"
            "mcp-bridge-driver.v1.1.0.nlos-pkg"
        ),
        "v1_1_0_sha256": "9a6ec0ebb328a5064b8781a7996f87cffb64dd35b1e6acf2fab8c52881fa525b",
        "v1_1_0_bytes": 2778,
        "certify_json": (
            "examples/ecosystem-drivers/mcp-bridge-driver/sealed/"
            "mcp-bridge-driver.v1.0.0.certify.json"
        ),
        "store_seal": (
            "examples/ecosystem-drivers/mcp-bridge-driver/sealed/"
            "mcp-bridge-driver.v1.0.0.store-seal.txt"
        ),
    },
    {
        "label": "openai-compat-driver",
        "kind": "driver",
        "sample_dir": "examples/ecosystem-drivers/openai-compat-driver",
        "v1_0_0_pkg": (
            "examples/ecosystem-drivers/openai-compat-driver/sealed/"
            "openai-compat-driver.v1.0.0.nlos-pkg"
        ),
        "v1_0_0_sha256": "db0d93d156dd07f6efc937b891dfc97bf9b363aeb0c28081382d22e1e68be0e1",
        "v1_0_0_bytes": 2080,
        "v1_1_0_pkg": (
            "examples/ecosystem-drivers/openai-compat-driver/sealed/"
            "openai-compat-driver.v1.1.0.nlos-pkg"
        ),
        "v1_1_0_sha256": "0467b105904b8b013524c880eef32d33d1fc7fe3f13a661dd6fadfb41940de09",
        "v1_1_0_bytes": 2413,
        "certify_json": (
            "examples/ecosystem-drivers/openai-compat-driver/sealed/"
            "openai-compat-driver.v1.0.0.certify.json"
        ),
        "store_seal": (
            "examples/ecosystem-drivers/openai-compat-driver/sealed/"
            "openai-compat-driver.v1.0.0.store-seal.txt"
        ),
    },
)

# No standalone Rust SDK has been approved inside the host crate tree.
# The two example tooling packages and the test host are never delivery inputs.
HOST_PATHS = (
    "crates",
    "examples/ecosystem-apps/n1-baseline-sealer",
    "examples/ecosystem-apps/ecosystem-app-host",
    "tests/stage_e_road_e001_upgrade_gate",
)

TEST_RESULT_RE = re.compile(
    r"test result:\s+(ok|FAILED)\.\s+(\d+)\s+passed;\s+(\d+)\s+failed;\s+(\d+)\s+ignored;"
)


def repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


def all_sealed_relative_paths() -> list[str]:
    paths: list[str] = []
    for sample in FROZEN_SAMPLES:
        paths.append(sample["v1_0_0_pkg"])
        paths.append(sample["v1_1_0_pkg"])
        paths.append(sample["certify_json"])
        paths.append(sample["store_seal"])
    return paths


def sha256_file(path: Path) -> tuple[str, int]:
    data = path.read_bytes()
    return hashlib.sha256(data).hexdigest(), len(data)


def capture_sealed_snapshot(
    root: Path, rel_paths: list[str] | None = None
) -> dict[str, dict[str, Any]]:
    target_paths = rel_paths if rel_paths is not None else all_sealed_relative_paths()
    snapshot: dict[str, dict[str, Any]] = {}
    for rel in target_paths:
        full = root / rel
        if not full.is_file():
            raise FileNotFoundError(f"missing sealed N-1 baseline file: {rel}")
        digest, size_bytes = sha256_file(full)
        snapshot[rel] = {"sha256": digest, "bytes": size_bytes}
    return snapshot


def parse_store_seal_artifacts(seal_text: str) -> list[dict[str, Any]]:
    """Parses both `artifact = ...` and `# artifact = ...` lines in `.store-seal.txt`."""
    entries: list[dict[str, Any]] = []
    for raw_line in seal_text.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        if line.startswith("#"):
            uncommented = line.lstrip("#").strip()
            if uncommented.startswith("artifact =") or uncommented.startswith("artifact="):
                line = uncommented
            else:
                continue
        if not (line.startswith("artifact =") or line.startswith("artifact=")):
            continue
        _, rhs = line.split("=", 1)
        fields: dict[str, str] = {}
        for token in rhs.strip().split():
            if "=" in token:
                k, v = token.split("=", 1)
                fields[k.strip()] = v.strip()
            elif "path" not in fields:
                fields["path"] = token.strip()
        if "path" not in fields or "sha256" not in fields or "bytes" not in fields:
            raise ValueError(f"malformed artifact seal line: {raw_line!r}")
        entries.append(
            {
                "path": fields["path"].replace("\\", "/"),
                "sha256": fields["sha256"].lower(),
                "bytes": int(fields["bytes"]),
                "tree": fields.get("tree", ""),
            }
        )
    if len(entries) < 2:
        raise ValueError(
            f"expected >= 2 artifact lines (v1.0.0 + v1.1.0) in store-seal.txt, found {len(entries)}"
        )
    return entries


def verify_seals_against_snapshot(
    root: Path,
    snapshot: dict[str, dict[str, Any]],
    samples: tuple[dict[str, Any], ...] = FROZEN_SAMPLES,
) -> list[str]:
    """Cross-checks `.store-seal.txt` and frozen digest constants against `snapshot`."""
    errors: list[str] = []
    for sample in samples:
        seal_rel = sample["store_seal"]
        seal_path = root / seal_rel
        if not seal_path.is_file():
            errors.append(f"missing store seal file: {seal_rel}")
            continue
        try:
            parsed_artifacts = parse_store_seal_artifacts(
                seal_path.read_text(encoding="utf-8")
            )
        except Exception as exc:  # noqa: BLE001
            errors.append(f"{seal_rel}: failed to parse seal ({exc})")
            continue

        by_path = {item["path"]: item for item in parsed_artifacts}
        for ver_key, sha_key, bytes_key in (
            ("v1_0_0_pkg", "v1_0_0_sha256", "v1_0_0_bytes"),
            ("v1_1_0_pkg", "v1_1_0_sha256", "v1_1_0_bytes"),
        ):
            pkg_rel = sample[ver_key]
            expected_sha = sample[sha_key]
            expected_bytes = sample[bytes_key]
            snap_entry = snapshot.get(pkg_rel)
            if snap_entry is None:
                errors.append(f"snapshot missing {pkg_rel}")
                continue
            if snap_entry["sha256"] != expected_sha or snap_entry["bytes"] != expected_bytes:
                errors.append(
                    f"frozen baseline mismatch on {pkg_rel}: "
                    f"expected ({expected_sha}, {expected_bytes}B), "
                    f"got ({snap_entry['sha256']}, {snap_entry['bytes']}B)"
                )
            seal_item = by_path.get(pkg_rel)
            if seal_item is None:
                errors.append(f"{seal_rel} missing artifact entry for {pkg_rel}")
                continue
            if (
                seal_item["sha256"] != snap_entry["sha256"]
                or seal_item["bytes"] != snap_entry["bytes"]
            ):
                errors.append(
                    f"{seal_rel} digest mismatch on {pkg_rel}: "
                    f"seal=({seal_item['sha256']}, {seal_item['bytes']}B) != "
                    f"disk=({snap_entry['sha256']}, {snap_entry['bytes']}B)"
                )
    return errors


def verify_zero_drift(
    pre: dict[str, dict[str, Any]], post: dict[str, dict[str, Any]]
) -> list[str]:
    drifted: list[str] = []
    all_keys = sorted(set(pre.keys()) | set(post.keys()))
    for key in all_keys:
        if key not in pre or key not in post:
            drifted.append(key)
            continue
        if pre[key] != post[key]:
            drifted.append(key)
    return drifted


def _cargo_member(manifest: Path) -> dict[str, Any]:
    """Use Cargo's expanded declarations without downloading registry packages."""
    proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline",
         "--locked", "--manifest-path", str(manifest)],
        capture_output=True, encoding="utf-8", check=False,
    )
    if proc.returncode:
        raise ValueError(f"Cargo metadata failed for {manifest}: {proc.stderr.strip()}")
    for package in json.loads(proc.stdout)["packages"]:
        if Path(package["manifest_path"]).resolve(strict=True) == manifest:
            return package
    raise ValueError(f"not a Cargo package: {manifest}")


def _declared_violations(root: Path) -> list[str]:
    """Check all declared local edges, even optional, build, dev and other-target ones.

    Cargo reports the actual package name in `name` and any alias in `rename`.
    Only the four delivery roots seed traversal. A workspace sibling must not
    taint a sample unless it is reachable, including through a shared kit.
    """
    hosts = tuple((root / path).resolve() for path in HOST_PATHS)
    violations: list[str] = []
    for sample in FROZEN_SAMPLES:
        rel = sample["sample_dir"] + "/Cargo.toml"
        pending = [(root / rel, (sample["label"],))]
        seen: set[tuple[Path, str]] = set()
        try:
            while pending:
                path, chain = pending.pop()
                manifest = path.resolve(strict=True)
                key = (manifest, chain[-1])
                if key in seen:
                    continue
                seen.add(key)
                if any(host in manifest.parents for host in hosts):
                    raise ValueError(f"delivery manifest belongs to a host: {manifest}")
                package = _cargo_member(manifest)
                if package["name"] != chain[-1]:
                    raise ValueError(f"package name mismatch at {manifest}: {chain[-1]}")
                for dep in package["dependencies"]:
                    name = dep["name"]
                    edge = (*chain, name)
                    target = None
                    if "path" in dep:
                        target = (Path(dep["path"]) / "Cargo.toml").resolve(strict=True)
                    if name.startswith(("nlos-", "nlos_")) or (
                        target and any(host in target.parents for host in hosts)
                    ):
                        violations.append(f"{rel}: forbidden host dependency: {' -> '.join(edge)}")
                    elif target:
                        pending.append((target, edge))
                    elif not dep["source"]:
                        raise ValueError(f"dependency has no source: {' -> '.join(edge)}")
        except (OSError, ValueError, KeyError, TypeError, RuntimeError) as exc:
            violations.append(f"{rel}: dependency audit failed: {exc}")
    return sorted(violations)


def audit_workspace_ecosystem_manifests(root: Path) -> list[str]:
    """Require both declaration and all-target resolution checks for a pass."""
    errors = _declared_violations(root)
    if errors:
        return errors
    for family, roots in (("apps", APPS), ("drivers", DRIVERS)):
        workspace = root / "examples" / f"ecosystem-{family}"
        try:
            # Respect Cargo's own network policy when warming an empty cache.
            closure(workspace, roots, locked=True, offline=False)
        except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as exc:
            errors.append(f"ecosystem-{family}: resolved dependency audit failed: {exc}")
    return errors


def run_cargo_upgrade_gate(root: Path) -> dict[str, Any]:
    cmd = [
        "cargo",
        "test",
        "--locked",
        "--manifest-path",
        GATE_MANIFEST_REL,
        "--",
        "--color=never",
        "--format=pretty",
    ]
    t0 = time.monotonic()
    proc = subprocess.run(
        cmd,
        cwd=str(root),
        capture_output=True,
        text=True,
        check=False,
    )
    elapsed_ms = int((time.monotonic() - t0) * 1000)
    combined = f"{proc.stdout}\n{proc.stderr}"
    passed_total = 0
    failed_total = 0
    ignored_total = 0
    suites_seen = 0
    for match in TEST_RESULT_RE.finditer(combined):
        suites_seen += 1
        passed_total += int(match.group(2))
        failed_total += int(match.group(3))
        ignored_total += int(match.group(4))
    return {
        "command": " ".join(cmd),
        "returncode": proc.returncode,
        "elapsed_ms": elapsed_ms,
        "suites_seen": suites_seen,
        "passed_tests": passed_total,
        "failed_tests": failed_total,
        "ignored_tests": ignored_total,
        "missing_cases": missing_cases(proc.stdout),
        "stdout": proc.stdout,
        "stderr": proc.stderr,
    }


def execute_upgrade_matrix(root: Path) -> tuple[int, dict[str, Any]]:
    pre_snapshot = capture_sealed_snapshot(root)
    pre_seal_errors = verify_seals_against_snapshot(root, pre_snapshot)
    manifest_violations = audit_workspace_ecosystem_manifests(root)
    cargo_outcome = run_cargo_upgrade_gate(root)
    post_snapshot = capture_sealed_snapshot(root)
    drifted_files = verify_zero_drift(pre_snapshot, post_snapshot)
    post_seal_errors = verify_seals_against_snapshot(root, post_snapshot)

    zero_recompile_verified = (
        len(drifted_files) == 0
        and len(pre_seal_errors) == 0
        and len(post_seal_errors) == 0
    )
    cargo_passed = (
        cargo_outcome["returncode"] == 0
        and cargo_outcome["failed_tests"] == 0
        and not cargo_outcome["missing_cases"]
    )
    overall_ok = (
        zero_recompile_verified
        and len(manifest_violations) == 0
        and cargo_passed
    )

    frozen_packages_summary = []
    for sample in FROZEN_SAMPLES:
        for ver_label, pkg_key in (("v1.0.0", "v1_0_0_pkg"), ("v1.1.0", "v1_1_0_pkg")):
            rel = sample[pkg_key]
            frozen_packages_summary.append(
                {
                    "sample": sample["label"],
                    "kind": sample["kind"],
                    "version": ver_label,
                    "path": rel,
                    "pre_sha256": pre_snapshot[rel]["sha256"],
                    "post_sha256": post_snapshot[rel]["sha256"],
                    "bytes": post_snapshot[rel]["bytes"],
                    "unchanged": pre_snapshot[rel] == post_snapshot[rel],
                }
            )

    report: dict[str, Any] = {
        "gate_id": "ROAD-E-001",
        "wave_task": "W81-E7A",
        "status": "PASS" if overall_ok else "FAIL",
        "host_upgrade_transition": "N-1 (epoch=1) -> N (epoch=2)",
        "sealed_baseline_file_count": len(pre_snapshot),
        "frozen_nlos_pkg_count": len(frozen_packages_summary),
        "zero_recompile_verified": zero_recompile_verified,
        "drifted_files": drifted_files,
        "pre_seal_errors": pre_seal_errors,
        "post_seal_errors": post_seal_errors,
        "manifest_purity_violations": manifest_violations,
        "cargo_gate": {
            "command": cargo_outcome["command"],
            "returncode": cargo_outcome["returncode"],
            "elapsed_ms": cargo_outcome["elapsed_ms"],
            "suites_seen": cargo_outcome["suites_seen"],
            "passed_tests": cargo_outcome["passed_tests"],
            "failed_tests": cargo_outcome["failed_tests"],
            "ignored_tests": cargo_outcome["ignored_tests"],
            "missing_cases": cargo_outcome["missing_cases"],
        },
        "frozen_packages": frozen_packages_summary,
    }
    if not cargo_passed:
        report["cargo_stdout_tail"] = cargo_outcome["stdout"][-4000:]
        report["cargo_stderr_tail"] = cargo_outcome["stderr"][-4000:]
    return (0 if overall_ok else 1), report


def render_human_report(report: dict[str, Any]) -> str:
    lines = [
        "========================================================================",
        "NLOS STAGE E [ROAD-E-001] ZERO-RECOMPILE HOST UPGRADE GATE MATRIX",
        "========================================================================",
        f"Status                  : {report['status']}",
        f"Wave / Task             : {report['wave_task']}",
        f"Host Epoch Transition   : {report['host_upgrade_transition']}",
        f"Sealed Baseline Files   : {report['sealed_baseline_file_count']}",
        f"Frozen .nlos-pkg Count  : {report['frozen_nlos_pkg_count']}",
        f"Zero-Recompile Verified : {report['zero_recompile_verified']}",
        f"Manifest Violations     : {len(report['manifest_purity_violations'])}",
        (
            "Cargo Gate              : "
            f"rc={report['cargo_gate']['returncode']}, "
            f"passed={report['cargo_gate']['passed_tests']}, "
            f"failed={report['cargo_gate']['failed_tests']}, "
            f"elapsed_ms={report['cargo_gate']['elapsed_ms']}"
        ),
        "------------------------------------------------------------------------",
        "Frozen N-1 Package Digests (pre == post):",
    ]
    for pkg in report["frozen_packages"]:
        flag = "UNCHANGED" if pkg["unchanged"] else "DRIFTED"
        lines.append(
            f"  [{flag}] {pkg['sample']} {pkg['version']} "
            f"({pkg['bytes']} B) sha256={pkg['post_sha256']}"
        )
    if report["drifted_files"]:
        lines.append(f"Drifted files: {report['drifted_files']}")
    if report["pre_seal_errors"]:
        lines.append(f"Pre-run seal errors: {report['pre_seal_errors']}")
    if report["post_seal_errors"]:
        lines.append(f"Post-run seal errors: {report['post_seal_errors']}")
    if report["manifest_purity_violations"]:
        lines.append(f"Manifest violations: {report['manifest_purity_violations']}")
    if report["cargo_gate"]["missing_cases"]:
        lines.append(f"Required cases missing: {report['cargo_gate']['missing_cases']}")
    if "cargo_stdout_tail" in report:
        lines.append("--- cargo stdout (tail) ---")
        lines.append(report["cargo_stdout_tail"])
    if "cargo_stderr_tail" in report:
        lines.append("--- cargo stderr (tail) ---")
        lines.append(report["cargo_stderr_tail"])
    lines.append("========================================================================")
    return "\n".join(lines)


class RoadE001MatrixSelfTests(unittest.TestCase):
    """Deterministic unit tests for seal verification, tamper detection, and purity audits."""

    def test_live_16_file_seal_cross_check_passes(self) -> None:
        root = repo_root()
        snap = capture_sealed_snapshot(root)
        self.assertEqual(len(snap), 16)
        self.assertEqual(verify_seals_against_snapshot(root, snap), [])
        self.assertEqual(verify_zero_drift(snap, snap), [])

    def test_seal_parser_parses_active_and_commented_v1_1_artifact_lines(self) -> None:
        root = repo_root()
        for sample in FROZEN_SAMPLES:
            seal_text = (root / sample["store_seal"]).read_text(encoding="utf-8")
            parsed = parse_store_seal_artifacts(seal_text)
            paths = {entry["path"]: entry for entry in parsed}
            self.assertIn(sample["v1_0_0_pkg"], paths)
            self.assertIn(sample["v1_1_0_pkg"], paths)
            self.assertEqual(paths[sample["v1_0_0_pkg"]]["sha256"], sample["v1_0_0_sha256"])
            self.assertEqual(paths[sample["v1_1_0_pkg"]]["sha256"], sample["v1_1_0_sha256"])

    def test_one_byte_package_tamper_or_resign_is_detected_on_temp_copy(self) -> None:
        root = repo_root()
        sample = FROZEN_SAMPLES[0]
        sample_paths = [
            sample["v1_0_0_pkg"],
            sample["v1_1_0_pkg"],
            sample["certify_json"],
            sample["store_seal"],
        ]
        with tempfile.TemporaryDirectory(prefix="road-e001-selftest-") as tmp:
            tmp_root = Path(tmp)
            for rel in sample_paths:
                dst = tmp_root / rel
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(root / rel, dst)

            pre = capture_sealed_snapshot(tmp_root, sample_paths)
            self.assertEqual(
                verify_seals_against_snapshot(tmp_root, pre, samples=(sample,)), []
            )

            # Flip 1 byte in the temp copy of `v1.0.0.nlos-pkg` (simulating silent rebuild/re-sign).
            pkg_file = tmp_root / sample["v1_0_0_pkg"]
            mutated = bytearray(pkg_file.read_bytes())
            mutated[-1] ^= 0x01
            pkg_file.write_bytes(bytes(mutated))

            post = capture_sealed_snapshot(tmp_root, sample_paths)
            drifted = verify_zero_drift(pre, post)
            self.assertEqual(drifted, [sample["v1_0_0_pkg"]])
            seal_errors = verify_seals_against_snapshot(tmp_root, post, samples=(sample,))
            self.assertGreaterEqual(len(seal_errors), 1)

    def test_one_byte_store_seal_tamper_is_detected_on_temp_copy(self) -> None:
        root = repo_root()
        sample = FROZEN_SAMPLES[2]
        sample_paths = [
            sample["v1_0_0_pkg"],
            sample["v1_1_0_pkg"],
            sample["certify_json"],
            sample["store_seal"],
        ]
        with tempfile.TemporaryDirectory(prefix="road-e001-seal-tamper-") as tmp:
            tmp_root = Path(tmp)
            for rel in sample_paths:
                dst = tmp_root / rel
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(root / rel, dst)

            seal_file = tmp_root / sample["store_seal"]
            original_text = seal_file.read_text(encoding="utf-8")
            replacement_sha = "f" * 64
            tampered_text = original_text.replace(sample["v1_0_0_sha256"], replacement_sha, 1)
            seal_file.write_text(tampered_text, encoding="utf-8")

            snap = capture_sealed_snapshot(tmp_root, sample_paths)
            seal_errors = verify_seals_against_snapshot(tmp_root, snap, samples=(sample,))
            self.assertEqual(len(seal_errors), 1)
            self.assertIn("digest mismatch", seal_errors[0])

    def test_unrelated_passes_do_not_replace_an_ignored_upgrade(self) -> None:
        log = "\n".join(f"test {case} ... ok" for case in REQUIRED_TESTS)
        self.assertEqual(missing_cases(log), [])
        for case in REQUIRED_TESTS:
            partial = log.replace(f"{case} ... ok", f"{case} ... ignored")
            self.assertEqual(missing_cases(partial + "\ntest host::other ... ok"), [case])

    def test_ecosystem_manifest_purity_live(self) -> None:
        self.assertEqual(_declared_violations(repo_root()), [])

    def test_rejects_registry_patch_even_for_other_targets(self) -> None:
        for table in ("dependencies", "target.'cfg(windows)'.dependencies"):
            with self.subTest(table=table), tempfile.TemporaryDirectory() as tmp:
                workspace = Path(tmp) / "apps"
                for name in (*APPS, "ordinary"):
                    directory = workspace / name if name in APPS else Path(tmp) / "crates" / name
                    (directory / "src").mkdir(parents=True)
                    (directory / "src/lib.rs").touch()
                    dependency = f'[{table}]\nordinary="=0.1.0"\n' if name == APPS[0] else ""
                    (directory / "Cargo.toml").write_text(
                        f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n'
                        + dependency, encoding="utf-8",
                    )
                (workspace / "Cargo.toml").write_text(
                    '[workspace]\nmembers=["*"]\nresolver="3"\n[patch.crates-io]\n'
                    'ordinary={path="../crates/ordinary"}\n', encoding="utf-8",
                )
                with self.assertRaisesRegex(ValueError, "field-survey-app -> ordinary"):
                    closure(workspace, APPS, locked=False)

    def test_ecosystem_cargo_paths_and_aliases(self) -> None:
        with tempfile.TemporaryDirectory(prefix="road-e001-deps-") as tmp:
            root = Path(tmp)

            def package(rel: str, name: str, deps: str = "") -> None:
                folder = root / rel
                (folder / "src").mkdir(parents=True, exist_ok=True)
                (folder / "src/lib.rs").touch()
                (folder / "Cargo.toml").write_text(
                    f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n'
                    'description="nlos-task is forbidden"\n# nlos-cell\n' + deps,
                    encoding="utf-8",
                )

            for sample in FROZEN_SAMPLES:
                package(sample["sample_dir"], sample["label"])
            for family in ("apps", "drivers"):
                (root / f"examples/ecosystem-{family}/Cargo.toml").write_text(
                    '[workspace]\nmembers=["*"]\nresolver="3"\n'
                    '[workspace.dependencies]\n'
                    'alias={package="nlos-task",path="../../private/task"}\n',
                    encoding="utf-8",
                )
            package("private/task", "nlos-task")
            package("private/cell", "nlos-cell")
            package("crates/internal", "ordinary")
            package("examples/ecosystem-apps/n1-baseline-sealer", "n1-baseline-sealer",
                    "[dependencies]\nalias.workspace=true\n")
            package("examples/ecosystem-apps/ecosystem-app-host", "ecosystem-app-host")
            package("tests/stage_e_road_e001_upgrade_gate", "test-host")
            kit = "examples/ecosystem-drivers/ecosystem-driver-kit"
            package(kit, "ecosystem-driver-kit", '[dependencies]\nsha2="0.11"\n')
            package("examples/ecosystem-drivers/mcp-bridge-driver", "mcp-bridge-driver",
                    '[dependencies]\necosystem-driver-kit={path="../ecosystem-driver-kit"}\n')
            self.assertEqual(_declared_violations(root), [])

            package("examples/ecosystem-apps/field-survey-app", "field-survey-app",
                    "[build-dependencies]\nalias.workspace=true\n"
                    'tool={package="ecosystem-app-host",path="../ecosystem-app-host"}\n'
                    'n1-baseline-sealer={path="../n1-baseline-sealer"}\n')
            package("examples/ecosystem-apps/knowledge-observatory-app", "knowledge-observatory-app",
                    '[dependencies]\nordinary={path="../../../crates/internal"}\n')
            package(kit, "ecosystem-driver-kit",
                    '[target.\'cfg(windows)\'.dependencies]\n'
                    'renamed={package="nlos-cell",path="../../../private/cell",optional=true}\n')
            package("examples/ecosystem-drivers/openai-compat-driver", "openai-compat-driver",
                    "[dev-dependencies]\nalias.workspace=true\n"
                    'test-host={path="../../../tests/stage_e_road_e001_upgrade_gate"}\n'
                    'remote={package="nlos-resource",version="0.1"}\n')
            errors = _declared_violations(root)
            self.assertEqual(len(errors), 8, errors)
            for edge in (
                "field-survey-app -> nlos-task",
                "field-survey-app -> ecosystem-app-host",
                "field-survey-app -> n1-baseline-sealer",
                "knowledge-observatory-app -> ordinary",
                "mcp-bridge-driver -> ecosystem-driver-kit -> nlos-cell",
                "openai-compat-driver -> nlos-task",
                "openai-compat-driver -> test-host",
                "openai-compat-driver -> nlos-resource",
            ):
                self.assertTrue(any(e.endswith(edge) for e in errors), errors)
            self.assertEqual(list(root.rglob("Cargo.lock")), [])


def run_self_tests() -> int:
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(RoadE001MatrixSelfTests)
    runner = unittest.TextTestRunner(stream=sys.stdout, verbosity=2)
    result = runner.run(suite)
    return 0 if result.wasSuccessful() else 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Run the Stage E [ROAD-E-001] Host N-1 -> N zero-recompile upgrade gate matrix."
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Emit machine-readable JSON summary to stdout.",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in unittest suite for seal verification, tamper detection, and purity audits.",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_tests()

    rc, report = execute_upgrade_matrix(repo_root())
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=False))
    else:
        print(render_human_report(report))
    return rc


if __name__ == "__main__":
    sys.exit(main())
