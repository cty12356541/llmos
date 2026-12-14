"""Installation handoff invariants using only temporary, synthetic files."""
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import shutil
import tempfile
import unittest
from unittest.mock import Mock, patch
import zipfile

SPEC = importlib.util.spec_from_file_location(
    "survey_matrix", Path(__file__).with_name("check-survey-install.py")
)
matrix = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(matrix)
bundle = matrix.bundle


class InstallationTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.source = self.root / "caller" / "batch"
        self.dest = self.root / "case" / "A"
        self.dest.parent.mkdir(mode=0o700)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.replace(matrix, "ROOT", self.repo)
        # Model only Mach-O tools, the CLI boundary and ditto. Use the real
        # manifest, inventory, signature-pin comparison and file hashes.
        self.replace(bundle, "macho", lambda _path: {"architecture": "arm64"})
        self.replace(bundle, "signature", lambda *_: "a" * 40)
        self.process = Mock()
        self.process.check_output.side_effect = self.verify
        self.process.run.side_effect = self.ditto
        self.process.Popen.side_effect = AssertionError("unexpected desktop launch")
        self.replace(matrix, "subprocess", self.process)
        self.release()

    def replace(self, obj, name, value):
        guard = patch.object(obj, name, value)
        guard.start()
        self.addCleanup(guard.stop)

    def release(self):
        app = self.source / matrix.APP
        worker = b"worker fixture"
        key = bytes(range(32))
        files = {
            bundle.WORKER: worker,
            bundle.PACKAGE: b"package" + key + worker,
            "Contents/Resources/icon.icns": b"icon",
            "Contents/_CodeSignature/CodeResources": b"resources",
            "Contents/Info.plist": plistlib.dumps({
                "CFBundleExecutable": "llmos-desktop", "CFBundleIdentifier": matrix.APP_ID,
                "CFBundlePackageType": "APPL", "LSMinimumSystemVersion": "11.0",
            }),
        }
        for name, data in files.items():
            path = app / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        pin = bundle.sha256(app / bundle.PACKAGE) + ":" + key.hex()
        (app / bundle.HOST).write_bytes(b"host " + pin.encode())
        self.modes(app)
        self.archive = self.source / bundle.ARCHIVE
        with zipfile.ZipFile(self.archive, "w") as archive:
            for path in app.rglob("*"):
                archive.write(path, path.relative_to(self.source))
        listing = self.source / "components.json"
        listing.write_bytes(b"{}")
        info = bundle.inspect_app(app, pin)
        manifest = dict(info, schema=bundle.SCHEMA, archive=bundle.ARCHIVE,
                        archiveSha256=bundle.sha256(self.archive), componentsSha256=bundle.sha256(listing))
        self.manifest = self.source / "manifest.json"
        self.manifest.write_bytes(bundle.canonical(manifest))
        for file in (self.manifest, self.archive, listing):
            file.chmod(0o644)
        self.digest = bundle.sha256(self.manifest)
        self.receipt = bundle.receipt(manifest, self.digest)

    @staticmethod
    def modes(app):
        app.chmod(0o755)
        for path in app.rglob("*"):
            executable = path.relative_to(app).as_posix() in (bundle.HOST, bundle.WORKER)
            path.chmod(0o755 if path.is_dir() or executable else 0o644)

    def verify(self, args, *, cwd):
        self.assertEqual(cwd, self.repo)
        self.stage = Path(args[args.index("--verify") + 1])
        self.assertTrue(self.stage.is_absolute())
        self.assertEqual(self.stage.parent, self.dest.parent)
        self.assertEqual(self.stage.stat().st_mode & 0o077, 0)
        for file in ("manifest.json", bundle.ARCHIVE, "components.json"):
            self.assertEqual((self.stage / file).stat().st_mode & 0o777, 0o644)
        self.assertEqual(args[-1], self.digest)
        self.assertEqual(bundle.sha256(self.stage / "manifest.json"), self.digest)
        self.assertEqual(bundle.sha256(self.stage / bundle.ARCHIVE), self.receipt["archiveSha256"])
        self.assertEqual(bundle.sha256(self.stage / "components.json"), self.receipt["componentsSha256"])
        self.assertEqual(bundle.file_hashes(self.stage / matrix.APP),
                         json.loads(self.manifest.read_bytes())["files"])
        return json.dumps(self.receipt).encode()

    def ditto(self, args, *, check):
        self.assertTrue(check)
        self.assertEqual(args[0], "/usr/bin/ditto")
        if args[1:3] == ["-x", "-k"]:
            self.assertEqual(args[3], self.stage / bundle.ARCHIVE)
            with zipfile.ZipFile(args[3]) as archive:
                archive.extractall(args[4])
            self.modes(args[4] / matrix.APP)
        else:
            self.assertEqual(args[1], self.dest / matrix.APP)
            shutil.copytree(args[1], args[2])

    def extract(self, source=None):
        return matrix.extract([str(source or self.source), self.digest], self.dest)

    def test_same_relative_name_resolves_from_callers_directory_only(self):
        alternate = self.repo / "batch"
        alternate.mkdir()
        (alternate / "manifest.json").write_text("{}")
        original = Path.cwd()
        self.addCleanup(os.chdir, original)
        os.chdir(self.source.parent)
        self.assertEqual(self.extract("batch"), self.receipt)
        self.assertFalse(self.stage.exists())
        self.assertEqual((self.dest / "pin").read_text(), self.receipt["pin"])
        self.assertEqual(bundle.sha256(self.dest / "manifest.json"), self.digest)

    def test_source_zip_changed_after_manifest_check_never_reaches_ditto(self):
        read = matrix.trusted_manifest

        def swap(*args):
            result = read(*args)
            self.archive.write_bytes(b"a different batch")
            return result

        with patch.object(matrix, "trusted_manifest", swap), self.assertRaisesRegex(ValueError, "digest"):
            self.extract()
        self.process.check_output.assert_not_called()
        self.process.run.assert_not_called()
        self.assertEqual(list(self.dest.parent.iterdir()), [])

    def test_copy_preserves_distribution_checks_across_local_umasks(self):
        for mode in (0o002, 0o022, 0o077):
            old = os.umask(mode)
            try:
                with self.subTest(umask=mode):
                    self.assertEqual(self.extract(), self.receipt)
                    self.assertEqual((self.dest / "manifest.json").stat().st_mode & 0o777, 0o644)
                shutil.rmtree(self.dest)
            finally:
                os.umask(old)

    def test_copy_must_not_launder_writable_sources_or_hard_links(self):
        for name in ("manifest.json", bundle.ARCHIVE, "components.json"):
            alias = self.root / "side"
            os.link(self.source / name, alias)
            try:
                with self.subTest(name=name), self.assertRaises(ValueError):
                    self.extract()
            finally:
                alias.unlink()
        self.archive.chmod(0o664)
        with self.assertRaises(ValueError):
            self.extract()
        self.archive.chmod(0o644)
        os.link(self.source / matrix.APP / bundle.HOST, self.root / "alias")
        with self.assertRaises(ValueError):
            self.extract()
        self.process.check_output.assert_not_called()
        self.assertEqual(list(self.dest.parent.iterdir()), [])

    def test_no_second_lookup_of_original_path_after_verification(self):
        def move_source(*args, **kwargs):
            receipt = self.verify(*args, **kwargs)
            self.source.rename(self.source.with_name("old-batch"))
            self.source.mkdir()
            self.archive.write_bytes(b"other release")
            return receipt

        self.process.check_output.side_effect = move_source
        self.assertEqual(self.extract(), self.receipt)
        self.assertEqual(bundle.sha256(self.dest / matrix.APP / bundle.HOST),
                         self.receipt["executableSha256"])

    def test_changed_private_archive_or_different_receipt_is_refused(self):
        for change in ("zip", "receipt"):
            def substitute(*args, **kwargs):
                valid = self.verify(*args, **kwargs)
                if change == "zip":
                    (self.stage / bundle.ARCHIVE).write_bytes(b"changed")
                    return valid
                return json.dumps(dict(self.receipt, executableSha256="f" * 64)).encode()

            self.process.check_output.side_effect = substitute
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.extract()
            self.process.run.assert_not_called()
            self.assertFalse(self.dest.exists())

    def test_complete_file_map_rechecked_after_extraction(self):
        for name in (bundle.HOST, bundle.WORKER, bundle.PACKAGE, "Contents/Resources/icon.icns",
                     "Contents/_CodeSignature/CodeResources", "Contents/Resources/unlisted.icns"):
            def corrupt(*args, **kwargs):
                self.ditto(*args, **kwargs)
                with (self.dest / matrix.APP / name).open("ab") as target:
                    target.write(b"wrong")

            self.process.run.side_effect = corrupt
            with self.subTest(file=name), self.assertRaises(ValueError):
                self.extract()
            self.assertFalse((self.dest / "pin").exists())
            shutil.rmtree(self.dest)

    def test_final_application_copy_must_pass_before_launch(self):
        receipt = self.extract()

        def corrupt(args, **kwargs):
            self.ditto(args, **kwargs)
            (args[2] / "Contents/Resources/icon.icns").write_bytes(b"untrusted icon")

        self.process.run.side_effect = corrupt
        with self.assertRaisesRegex(ValueError, "manifest mismatch"):
            matrix.launch(self.dest, receipt)
        self.process.Popen.assert_not_called()
        (self.dest / "manifest.json").write_text("{}")
        with self.assertRaisesRegex(ValueError, "manifest digest"):
            matrix.launch(self.dest, receipt)
        self.process.Popen.assert_not_called()


if __name__ == "__main__":
    unittest.main()
