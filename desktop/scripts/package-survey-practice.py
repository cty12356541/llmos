#!/usr/bin/env python3
"""Build the offline practice ZIP from two frozen examples and a trusted trial batch."""
import argparse
import base64
import csv
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import zipfile

SPEC = importlib.util.spec_from_file_location("survey_install", Path(__file__).with_name("check-survey-install.py"))
install = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(install)
require = install.require

DATA = install.ROOT / "docs/evidence/stage-e/artifacts/e-data-002-20261214"
TEMPLATE = install.ROOT / "desktop/guide/practice.html.in"
EXAMPLES = (
    ("A", "育苗廊", "841bea61f4233b969e1ec364179f25e2b91542ed759ebbbbf0d519b65a8716c6"),
    ("B", "展厅", "4b25e22c3e7db795f07d617a3deb88c55573b962427afdd6326ca56a29b75b84"),
)


def run_worker(worker: Path, verb: str, data: bytes, home: Path) -> bytes:
    result = subprocess.run(
        [worker, "--document-v1", verb], input=data, capture_output=True, check=True, timeout=10,
        cwd=home, env={"HOME": str(home), "TMPDIR": str(home), "PATH": "/usr/bin:/bin", "LANG": "zh_CN.UTF-8"},
    )
    require(not result.stderr, "unexpected worker diagnostics")
    return result.stdout


def _csv(records):
    statuses = {"ok": "正常", "issue": "异常", "pending": "待复核"}
    stream = io.StringIO(newline="")
    writer = csv.writer(stream)
    writer.writerow(["线路", "点位", "状态", "备注"])
    for row in records:
        fields = [row["route"], row["checkpoint"], statuses[row["status"]], row["note"]]
        require(all(not cell.startswith(("=", "+", "-", "@", "\t")) for cell in fields), "unsafe CSV field")
        writer.writerow(fields)
    return stream.getvalue().encode("utf-8-sig")


def _examples(worker, home):
    guide = TEMPLATE.read_text(encoding="utf-8")
    files = {}
    for key, name, digest in EXAMPLES:
        raw = (DATA / f"{key}.json").read_bytes()
        require(hashlib.sha256(raw).hexdigest() == digest, f"unexpected {key} input")
        report = json.loads(raw)
        records = report["records"]
        photo = records[0]["photo"]
        encoded = photo["png_base64"]
        image = base64.b64decode(encoded, validate=True)
        require(hashlib.sha256(image).hexdigest() == photo["sha256"], "photo mismatch")

        backup = run_worker(worker, "create", raw, home)
        # The frozen reports already use document-v1 field order and compact UTF-8.
        expected = b'{"report":' + raw + b',"report_sha256":"' + digest.encode() + b'"}\n'
        require(backup == expected, "unexpected backup")
        require(run_worker(worker, "open", backup, home) == backup, "backup failed to reopen")
        html = run_worker(worker, "export", backup, home)
        text = html.decode("utf-8")
        required = ["default-src 'none'", report["report_id"], digest, encoded, *(r["note"] for r in records)]
        require("<script" not in text.lower() and all(s in text for s in required), "unexpected report HTML")

        slot = "{{" + key + "_PNG_BASE64}}"
        require(guide.count(slot) == 1, "missing or duplicate practice illustration")
        guide = guide.replace(slot, encoded)
        prefix = f"{name}/{name}"
        files[prefix + "备份.json"] = backup
        files[prefix + "巡检报告.html"] = html
        files[prefix + "第1条配图.png"] = image
        files[prefix + "记录.csv"] = _csv(records)
    files["开始练习.html"] = guide.encode()
    return files


def package(batch: Path, expected: str, output: Path) -> dict:
    require(re.fullmatch(install.bundle.HEX, expected), "expected a lowercase SHA-256 digest")
    require(not os.path.lexists(output), "output already exists")
    batch = batch.resolve(strict=True)
    output = output.parent.resolve(strict=True) / output.name
    require(not any(parent.samefile(batch) for parent in output.parents), "output inside batch")

    # Keep extraction, CLI runs and ZIP assembly private until exclusive publication.
    with tempfile.TemporaryDirectory(dir=output.parent, prefix=".practice-") as tmp:
        home = Path(tmp)
        dest = home / "B"
        receipt = install.extract((batch, expected), dest)
        worker = dest / install.APP / install.bundle.WORKER
        require(receipt.get("manifestSha256") == expected and worker.resolve(strict=True) == worker
                and worker.is_file() and install.bundle.sha256(worker) == receipt.get("workerSha256"),
                "extracted worker mismatch")
        files = _examples(worker, home)
        stage = home / "practice.zip"
        with zipfile.ZipFile(stage, "x") as archive:
            for name, data in sorted(files.items()):
                info = zipfile.ZipInfo("练习资料/" + name, (2026, 12, 14, 0, 0, 0))
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                archive.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=6)
        result = {"archiveSha256": install.bundle.sha256(stage), "files": len(files)}
        if sys.platform == "darwin":
            install.bundle.publish(stage, output)
        else:
            os.link(stage, output)
        return result


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--batch", type=Path, required=True)
    parser.add_argument("--expected-manifest-sha256", required=True, help="trusted prior build digest")
    parser.add_argument("--output", type=Path, required=True, help="new ZIP in an existing directory")
    args = parser.parse_args()
    try:
        result = package(args.batch, args.expected_manifest_sha256, args.output)
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError, zipfile.BadZipFile) as error:
        parser.exit(1, f"Practice packaging failed: {error}\n")
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
