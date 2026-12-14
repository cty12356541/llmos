"""Local packaging invariants. No package is installed or launched by these tests."""
import importlib.util
import os
from pathlib import Path
import plistlib
import stat
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

SPEC = importlib.util.spec_from_file_location(
    "survey_bundle", Path(__file__).with_name("build-survey-trial.py")
)
bundle = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bundle)


class BuildTrialTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)

    def test_build_refuses_existing_and_dangling_outputs_before_assembly(self):
        out = self.root / "new"
        out.mkdir()
        prior = out / "old"
        prior.write_text("preserve me")
        link = self.root / "alias"
        link.symlink_to(out, target_is_directory=True)
        dangling = self.root / "dangling"
        dangling.symlink_to(self.root / "absent")
        with patch.object(bundle, "assemble") as assemble:
            for path in [out, prior, link, dangling]:
                with self.subTest(path=path), self.assertRaises(FileExistsError):
                    bundle.build(path, None, False)
            assemble.assert_not_called()
        self.assertEqual(prior.read_text(), "preserve me")
        self.assertTrue(link.is_symlink() and dangling.is_symlink())

    def complete_stage(self, stage, env):
        self.assertNotIn(stage, Path(env["CARGO_TARGET_DIR"]).parents)
        (stage / bundle.APP).mkdir()
        for name in [bundle.ARCHIVE, "components.json", "manifest.json"]:
            (stage / name).write_bytes(b"fixture")
        return {"manifestSha256": bundle.sha256(stage / "manifest.json")}

    def test_failed_build_is_private_and_retryable(self):
        output = self.root / "release"

        def partial(stage, _env):
            (stage / bundle.APP).mkdir()
            (stage / bundle.ARCHIVE).write_bytes(b"partial")
            self.assertFalse(output.exists())
            raise OSError("full")

        with patch.object(bundle, "assemble", partial):
            for _ in range(2):
                with self.assertRaisesRegex(OSError, "full"):
                    bundle.build(output, None, False)
                self.assertEqual(list(self.root.iterdir()), [])

    def test_incomplete_or_failed_publication_leaves_no_release(self):
        output = self.root / "release"

        def incomplete(stage, env):
            result = self.complete_stage(stage, env)
            (stage / "manifest.json").unlink()
            return result

        with patch.object(bundle, "assemble", incomplete), self.assertRaises(bundle.Invalid):
            bundle.build(output, None, False)
        self.assertEqual(list(self.root.iterdir()), [])
        with patch.object(bundle, "assemble", self.complete_stage), \
                patch.object(bundle, "publish", side_effect=OSError("no space")), \
                self.assertRaisesRegex(OSError, "no space"):
            bundle.build(output, None, False)
        self.assertEqual(list(self.root.iterdir()), [])

    @unittest.skipUnless(sys.platform == "darwin", "requires macOS exclusive directory rename")
    def test_publish_is_exclusive_even_if_destination_appears_during_build(self):
        output = self.root / "release"

        def competing(stage, env):
            self.assertFalse(output.exists())
            output.mkdir()
            return self.complete_stage(stage, env)

        with patch.object(bundle, "assemble", competing), self.assertRaises(FileExistsError):
            bundle.build(output, None, False)
        self.assertEqual(list(output.iterdir()), [])
        output.rmdir()
        with patch.object(bundle, "assemble", self.complete_stage):
            receipt = bundle.build(output, None, False)
        self.assertEqual({p.name for p in output.iterdir()},
                         {bundle.APP, bundle.ARCHIVE, "components.json", "manifest.json"})
        self.assertEqual(receipt["manifestSha256"], bundle.sha256(output / "manifest.json"))

    def test_release_cannot_include_the_build_cache(self):
        output = self.root / "release"
        for cache in (output, output / "target", self.root):
            with self.subTest(cache=cache), self.assertRaises(bundle.Invalid):
                bundle.build(output, cache, False)
        self.assertFalse(output.exists())

    def test_build_env_is_offline_and_has_no_signing_or_injection_settings(self):
        dirty = {
            "LLMOS_SURVEY_PIN": "external",
            "APPLE_SIGNING_IDENTITY": "external",
            "TAURI_CONFIG": "{}",
            "NODE_OPTIONS": "--require /tmp/plugin",
            "CARGO_BUILD_TARGET": "x86_64-apple-darwin",
            "RUSTFLAGS": "-C target-cpu=native",
            "DYLD_INSERT_LIBRARIES": "bad",
            "HTTPS_PROXY": "bad",
            "OPENAI_API_KEY": "bad",
        }
        with patch.dict(os.environ, dirty):
            clean = bundle.build_environment(self.root, False)
        self.assertFalse(clean.keys() & dirty.keys())
        self.assertEqual(clean["CARGO_NET_OFFLINE"], "true")
        self.assertEqual(clean["CARGO_BUILD_JOBS"], "2")
        self.assertEqual(clean["MACOSX_DEPLOYMENT_TARGET"], "11.0")
        self.assertEqual(clean["CARGO_TARGET_DIR"], str(self.root))

    def test_minimum_system_must_match_the_apple_silicon_binary(self):
        sample = "Load command 11\n cmd LC_BUILD_VERSION\n cmdsize 32\n platform 1\n minos 11.0\n sdk 26.5\n"
        self.assertEqual(bundle.parse_macos(sample), "11.0")
        for bad in ["", sample * 2, sample.replace("11.0", "10.13"), sample.replace("platform 1", "platform 2")]:
            with self.subTest(bad=bad), self.assertRaises(bundle.Invalid):
                bundle.parse_macos(bad)

    def test_pin_binds_one_package_worker_and_public_key(self):
        worker = self.root / "worker"
        worker.write_bytes(b"fixture payload")
        worker.chmod(0o755)
        package = self.root / "sealed"
        key = bytes(range(32))
        package.write_bytes(b"header" + key + worker.read_bytes())
        package.chmod(0o644)
        pin = bundle.sha256(package) + ":" + key.hex()
        bundle.check_pin(pin, package, worker)
        for bad in [pin.upper(), pin + "\nextra", pin[:-1], "0" * 64 + ":" + key.hex(),
                    bundle.sha256(package) + ":" + ("0" * 64)]:
            with self.subTest(pin=bad), self.assertRaises(bundle.Invalid):
                bundle.check_pin(bad, package, worker)
        worker.write_bytes(b"resigned payload")
        with self.assertRaises(bundle.Invalid):
            bundle.check_pin(pin, package, worker)

    def test_readback_enforces_runtime_permissions_type_and_size(self):
        worker, package = self.root / "worker", self.root / "package"
        key = bytes(range(32))
        worker.write_bytes(b"test-worker")
        package.write_bytes(key + worker.read_bytes())
        pin = bundle.sha256(package) + ":" + key.hex()
        for target, mode in [(worker, 0o644), (worker, 0o775), (package, 0o664),
                             (worker, 0o4755), (package, 0o4644)]:
            worker.chmod(0o755)
            package.chmod(0o644)
            target.chmod(mode)
            with self.subTest(target=target, mode=mode), self.assertRaises(bundle.Invalid):
                bundle.check_pin(pin, package, worker)
        package.chmod(0o644)
        link = self.root / "link"
        link.symlink_to(worker)
        with self.assertRaises(bundle.Invalid):
            bundle.check_pin(pin, package, link)
        for file, limit in [(worker, 16 * 1024 * 1024), (package, 16 * 1024 * 1024 + 1024)]:
            original = file.read_bytes()
            with file.open("ab") as stream:
                stream.truncate(limit + 1)
            with self.subTest(target=file), self.assertRaisesRegex(bundle.Invalid, "size"):
                bundle.check_pin(pin, package, worker)
            file.write_bytes(original)

    @unittest.skipUnless(sys.platform == "darwin", "requires macOS ditto")
    def test_group_writable_umask_cannot_break_the_sealed_zip(self):
        built = self.root / "cached"
        built.write_bytes(b"test-worker")
        built.chmod(0o775)
        app = self.root / bundle.APP
        worker, package = app / bundle.WORKER, app / bundle.PACKAGE
        worker.parent.mkdir(parents=True)
        package.parent.mkdir(parents=True)
        key = bytes(range(32))

        def seal(_binary, executable, output, **_options):
            output.write_bytes(key + executable.read_bytes())
            return bundle.sha256(output) + ":" + key.hex()

        def sign(path, _identifier):
            self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o755)

        old = os.umask(0o002)
        try:
            with patch.object(bundle, "compile_bin", return_value=built), \
                    patch.object(bundle, "macho"), patch.object(bundle, "signature"), \
                    patch.object(bundle, "sign", sign), patch.object(bundle, "command", seal):
                pin = bundle.seal_payloads({}, worker, package)
            self.assertEqual(stat.S_IMODE(built.stat().st_mode), 0o775)
            bundle.normalize_app(app)
            archive = self.root / bundle.ARCHIVE
            bundle.command("/usr/bin/xattr", "-w", "user.survey-test", "fixture", worker)
            bundle.archive_app(app, archive)
            self.assertEqual(bundle.command("/usr/bin/xattr", "-p", "user.survey-test", worker), "fixture")
            with zipfile.ZipFile(archive) as sealed:
                self.assertFalse(any("/._" in item.filename for item in sealed.infolist()))
            bundle.check_zip(archive)
            unpack = self.root / "unpacked"
            bundle.command("/usr/bin/ditto", "-x", "-k", archive, unpack)
            readback = unpack / bundle.APP
            bundle.check_pin(pin, readback / bundle.PACKAGE, readback / bundle.WORKER)
            self.assertEqual(stat.S_IMODE((readback / bundle.WORKER).stat().st_mode), 0o755)
            self.assertEqual(stat.S_IMODE((readback / bundle.PACKAGE).stat().st_mode), 0o644)
            plain = self.root / "plain"
            bundle.command("/usr/bin/unzip", "-q", archive, "-d", plain)
            self.assertEqual(sorted(p.relative_to(app) for p in app.rglob("*")),
                             sorted(p.relative_to(plain / bundle.APP) for p in (plain / bundle.APP).rglob("*")))
        finally:
            os.umask(old)

    def test_local_sources_cover_crates_and_wire_schema_but_ignore_build_products(self):
        inputs = [
            "crates/nlos-artifact/Cargo.toml", "crates/nlos-artifact/src/sub/store.rs",
            "crates/nlos-schema/Cargo.toml", "crates/nlos-schema/build.rs",
            "schema/nlos/sabi/v1/envelope.proto", "schema/nlos/sabi/v1/deprecation-manifest.yaml",
        ]
        for name in inputs:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"v1")
        with patch.object(bundle, "ROOT", self.root):
            prior = bundle.local_sources()
            for name in inputs:
                path = self.root / name
                path.write_bytes(b"v2")
                with self.subTest(name=name):
                    self.assertNotEqual(prior, bundle.local_sources())
                path.write_bytes(b"v1")
            for name in ["crates/nlos-artifact/target/debug/build.rs",
                         "crates/nlos-schema/tests/results.json", "schema/golden/sample.hex"]:
                path = self.root / name
                path.parent.mkdir(parents=True)
                path.write_bytes(b"generated")
            self.assertEqual(prior, bundle.local_sources())

    def test_info_plist_identity_and_minimum_version_are_fixed(self):
        path = self.root / "Info.plist"
        valid = {
            "CFBundleExecutable": "llmos-desktop",
            "CFBundleIdentifier": "io.github.cty12356541.llmos-survey",
            "CFBundlePackageType": "APPL",
            "LSMinimumSystemVersion": "11.0",
        }
        path.write_bytes(plistlib.dumps(valid))
        bundle.check_plist(path)
        for field in valid:
            path.write_bytes(plistlib.dumps({**valid, field: "other"}))
            with self.assertRaises(bundle.Invalid):
                bundle.check_plist(path)

    def test_zip_paths_are_checked_before_ditto(self):
        root = bundle.APP + "/Contents/"
        for member in ["outside", "/absolute", root + "../../file", root + r"a\b",
                       root + "bad:name", root + "./shadow"]:
            with self.subTest(member=member):
                self.check_bad_archive([(member, stat.S_IFREG)])
        self.check_bad_archive([(root + "link", stat.S_IFLNK)])
        self.check_bad_archive([(root + "Name", stat.S_IFREG), (root + "name", stat.S_IFREG)])

    def test_ditto_utf8_bytes_without_language_flag_are_read_correctly(self):
        path = self.root / "utf8.zip"
        with zipfile.ZipFile(path, "w") as archive:
            info = zipfile.ZipInfo(bundle.APP + "/Contents/Info.plist")
            info.external_attr = (stat.S_IFREG | 0o644) << 16
            archive.writestr(info, b"fixture")
        data = bytearray(path.read_bytes())
        # Match the raw UTF-8 spelling seen in ditto's archive on arm64.
        for header, offset in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)]:
            data[data.index(header) + offset + 1] &= ~0x08
        path.write_bytes(data)
        bundle.check_zip(path)

    def check_bad_archive(self, entries):
        path = self.root / "candidate.zip"
        with zipfile.ZipFile(path, "w") as archive:
            for member, mode in entries:
                info = zipfile.ZipInfo(member)
                info.external_attr = (mode | 0o644) << 16
                archive.writestr(info, b"x")
        with self.assertRaises(bundle.Invalid):
            bundle.check_zip(path)

    def test_zip_permissions_include_directories_and_metadata(self):
        path = self.root / "permissions.zip"
        for member, mode in [("", 0o775), ("Contents/", 0o755 | stat.S_ISVTX),
                             (bundle.HOST, 0o775), (bundle.WORKER, 0o644),
                             ("Contents/Info.plist", 0o664), ("Contents/Resources/._icon.icns", 0o666),
                             ("Contents/_CodeSignature/CodeResources", 0o755)]:
            info = zipfile.ZipInfo(bundle.APP + "/" + member)
            kind = stat.S_IFDIR if info.is_dir() else stat.S_IFREG
            info.external_attr = (kind | mode) << 16
            with zipfile.ZipFile(path, "w") as archive:
                archive.writestr(info, b"" if info.is_dir() else b"x")
            with self.subTest(member=member), self.assertRaises(bundle.Invalid):
                bundle.check_zip(path)

    def test_signing_and_readback_cover_every_bundle_entry(self):
        app = self.root / bundle.APP
        for name in (bundle.HOST, bundle.WORKER, bundle.PACKAGE,
                     "Contents/Info.plist", "Contents/Resources/any.icns"):
            target = app / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(b"fixture")
        for item in [app, *app.rglob("*")]:
            item.chmod(0o775 if item.is_dir() else 0o664)

        def sign(root, identifier):
            self.assertEqual(identifier, bundle.IDENTIFIER)
            for item in [root, *root.rglob("*")]:
                executable = item in [root / bundle.HOST, root / bundle.WORKER]
                self.assertEqual(stat.S_IMODE(item.stat().st_mode),
                                 0o755 if item.is_dir() or executable else 0o644)
            generated = root / "Contents/_CodeSignature/CodeResources"
            generated.parent.mkdir()
            generated.parent.chmod(0o775)
            generated.write_bytes(b"fixture")
            generated.chmod(0o664)

        with patch.object(bundle, "sign", sign):
            bundle.sign_app(app)
        initial = bundle.file_hashes(app)
        for item in [app, *app.rglob("*")]:
            expected = stat.S_IMODE(item.stat().st_mode)
            self.assertEqual(expected, 0o755 if item.is_dir() or
                             item in [app / bundle.HOST, app / bundle.WORKER] else 0o644)
            for mode in (expected | 0o020, expected | 0o002, expected ^ 0o100):
                item.chmod(mode)
                with self.subTest(item=item, mode=mode), self.assertRaises(bundle.Invalid):
                    bundle.file_hashes(app)
            item.chmod(expected)
        for item in [app, *app.rglob("*")]:
            item.chmod(stat.S_IMODE(item.stat().st_mode) & 0o700)
        self.assertEqual(initial, bundle.file_hashes(app, extracted=True))

    def test_symlinked_payload_and_extras_are_not_distribution_inputs(self):
        app = self.root / bundle.APP
        app.mkdir()
        app.chmod(0o755)
        (app / "external").symlink_to(self.root)
        with self.assertRaises(bundle.Invalid):
            bundle.file_hashes(app)
        original = stat.S_IMODE(self.root.stat().st_mode)
        with self.assertRaises(bundle.Invalid):
            bundle.normalize_app(app)
        self.assertEqual(stat.S_IMODE(self.root.stat().st_mode), original)

    def test_wrong_manifest_anchor_stops_before_archive_inspection(self):
        (self.root / "manifest.json").write_text("{}\n")
        (self.root / "manifest.json").chmod(0o644)
        with patch.object(bundle, "check_zip") as check:
            with self.assertRaises(bundle.Invalid):
                bundle.verify(self.root, "f" * 64)
            check.assert_not_called()

    def test_new_archive_rejects_appledouble_even_if_the_tool_succeeds(self):
        archive = self.root / bundle.ARCHIVE
        with zipfile.ZipFile(archive, "w") as contents:
            contents.writestr(bundle.APP + "/Contents/._Info.plist", b"unexpected")
        with patch.object(bundle, "command"), self.assertRaisesRegex(bundle.Invalid, "AppleDouble"):
            bundle.archive_app(self.root / bundle.APP, archive)

    def verifier_fixture(self):
        archive = self.root / bundle.ARCHIVE
        listing = self.root / "components.json"
        manifest = self.root / "manifest.json"
        listing.write_bytes(b"{}")
        with zipfile.ZipFile(archive, "w") as contents:
            entry = zipfile.ZipInfo(bundle.APP + "/Contents/Info.plist")
            entry.external_attr = (stat.S_IFREG | 0o644) << 16
            contents.writestr(entry, b"fixture")
        fields = dict(schema=bundle.SCHEMA, archive=bundle.ARCHIVE, pin="fixture",
                      archiveSha256=bundle.sha256(archive), componentsSha256=bundle.sha256(listing),
                      executableSha256="host", workerSha256="worker", packageSha256="package",
                      publisherKey="publisher")
        manifest.write_bytes(bundle.canonical(fields))
        for item in [archive, manifest, listing]:
            item.chmod(0o644)
        return fields, bundle.sha256(manifest), manifest, archive

    @staticmethod
    def extract_fixture(_tool, _extract, _zip, archive, folder):
        with zipfile.ZipFile(archive) as contents:
            contents.extractall(folder)

    def test_manifest_rotation_cannot_pair_a_trusted_hash_with_a_different_archive(self):
        fields, expected, manifest, archive = self.verifier_fixture()
        real = bundle.hashlib.sha256
        rotations = []

        class RotateAfterHash:
            def __init__(self, *args):
                self.digest = real(*args)
                self.update = self.digest.update

            def hexdigest(self):
                result = self.digest.hexdigest()
                if result == expected and not rotations:
                    rotations.append(True)
                    with zipfile.ZipFile(archive, "a") as contents:
                        contents.comment = b"different release"
                    replacement = dict(fields, archiveSha256=real(archive.read_bytes()).hexdigest())
                    manifest.write_bytes(bundle.canonical(replacement))
                return result

        with patch.object(bundle.hashlib, "sha256", RotateAfterHash), \
                patch.object(bundle, "command", self.extract_fixture), \
                patch.object(bundle, "inspect_app", return_value={}), \
                self.assertRaisesRegex(bundle.Invalid, "digest"):
            bundle.verify(self.root, expected)
        self.assertEqual(rotations, [True])

    def test_zip_inspection_and_extraction_share_the_verified_bounded_copy(self):
        fields, expected, _manifest, source = self.verifier_fixture()
        original_check = bundle.check_zip
        checked = []

        def rotate(archive):
            original_check(archive)
            checked.append(archive)
            with zipfile.ZipFile(source, "a") as contents:
                contents.comment = b"replaced after inspection"

        def extract(*args):
            self.assertEqual(checked, [args[-2]])
            self.assertNotEqual(source, args[-2])
            self.assertEqual(bundle.sha256(args[-2]), fields["archiveSha256"])
            self.extract_fixture(*args)

        with patch.object(bundle, "command", extract), patch.object(bundle, "check_zip", rotate), \
                patch.object(bundle, "inspect_app", return_value={}):
            self.assertEqual(bundle.verify(self.root, expected), bundle.receipt(fields, expected))
        self.assertFalse(checked[0].exists())
        self.assertNotEqual(bundle.sha256(source), fields["archiveSha256"])

    def test_lock_inventory_omits_registry_paths_and_credentials(self):
        lock = self.root / "Cargo.lock"
        lock.write_text('version = 4\n\n[[package]]\nname = "tool"\nversion = "1.2.3"\n'
                        'source = "registry+https://private.invalid/token"\nchecksum = "' + "9" * 64 + '"\n')
        self.assertEqual(bundle.rust_packages(lock), [
            {"name": "tool", "version": "1.2.3", "checksum": "9" * 64}
        ])


if __name__ == "__main__":
    unittest.main()
