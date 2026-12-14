#!/usr/bin/env python3
"""Developer/CI acceptance for two independently pinned, trusted local ZIPs.

Only a disposable profile is used. The Rust test simulates the confirmation,
never injects scripts into the .app, and exercises its signed worker. The
optional smoke launch checks the actual bundled host before any consent.
"""
import argparse
import base64
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().with_name("build-survey-trial.py")
SPEC = importlib.util.spec_from_file_location("survey_bundle", PACKAGE)
bundle = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bundle)
APP = bundle.APP
APP_ID = bundle.IDENTIFIER
CASE = "survey::tests::install_test::install_replace_rollback_and_restore"
# Small, valid PNGs for CI. Local acceptance can instead supply two new
# synthetic document-v1 JSON inputs after the packages have been frozen.
IMAGES = [
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP41CcGAAQMAZcDFWkbAAAAAElFTkSuQmCC",
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
]


def require(check, message):
    if not check:
        raise ValueError(message)


def fixture(index):
    photo = IMAGES[index]
    nonce = secrets.token_hex(6)
    return json.dumps({
        "version": 1, "report_id": "CI-" + nonce, "revision": 1,
        "records": [{
            "route": ("东段", "西段")[index], "checkpoint": "点位-" + nonce,
            "note": "抽查-" + nonce, "status": "pending",
            "photo": {"id": "P-" + nonce, "revision": 1, "png_base64": photo,
                      "sha256": hashlib.sha256(base64.b64decode(photo, validate=True)).hexdigest()},
        }],
    }, ensure_ascii=False, separators=(",", ":")).encode()


def trusted_manifest(path, expected):
    # Authenticate exactly the bytes that we parse, including the full file map.
    with bundle.open_regular(path) as stream:
        raw = stream.read(1024 * 1024)
    require(len(raw) < 1024 * 1024 and hashlib.sha256(raw).hexdigest() == expected,
            "unexpected manifest digest")
    manifest = json.loads(raw)
    require(manifest["schema"] == bundle.SCHEMA and manifest["archive"] == bundle.ARCHIVE,
            "unexpected manifest schema or archive")
    return raw, manifest


def save_manifest(directory, raw):
    path = directory / "manifest.json"
    with path.open("xb") as stream:
        stream.write(raw)
    path.chmod(0o644)


def check_tree(directory, manifest):
    require(list(directory.iterdir()) == [directory / APP], "unexpected installation root")
    actual = bundle.inspect_app(directory / APP, manifest["pin"], extracted=True)
    require(all(manifest[k] == value for k, value in actual.items()), "installation manifest mismatch")


def extract(batch, dest):
    source, expected = batch
    source = Path(source).resolve(strict=True)
    raw, manifest = trusted_manifest(source / "manifest.json", expected)
    # The verifier also extracts the ZIP. Give it the same private, bounded
    # copy we will consume, never a second lookup of a mutable caller path.
    with tempfile.TemporaryDirectory(prefix="verified-", dir=dest.parent) as tmp:
        stage = Path(tmp).resolve()
        save_manifest(stage, raw)
        archive = stage / bundle.ARCHIVE
        for name, field in [(bundle.ARCHIVE, "archiveSha256"), ("components.json", "componentsSha256")]:
            bundle.copy_checked(source / name, stage / name, manifest[field])
            (stage / name).chmod(0o644)
        # Validate modes and links on the original too. Copying a hard link
        # into the private stage can otherwise hide its extra link count.
        require(bundle.file_hashes(source / APP) == manifest["files"], "unexpected app contents")
        shutil.copytree(source / APP, stage / APP, symlinks=True)
        receipt = json.loads(subprocess.check_output([
            sys.executable, "-IB", str(PACKAGE), "--verify", str(stage),
            "--expected-manifest-sha256", expected,
        ], cwd=ROOT))
        require(receipt == bundle.receipt(manifest, expected), "verification receipt mismatch")
        require(bundle.sha256(archive) == receipt["archiveSha256"], "verified archive changed")
        dest.mkdir(mode=0o700)
        subprocess.run(["/usr/bin/ditto", "-x", "-k", archive, dest], check=True)
        check_tree(dest, manifest)
        save_manifest(dest, raw)
        (dest / "pin").write_text(receipt["pin"], encoding="ascii")
        return receipt


def launch(batch, receipt):
    digest = receipt["manifestSha256"]
    _, manifest = trusted_manifest(batch / "manifest.json", digest)
    require(receipt == bundle.receipt(manifest, digest), "launch receipt mismatch")
    with tempfile.TemporaryDirectory(prefix="survey-clean-") as tmp:
        home = Path(tmp).resolve()
        apps = home / "Applications"
        apps.mkdir()
        (home / "Downloads").mkdir()
        (home / "tmp").mkdir()
        app = apps / APP
        subprocess.run(["/usr/bin/ditto", batch / APP, app], check=True)
        check_tree(apps, manifest)
        profile = home / "Library" / "Application Support" / APP_ID
        account = profile / "local-account-v1"
        installed = profile / "installations" / receipt["packageSha256"]
        env = {"PATH": "/usr/bin:/bin", "HOME": str(home), "CFFIXED_USER_HOME": str(home),
               "TMPDIR": str(home / "tmp"), "LANG": "en_US.UTF-8"}
        start = time.monotonic()
        # No developer tools, IPC fixtures or external provider credentials.
        host = subprocess.Popen([app / bundle.HOST],
                                env=env, cwd=home, stdin=subprocess.DEVNULL)
        try:
            while not (account.is_file() and installed.is_dir()):
                require(host.poll() is None, "bundled host exited at launch")
                require(time.monotonic() - start < 45, "clean profile was not initialized")
                time.sleep(0.05)
            elapsed = round((time.monotonic() - start) * 1000)
            time.sleep(1)
            require(host.poll() is None, "bundled host exited after initialization")
            require(not (profile / "reports").exists(), "business store opened before consent")
            require(not list((home / "Downloads").iterdir()), "unexpected pre-consent export")
            return elapsed
        finally:
            if host.poll() is None:
                host.terminate()
            try:
                host.wait(timeout=10)
            except subprocess.TimeoutExpired:
                host.kill()
                host.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("first", "second"):
        parser.add_argument("--" + arg, nargs=2, metavar=("DIRECTORY", "TRUSTED_MANIFEST_SHA256"), required=True)
    parser.add_argument("--reports", type=Path, nargs=2, help="two synthetic, distinct raw field-survey reports")
    parser.add_argument("--launch", action="store_true", help="also launch the GUI in a disposable HOME")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="survey-matrix-") as tmp:
        case = Path(tmp).resolve()
        batches = [extract(args.first, case / "A"), extract(args.second, case / "B")]
        require(batches[0]["publisherKey"] != batches[1]["publisherKey"], "need two separate sealings")
        result = {"archives": [batch["archiveSha256"] for batch in batches], "inputSha256": []}
        photos = []
        for i, label in enumerate(("A", "B")):
            data = args.reports[i].read_bytes() if args.reports else fixture(i)
            require(0 < len(data) <= 1024 * 1024, "input exceeds 1 MiB")
            photo = json.loads(data)["records"][0]["photo"]
            require(photo["sha256"] == hashlib.sha256(base64.b64decode(photo["png_base64"], validate=True)).hexdigest(),
                    "incorrect image digest")
            photos.append(photo["sha256"])
            (case / (label + ".json")).write_bytes(data)
            result["inputSha256"].append(hashlib.sha256(data).hexdigest())
        require(len(set(photos)) == 2, "need two different images")
        result["imageSha256"] = photos
        if args.launch:
            result["preConsentStartupMs"] = [launch(case / label, batch)
                                             for label, batch in zip(("A", "B"), batches)]
        proc = subprocess.run([
            "cargo", "test", "--locked", "--offline", "--manifest-path", "desktop/src-tauri/Cargo.toml",
            "-p", "llmos-desktop", "--features", "local-survey", "--lib", "--",
            CASE, "--exact", "--ignored", "--nocapture",
        ], cwd=ROOT, env={**os.environ, "LLMOS_TEST_SURVEY_MATRIX": str(case)},
            text=True, stdout=subprocess.PIPE, timeout=900, check=True)
        lines = [line.partition("SURVEY_RESULT ")[2] for line in proc.stdout.splitlines() if "SURVEY_RESULT " in line]
        require(len(lines) == 1 and "1 passed; 0 failed" in proc.stdout, "matrix did not run exactly once")
        result.update(json.loads(lines[0]))
        print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
