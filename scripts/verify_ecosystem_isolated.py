#!/usr/bin/env python3
"""Build and exercise the four delivery roots without the host source tree.

Run cargo fetch --locked on both workspaces once to warm all target caches.
The repository checkout, host and sealer are not inputs to the copied builds.
No package archive is built, installed, signed or modified by this test.
"""

from __future__ import annotations

import base64
import hashlib
import json
import os
import shutil
import struct
import subprocess
import tempfile
import zlib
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


def png_cases() -> tuple[bytes, tuple[bytes, ...]]:
    """Create CRC-correct streams, including an Adam7 image with a split IDAT."""
    def chunk(kind: bytes, body: bytes = b"") -> bytes:
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    def image(data: bytes, *, color: int = 2, interlaced: bool = False, extra: bytes = b"") -> bytes:
        size = 2 if interlaced else 1
        depth = 1 if interlaced else 8
        header = struct.pack(">IIBBBBB", size, size, depth, color, 0, 0, interlaced)
        palette = chunk(b"PLTE", b"\x10\x20\x30") if color == 3 else b""
        return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + palette + extra
                + chunk(b"IDAT", data[:3]) + chunk(b"IDAT", data[3:]) + chunk(b"IEND"))

    # In the three passes of a 2x2 image, every real sample is zero, but
    # padding after the final sample of each packed row is deliberately nonzero.
    valid = image(zlib.compress(b"\0\x7f\0\x7f\0\x3f"), color=3, interlaced=True)
    row = b"\0\x10\x20\x30"
    stream = zlib.compress(row)
    black = zlib.compress(b"\0\0")
    return valid, (
        image(stream[:-1]), image(stream * 2), image(zlib.compress(row + b"x")),
        image(zlib.compress(row * 2)), image(zlib.compress(b"\0\x03"), color=3),
        image(black, color=0, extra=chunk(b"PLTE", b"abc")),
        image(black, color=3, extra=chunk(b"tRNS", b"\xff\xff")),
        image(stream, extra=chunk(b"0bad")),
    )


def exercise_documents(binary: Path) -> None:
    """Exercise the actual CLI, including a fresh process on every reopen."""
    def encode(value: object) -> bytes:
        return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()

    def run(command: str, value: object, *, reject: bool = False) -> bytes:
        result = subprocess.run(
            [str(binary), "--document-v1", command], cwd=binary.parent, timeout=20,
            input=value if isinstance(value, bytes) else encode(value), capture_output=True,
        )
        if reject:
            if result.returncode != 2 or result.stdout or not result.stderr:
                raise ValueError(f"{command}: expected a clean rejection")
        elif result.returncode or not result.stdout:
            raise ValueError(f"{command}: {result.stderr.decode(errors='replace')}")
        return result.stdout

    def photo(name: str, data: bytes) -> dict:
        return {"id": name, "revision": 2, "sha256": hashlib.sha256(data).hexdigest(),
                "png_base64": base64.b64encode(data).decode()}

    # Two independent 1 x 1 RGB test images. No filesystem paths in the request.
    red, green = (base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1Pe" + tail)
                  for tail in ("AAAADElEQVR4nGM4wcMLAAKBAOIxCqc7AAAAAElFTkSuQmCC",
                               "AAAADElEQVR4nGNgXcALAAFgALMXvottAAAAAElFTkSuQmCC"))
    for name, revision, route, note, image, replacement in (
        ("Q4-107", 3, "东侧", "表盖松动", red, green),
        ("U8-521", 6, "西侧", "读数需复核", green, red),
    ):
        attachment = photo(f"IMG-{name}", image)
        record = {"route": route, "checkpoint": "计量柜", "status": "issue",
                  "note": note, "photo": attachment}
        report = {"version": 1, "report_id": name, "revision": revision, "records": [record]}
        raw = run("create", report)
        doc = json.loads(raw)
        digest = hashlib.sha256(encode(report)).hexdigest()
        if doc != {"report": report, "report_sha256": digest} or run("open", raw) != raw:
            raise ValueError("wrong report, digest or non-deterministic reopen")
        html = run("export", raw).decode()
        expected = (name, f"第 {revision} 版", route, note, digest, attachment["id"],
                    attachment["sha256"], "data:image/png;base64," + attachment["png_base64"])
        if not all(text in html for text in expected):
            raise ValueError("missing report or attachment in HTML")

        # Reuse the valid digest: a decoder accepting positional arrays or
        # tagged status objects would silently normalize these substitutions.
        for substitute in (list(record.values()), dict(record, photo=list(attachment.values())),
                           dict(record, status={"issue": None})):
            run("open", dict(doc, report=dict(report, records=[substitute])), reject=True)
        run("open", dict(doc, report=list(report.values())), reject=True)
        run("open", raw.replace(b'"version":1', b'"version":1,"version":1'), reject=True)
        run("open", dict(doc, extra=None), reject=True)

        edit = {"document": doc, "expected_revision": revision, "expected_sha256": digest,
                "route": route, "checkpoint": "计量柜", "status": "ok", "note": "复核完成"}
        revised_raw = run("edit", edit)
        revised = json.loads(run("open", revised_raw))
        changed = dict(report, revision=revision + 1, records=[dict(record, status="ok", note="复核完成")])
        if revised != {"report": changed, "report_sha256": hashlib.sha256(encode(changed)).hexdigest()}:
            raise ValueError("wrong revision or attachment after edit")
        for query, hits in (("复核完成", 1), (note, 0), (name, 1), ("其他线路", 0)):
            found = json.loads(run("search", {"document": revised, "query": query}))
            if (found["report_id"] != name or found["revision"] != revision + 1
                    or len(found["matches"]) != hits or "png_base64" in str(found)):
                raise ValueError("incorrect search scope or hit count")
        run("edit", dict(edit, expected_revision=revision - 1), reject=True)
        run("edit", dict(edit, expected_sha256="0" * 64), reject=True)
        run("edit", dict(edit, status="issue", note=note), reject=True)
        run("open", dict(doc, report=changed), reject=True)
        run("export", dict(doc, report_sha256="0" * 64), reject=True)

        alternate = photo(attachment["id"], replacement)
        swapped = dict(report, records=[dict(record, photo=alternate)])
        other = json.loads(run("create", swapped))
        if (other["report_sha256"] == digest or other["report_sha256"] != hashlib.sha256(
                encode(swapped)).hexdigest() or other["report"] != swapped):
            raise ValueError("changing only the image must change the report and digest")
        for bad in (dict(attachment, png_base64=alternate["png_base64"]),
                    photo("bad", image[:-1]), photo("bad", image + b"extra"),
                    photo("bad", b"not an image"), photo("bad", b"x" * (256 * 1024 + 1))):
            run("create", dict(report, records=[dict(record, photo=bad)]), reject=True)
        no_photo = {key: value for key, value in record.items() if key != "photo"}
        for second in (no_photo, dict(record, checkpoint="其他")):
            run("create", dict(report, records=[record, second]), reject=True)
        run("create", b" " * (1 << 20) + encode(report), reject=True)
        valid, invalid = png_cases()
        for data in (valid, *invalid):
            probe = dict(report, records=[dict(record, photo=photo("P-1", data))])
            run("create", probe, reject=data != valid)
    print(f"{binary.name}: PNG reports, edits, offline search/export and rejections verified")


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
        exercise_documents(target / "debug" / (APPS[0] + suffix))
        exercise(target / "debug" / (APPS[1] + suffix), (
            ("a\tField\tCheck gate. Safe.\nb\tOps\tGate secure.\n",
             "term\tgate\ta\t1\nterm\tgate\tb\t1\n"),
            ("doc-93\t记录\t已复核。下一步归档。\n", "summary\tdoc-93\t记录\t已复核。\n"),
        ))


if __name__ == "__main__":
    verify()
