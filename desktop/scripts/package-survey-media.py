#!/usr/bin/env python3
"""Package a verified arm64 macOS trial and trusted local guides for offline handover.

Keep the trusted build manifest SHA-256 separately to identify the release.
The media checksums detect transport errors. No application is installed or launched.
"""
import argparse
from contextlib import contextmanager
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import stat
import subprocess
import sys
import tempfile
import zipfile

SPEC = importlib.util.spec_from_file_location(
    "survey_bundle", Path(__file__).resolve().with_name("build-survey-trial.py"))
bundle = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bundle)
GUIDE = bundle.DESKTOP / "guide"
DMG = "NLOS-Survey-macOS-arm64.dmg"
HDIUTIL = "/usr/bin/hdiutil"
DITTO = "/usr/bin/ditto"


def documents(source, stage, pdf):
    files = {"安装与交接.html": GUIDE / "index.html", "巡检记录模板.csv": GUIDE / "巡检记录模板.csv",
             "试用记录.html": GUIDE / "试用记录.html"}
    if pdf is not None:
        files["安装与交接.pdf"] = pdf
    digests = {}
    for name, path in files.items():
        # Take one bounded snapshot. A locally generated PDF can have mode 0600.
        with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
            info = os.fstat(stream.fileno())
            bundle.require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1
                           and 0 < info.st_size <= bundle.MAX_ARCHIVE,
                           "invalid guide file")
            data = stream.read(info.st_size + 1)
        bundle.require(len(data) == info.st_size, "guide changed while reading")
        if name.endswith(".pdf"):
            bundle.require(data.startswith(b"%PDF-"), "expected a PDF guide")
        digests[name] = hashlib.sha256(data).hexdigest()
        for folder in (source, stage):
            with (folder / name).open("xb") as out:
                out.write(data)
            (folder / name).chmod(0o644)
    return digests


@contextmanager
def mounted(image, at):
    at.mkdir(mode=0o700)
    attached = False
    try:
        raw = bundle.command(HDIUTIL, "attach", "-readonly", "-nobrowse", "-noautoopen",
                             "-mountpoint", at, "-plist", image)
        attached = True
        entities = plistlib.loads(raw.encode())["system-entities"]
        here = [e for e in entities if e.get("mount-point") and Path(e["mount-point"]).samefile(at)]
        bundle.require(len(here) == 1 and os.statvfs(at).f_flag & os.ST_RDONLY,
                       "missing private read-only mount")
        yield at
    finally:
        # A failed attach or an unreadable plist can still leave a mounted volume.
        if attached or at.is_mount():
            try:
                bundle.command(HDIUTIL, "detach", at)
            except subprocess.CalledProcessError:
                # A transient reader can keep this private, read-only volume busy.
                if at.is_mount():
                    bundle.command(HDIUTIL, "detach", "-force", at)
                else:
                    raise
        bundle.require(not at.is_mount(), "trial volume still mounted")


def package(batch, expected, output, guide_pdf=None):
    bundle.require(re.fullmatch(bundle.HEX, expected), "expected a trusted SHA-256")
    if os.path.lexists(output):
        raise FileExistsError("output already exists")
    batch = batch.resolve(strict=True)
    bundle.require(output.parent.is_dir() and not output.parent.is_symlink(),
                   "expected an existing output parent directory")
    output = output.parent.resolve(strict=True) / output.name
    bundle.require(batch not in output.parents, "keep media separate from the build")
    receipt = bundle.verify(batch, expected)
    with tempfile.TemporaryDirectory(prefix=".survey-export-", dir=output.parent) as tmp:
        work = Path(tmp)
        source = work / "contents"
        source.mkdir()
        source.chmod(0o755)
        stage = work / "verified"
        stage.mkdir(mode=0o700)
        for name, key in [("manifest.json", "manifestSha256"), ("components.json", "componentsSha256"),
                          (bundle.ARCHIVE, "archiveSha256")]:
            bundle.copy_checked(batch / name, stage / name, receipt[key])
            (stage / name).chmod(0o644)
        # Never extract the caller's archive, even after validating that batch.
        bundle.command(DITTO, "-x", "-k", stage / bundle.ARCHIVE, source)
        bundle.require(list(source.iterdir()) == [source / bundle.APP], "unexpected archive root")
        manifest = json.loads((stage / "manifest.json").read_bytes())
        app = bundle.inspect_app(source / bundle.APP, receipt["pin"], extracted=True)
        bundle.require(all(manifest[k] == v for k, v in app.items()), "unexpected extracted app")
        bundle.normalize_app(source / bundle.APP)
        guides = documents(source, stage, guide_pdf)
        image = stage / DMG
        bundle.command(HDIUTIL, "create", "-fs", "HFS+", "-volname", "NLOS 巡检 · 内部试用",
                       "-format", "UDZO", "-srcfolder", source, "-quiet", image)
        image.chmod(0o644)
        bundle.command(HDIUTIL, "verify", "-quiet", image)
        with mounted(image, work / "mount") as volume:
            bundle.require(bundle.inspect_app(volume / bundle.APP, receipt["pin"], extracted=True) == app,
                           "disk image app mismatch")
            for name, digest in guides.items():
                bundle.require(bundle.sha256(volume / name) == digest == bundle.sha256(stage / name),
                               "disk image guide mismatch")
            bundle.command(DITTO, volume / bundle.APP, stage / bundle.APP)
        bundle.normalize_app(stage / bundle.APP)
        bundle.require(bundle.verify(stage, expected) == receipt, "copied release mismatch")
        names = {bundle.APP, bundle.ARCHIVE, "manifest.json", "components.json", DMG, *guides}
        bundle.require({f.name for f in stage.iterdir()} == names, "unexpected media contents")
        sums = stage / "SHA256SUMS"
        sums.write_text("".join(bundle.sha256(f) + "  " + f.name + "\n"
                                for f in sorted(stage.iterdir()) if f.is_file()), encoding="utf-8")
        sums.chmod(0o644)
        bundle.command("/usr/bin/shasum", "-a", "256", "-c", sums.name, cwd=stage)
        result = dict(receipt, image=DMG, imageSha256=bundle.sha256(image),
                      checksumsSha256=bundle.sha256(sums))
        bundle.publish(stage, output)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--batch", type=Path, required=True)
    parser.add_argument("--expected-manifest-sha256", metavar="HEX", required=True)
    parser.add_argument("--output", type=Path, required=True, help="new, exclusive output directory")
    parser.add_argument("--guide-pdf", type=Path, help="optional trusted local PDF guide")
    args = parser.parse_args()
    try:
        bundle.require(sys.platform == "darwin" and platform.machine() == "arm64", "requires macOS arm64")
        result = package(args.batch, args.expected_manifest_sha256, args.output, args.guide_pdf)
    except (OSError, KeyError, ValueError, TypeError, zipfile.BadZipFile, plistlib.InvalidFileException,
            subprocess.CalledProcessError) as error:
        parser.exit(1, f"Media packaging failed: {error}\n")
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
