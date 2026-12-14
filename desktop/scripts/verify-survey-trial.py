#!/usr/bin/env python3
"""Rehearse two macOS arm64 installations offline, using only synthetic data.

Run from a dedicated checkout after npm ci and cargo fetch (see desktop/README.md).
The output directory must be new. It holds both internal builds, their original
receipts and a matrix result. No packages or logs are published by this script.
"""
import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import sys

SCRIPTS = Path(__file__).resolve().parent
ROOT = SCRIPTS.parents[1]
PYTHON = (sys.executable, "-IB")
MANIFEST = "desktop/src-tauri/Cargo.toml"
DESKTOP = ("--locked", "--offline", "--manifest-path", MANIFEST)
HOST = ("-p", "llmos-survey-host")
SHELL = ("-p", "llmos-desktop", "--features", "local-survey")


def run(*args, env, capture=False):
    process = subprocess.run(args, cwd=ROOT, env=env, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE if capture else None, check=True)
    if capture:
        return json.loads(process.stdout)


def save(directory, name, data):
    with (directory / name).open("x", encoding="utf-8") as stream:
        json.dump(data, stream, ensure_ascii=False, indent=2)
        stream.write("\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True, help="separate Cargo build cache")
    parser.add_argument("--launch", action="store_true", help="smoke-test both apps before consent in temporary homes")
    args = parser.parse_args()
    if sys.platform != "darwin" or platform.machine() != "arm64":
        parser.error("requires Apple Silicon macOS")
    chrome = Path(os.environ.get("CHROME", ""))
    if not chrome.is_file() or not os.access(chrome, os.X_OK):
        parser.error("set CHROME to a local Chromium executable for the isolated DOM test")
    target = args.target_dir.resolve()
    output = args.output.absolute()
    dest = output.resolve()
    if dest == target or dest in target.parents or target in dest.parents or ROOT in dest.parents or dest == ROOT:
        parser.error("keep the new output outside both the checkout and the build cache")
    output.mkdir(mode=0o700, parents=True, exist_ok=False)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("LLMOS_", "SURVEY_"))}
    env.update(CARGO_TARGET_DIR=str(target), CARGO_NET_OFFLINE="true", CARGO_PROFILE_DEV_DEBUG="0",
               CARGO_INCREMENTAL="0", npm_config_offline="true")
    for suite in ("test_build_survey_trial.py", "test_check_survey_install.py"):
        run(*PYTHON, SCRIPTS / suite, env=env)
    run("npm", "--prefix", "desktop", "run", "build:survey", env=env)
    run("node", "desktop/src/survey/__tests__/browser.mjs", env=env)
    run("cargo", "fmt", "--manifest-path", MANIFEST, "--all", "--", "--check", env=env)
    run("cargo", "clippy", *DESKTOP, *HOST, "--all-targets", "--", "-D", "warnings", env=env)
    run("cargo", "clippy", *DESKTOP, *SHELL, "--lib", "--tests", "--", "-D", "warnings", env=env)

    # Trust the digest returned directly by each build, never a digest
    # recomputed from a possibly different directory at installation time.
    checks = []
    tests = env.copy()
    for label, flag, suffix in (("A", "--first", ""), ("B", "--second", "_B")):
        batch = output / label
        receipt = run(*PYTHON, SCRIPTS / "build-survey-trial.py", "--output", batch,
                      "--target-dir", target, env=env, capture=True)
        save(output, label + ".json", receipt)
        checks.extend([flag, batch, receipt["manifestSha256"]])
        contents = batch / "NLOS 巡检.app" / "Contents"
        tests["LLMOS_TEST_SURVEY_RESOURCES" + suffix] = str(contents / "Resources")
        tests["LLMOS_TEST_SURVEY_PIN" + suffix] = receipt["pin"]
        if label == "A":
            tests["LLMOS_TEST_SURVEY_WORKER"] = str(contents / "MacOS/field-survey-app")
        print(label, receipt["archiveSha256"], flush=True)

    run("cargo", "test", *DESKTOP, *HOST, "--", "--include-ignored", env=tests)
    # The remaining child processes are started only by their own parents.
    # The installation matrix has its own isolated setup and exact test filter.
    run("cargo", "test", *DESKTOP, *SHELL, "--lib", "--", "--include-ignored",
        "--skip", "survey::profile::tests::launch_child", "--skip", "survey::tests::install_test::", env=tests)
    if args.launch:
        checks.append("--launch")
    result = run(*PYTHON, SCRIPTS / "check-survey-install.py", *checks, env=env, capture=True)
    save(output, "matrix.json", result)
    print("Verified A → B → A, restore and revocation.", result["mode"], flush=True)


if __name__ == "__main__":
    main()
