"""Offline media tests using a synthetic batch and no GUI or disk devices."""
import importlib.util
import os
from pathlib import Path
import plistlib
import shutil
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import zipfile

SPEC = importlib.util.spec_from_file_location(
    "media", Path(__file__).resolve().with_name("package-survey-media.py"))
media = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(media)
bundle = media.bundle


class MediaTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.batch = self.root / "batch"
        self.output = self.root / "handover"
        app = self.batch / bundle.APP
        app.mkdir(parents=True)
        (app / "fixture").write_bytes(b"verified app")
        bundle.normalize_app(app)
        archive = self.batch / bundle.ARCHIVE
        with zipfile.ZipFile(archive, "w") as z:
            z.write(app / "fixture", bundle.APP + "/fixture")
        listing = self.batch / "components.json"
        listing.write_bytes(b"{}")
        self.manifest = self.batch / "manifest.json"
        self.manifest.write_bytes(bundle.canonical({
            "schema": bundle.SCHEMA, "archive": bundle.ARCHIVE, "pin": "test",
            "publisherKey": "test", "archiveSha256": bundle.sha256(archive),
            "componentsSha256": bundle.sha256(listing), "workerSha256": "test",
            "executableSha256": "test", "packageSha256": "test",
        }))
        for file in (archive, listing, self.manifest):
            file.chmod(0o644)
        self.digest = bundle.sha256(self.manifest)
        self.guide = self.root / "guide"
        self.guide.mkdir()
        for name in ("index.html", "巡检记录模板.csv", "试用记录.html"):
            (self.guide / name).write_bytes(name.encode() + b"\r\n")
        self.pdf = self.root / "source.pdf"
        self.pdf.write_bytes(b"%PDF-1.5\nfixture\n%%EOF\n")
        self.pdf.chmod(0o600)
        self.attached = False
        self.fault = None
        for obj, field, value in (
            (media, "GUIDE", self.guide), (bundle, "command", self.command),
            (bundle, "inspect_app", self.inspect), (bundle, "publish", Path.rename),
            (os, "statvfs", lambda _: SimpleNamespace(f_flag=0 if self.fault == "writable" else os.ST_RDONLY)),
        ):
            guard = patch.object(obj, field, value)
            guard.start()
            self.addCleanup(guard.stop)

    def inspect(self, app, pin, **kwargs):
        self.assertEqual((app / "fixture").read_bytes(), b"verified app")
        return {"pin": pin}

    def command(self, tool, *args, cwd=None):
        if tool == "/usr/bin/ditto":
            if args[0] == "-x":
                archive, dest = args[-2:]
                self.assertNotEqual(archive.parent, self.batch)
                with zipfile.ZipFile(archive) as z:
                    z.extractall(dest)
            else:
                shutil.copytree(*args)
        elif tool == "/usr/bin/shasum":
            for line in (cwd / "SHA256SUMS").read_text().splitlines():
                digest, name = line.split("  ")
                self.assertEqual(bundle.sha256(cwd / name), digest)
        else:
            self.assertEqual(tool, "/usr/bin/hdiutil")
            if args[0] == "create":
                self.source = args[args.index("-srcfolder") + 1]
                args[-1].write_bytes(b"disk image")
            elif args[0] == "attach":
                self.assertTrue({"-readonly", "-nobrowse", "-noautoopen"} <= set(args))
                self.mount = args[args.index("-mountpoint") + 1]
                self.assertEqual(self.mount.parent.parent, self.root)
                self.assertEqual(self.mount.stat().st_mode & 0o077, 0)
                self.attached = True
                shutil.copytree(self.source, self.mount, dirs_exist_ok=True)
                if self.fault == "plist":
                    return "not plist"
                if self.fault == "copy":
                    (self.mount / "试用记录.html").write_bytes(b"changed")
                return plistlib.dumps({"system-entities": [{"mount-point": str(self.mount)}]}).decode()
            elif args[0] == "detach":
                self.assertEqual(args[-1], self.mount)
                self.attached = False
            else:
                self.assertEqual(args[0], "verify")

    def test_fixed_names_receipt_bytes_and_optional_pdf(self):
        for pdf in (None, self.pdf):
            dest = self.root / ("with" if pdf else "without")
            result = media.package(self.batch, self.digest, dest, pdf)
            names = {bundle.APP, bundle.ARCHIVE, "manifest.json", "components.json", "SHA256SUMS",
                     "安装与交接.html", "试用记录.html", "巡检记录模板.csv", "NLOS-Survey-macOS-arm64.dmg"}
            if pdf:
                names.add("安装与交接.pdf")
                self.assertEqual((dest / "安装与交接.pdf").read_bytes(), pdf.read_bytes())
            self.assertEqual({p.name for p in dest.iterdir()}, names)
            self.assertEqual((dest / "安装与交接.html").read_bytes(), (self.guide / "index.html").read_bytes())
            self.assertEqual(result["manifestSha256"], self.digest)
            self.assertEqual(result["imageSha256"], bundle.sha256(dest / media.DMG))
            self.assertFalse(self.attached)

    def test_invalid_mount_or_changed_guide_detaches_and_never_publishes(self):
        for failure in ("plist", "writable", "copy"):
            self.fault = failure
            with self.assertRaises((ValueError, plistlib.InvalidFileException)):
                media.package(self.batch, self.digest, self.output)
            self.assertFalse(self.attached)
            self.assertFalse(self.output.exists())
            self.assertFalse(self.mount.exists())

    def test_untrusted_or_changed_batch_never_reaches_image_creation(self):
        with self.assertRaises(bundle.Invalid):
            media.package(self.batch, "0" * 64, self.output)
        verify = bundle.verify

        def changed(*args):
            receipt = verify(*args)
            (self.batch / bundle.ARCHIVE).write_bytes(b"replaced")
            return receipt

        with patch.object(bundle, "verify", changed), self.assertRaises(bundle.Invalid):
            media.package(self.batch, self.digest, self.output)
        self.assertFalse(hasattr(self, "source"))
        self.assertFalse(self.output.exists())

    def test_rejects_existing_directory_and_misdirected_documents(self):
        self.output.mkdir()
        with self.assertRaises(FileExistsError):
            media.package(self.batch, self.digest, self.output)
        self.assertEqual(list(self.output.iterdir()), [])
        self.output.rmdir()
        self.pdf.unlink()
        self.pdf.symlink_to(self.manifest)
        with self.assertRaises((OSError, ValueError)):
            media.package(self.batch, self.digest, self.output, self.pdf)
        self.assertFalse(self.output.exists())


if __name__ == "__main__":
    unittest.main()
