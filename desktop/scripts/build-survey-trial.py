#!/usr/bin/env python3
"""Build one internal, offline arm64 trial. Requires Xcode command line tools,
Rust, Node and desktop npm ci dependencies. This does not install or launch
the app. Ad hoc signing does not imply Developer ID or notarization.

Build on macOS arm64 from a dedicated checkout:
    python3 -B desktop/scripts/build-survey-trial.py --output /tmp/fresh-directory
Verify against the separately retained build receipt:
    python3 -B desktop/scripts/build-survey-trial.py --verify DIR --expected-manifest-sha256 HEX
"""
import argparse
from contextlib import contextmanager
import hashlib
from itertools import chain
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import unicodedata
import zipfile

ROOT = Path(__file__).resolve().parents[2]
DESKTOP = ROOT / "desktop"
TAURI = DESKTOP / "node_modules/.bin/tauri"
APP = "NLOS 巡检.app"
IDENTIFIER = "io.github.cty12356541.llmos-survey"
ARCHIVE = "llmos-survey-macos-arm64.zip"
HOST = "Contents/MacOS/llmos-desktop"
WORKER = "Contents/MacOS/field-survey-app"
PACKAGE = "Contents/Resources/survey.nlos-pkg"
LOCKS = ("examples/ecosystem-apps/Cargo.lock", "desktop/src-tauri/Cargo.lock",
         "desktop/package-lock.json")
HEX = r"[0-9a-f]{64}"
SCHEMA = "llmos.survey.trial.v1"
MAX_ARCHIVE = 256 * 1024 * 1024
MAX_WORKER_BYTES = 16 * 1024 * 1024  # survey-host/src/runtime.rs


class Invalid(ValueError):
    """A build or verification invariant failed."""


def require(condition, message):
    if not condition:
        raise Invalid(message)


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def canonical(data):
    return (json.dumps(data, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode()


def publish(stage, output):
    # Darwin's atomic no-replace operation also rejects an empty destination
    # directory. Checking first and then calling os.rename would lose that race.
    import ctypes

    rename = ctypes.CDLL(None, use_errno=True).renamex_np
    rename.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
    rename.restype = ctypes.c_int
    rename_excl = 0x00000004  # <sys/stdio.h> RENAME_EXCL
    if rename(os.fsencode(stage), os.fsencode(output), rename_excl) != 0:
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code), output)


def build_environment(cache, allow_network):
    home = Path.home()
    # Do not inherit Tauri config, Node injection, signing identities, tokens,
    # target overrides, proxies, loader variables, Rust wrappers or a prior pin.
    env = {k: os.environ[k] for k in ("HOME", "CARGO_HOME", "RUSTUP_HOME", "TMPDIR")
           if os.environ.get(k)}
    locations = [str(Path(tool).parent) for name in ("cargo", "rustc", "node", "npm")
                 if (tool := shutil.which(name))]
    remap = [(home, "/builder"), (ROOT, "/llmos"), (cache, "/target")]
    env.update(
        PATH=os.pathsep.join(dict.fromkeys(locations + ["/usr/bin", "/bin", "/usr/sbin", "/sbin"])),
        CI="true", LANG="en_US.UTF-8", MACOSX_DEPLOYMENT_TARGET="11.0",
        CARGO_TARGET_DIR=str(cache), CARGO_BUILD_JOBS="2",
        CARGO_NET_OFFLINE="false" if allow_network else "true",
        CARGO_ENCODED_RUSTFLAGS="\x1f".join(f"--remap-path-prefix={a}={b}" for a, b in remap),
        npm_config_offline="true", npm_config_userconfig="/dev/null",
        npm_config_fund="false", npm_config_audit="false",
    )
    return env


def command(*args, cwd=ROOT, env=None, log=False):
    # All inspection tools operate on files. Never execute an extracted worker.
    if env is None:
        env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "LANG": "en_US.UTF-8"}
    result = subprocess.run(
        args, cwd=cwd, env=env, check=True, stdin=subprocess.DEVNULL,
        stdout=sys.stderr if log else subprocess.PIPE,
        stderr=sys.stderr if log else subprocess.STDOUT,
    )
    return "" if log else result.stdout.decode("utf-8").strip()


def parse_macos(load_commands):
    blocks = re.split(r"(?m)^Load command [0-9]+\s*$", load_commands)
    versions = [b for b in blocks if re.search(r"(?m)^\s*cmd LC_BUILD_VERSION\s*$", b)]
    require(len(versions) == 1, "expected one LC_BUILD_VERSION")
    require(re.search(r"(?im)^\s*platform\s+(1|macos)\s*$", versions[0]), "wrong platform")
    require(re.search(r"(?m)^\s*minos\s+11\.0(?:\.0)?\s*$", versions[0]), "wrong Mach-O minos")
    return "11.0"


def macho(path):
    require(path.is_file() and not path.is_symlink() and os.access(path, os.X_OK),
            "missing or non-executable binary")
    require(command("/usr/bin/lipo", "-archs", path) == "arm64", "expected arm64 only")
    minimum = parse_macos(command("/usr/bin/otool", "-l", path))
    lines = command("/usr/bin/otool", "-L", path).splitlines()[1:]
    libs = [line.strip().split(" (compatibility version", 1)[0] for line in lines]
    require(libs and all(s.startswith(("/usr/lib/", "/System/Library/")) and ".." not in Path(s).parts
                         for s in libs), "unexpected dynamic dependency")
    return {"architecture": "arm64", "minimumSystemVersion": minimum, "libraries": sorted(libs)}


def check_plist(path):
    with path.open("rb") as source:
        info = plistlib.load(source)
    for key, expected in {
        "CFBundleExecutable": "llmos-desktop",
        "CFBundleIdentifier": IDENTIFIER,
        "CFBundlePackageType": "APPL",
        "LSMinimumSystemVersion": "11.0",
    }.items():
        require(info.get(key) == expected, f"unexpected {key}")


def sign(path, identifier):
    # Sign the outer app without --deep so the sealed worker remains byte-identical.
    command("/usr/bin/codesign", "--force", "--sign", "-", "--identifier", identifier,
            "--timestamp=none", path)


def signature(path, identifier):
    command("/usr/bin/codesign", "--verify", "--deep", "--strict", path)
    lines = command("/usr/bin/codesign", "--display", "--verbose=4", path).splitlines()
    require("Signature=adhoc" in lines and f"Identifier={identifier}" in lines,
            "unexpected signature or identifier")
    cdhash = next((s.split("=", 1)[1] for s in lines if s.startswith("CDHash=")), "")
    require(re.fullmatch("[0-9a-f]{40}", cdhash), "missing CDHash")
    return cdhash


def check_pin(pin, package, worker):
    require(isinstance(pin, str) and re.fullmatch(f"{HEX}:{HEX}", pin), "invalid public pin")
    # Keep both the staged app and ditto readback within runtime::read_file's
    # admission limits. This also rejects symlinks before opening their targets.
    for path, limit in [(worker, MAX_WORKER_BYTES), (package, MAX_WORKER_BYTES + 1024)]:
        info = path.lstat()
        require(stat.S_ISREG(info.st_mode), "invalid payload type")
        require(0 < info.st_size <= limit, "invalid payload size")
        require(not info.st_mode & 0o6022 and (path != worker or info.st_mode & 0o100),
                "invalid payload permissions")
    digest, public_key = pin.split(":")
    require(sha256(package) == digest, "package digest mismatch")
    # seal-survey validates the Ed25519 signature using the package authority.
    # Here check embedding and transport against that exact build-time pin.
    raw = package.read_bytes()
    require(bytes.fromhex(public_key) in raw and raw.count(worker.read_bytes()) == 1,
            "pinned key or signed worker is missing from the package")


def app_mode(name, directory):
    return 0o755 if directory or name in (HOST, WORKER) else 0o644


def check_mode(mode, expected, extracted=False):
    # Some extractors apply a stricter umask. The archive itself must always
    # carry the exact distribution modes, including directories and metadata.
    require(mode == expected or (extracted and mode in (expected & 0o750, expected & 0o700)),
            "unexpected trial file permissions")


def app_entries(app):
    for item in chain((app,), app.rglob("*")):
        info = item.lstat()
        directory = stat.S_ISDIR(info.st_mode)
        require(directory or (item != app and stat.S_ISREG(info.st_mode) and info.st_nlink == 1),
                "unexpected link or special file in app")
        name = item.relative_to(app).as_posix()
        yield item, name, directory, stat.S_IMODE(info.st_mode)


def normalize_app(app):
    for item, name, directory, mode in app_entries(app):
        expected = app_mode(name, directory)
        if mode != expected:
            item.chmod(expected)


def sign_app(app):
    # Only normalize our private copy. codesign may create the signature
    # directory and CodeResources using the builder's inherited umask.
    normalize_app(app)
    sign(app, IDENTIFIER)
    normalize_app(app)


def file_hashes(app, *, extracted=False):
    hashes = {}
    allowed = {HOST, WORKER, PACKAGE, "Contents/Info.plist", "Contents/_CodeSignature/CodeResources",
               "Contents/PkgInfo"}
    for item, name, directory, mode in app_entries(app):
        check_mode(mode, app_mode(name, directory), extracted)
        if directory:
            continue
        require(name in allowed or (item.parent == app / "Contents/Resources" and item.suffix == ".icns"),
                "unexpected file in app")
        hashes[name] = sha256(item)
    require((allowed - {"Contents/PkgInfo"}) <= hashes.keys(), "incomplete app bundle")
    return hashes


def inspect_app(app, pin, *, extracted=False):
    files = file_hashes(app, extracted=extracted)
    check_plist(app / "Contents/Info.plist")
    check_pin(pin, app / PACKAGE, app / WORKER)
    require(pin.encode() in (app / HOST).read_bytes(), "host is not bound to this release pin")
    host = macho(app / HOST)
    worker = macho(app / WORKER)
    worker["cdHash"] = signature(app / WORKER, IDENTIFIER + ".worker")
    host["cdHash"] = signature(app, IDENTIFIER)
    return {"bundle": APP, "bundleId": IDENTIFIER, "files": files, "host": host, "worker": worker,
            "pin": pin, "publisherKey": pin.split(":")[1], "packageSha256": files[PACKAGE],
            "executableSha256": files[HOST], "workerSha256": files[WORKER]}


def archive_app(app, archive):
    # A plain ZIP extractor materializes AppleDouble as extra files inside the
    # signed bundle. Omit those records while archiving our own staged build.
    command("/usr/bin/ditto", "-c", "-k", "--norsrc", "--noextattr", "--keepParent", app, archive)
    with zipfile.ZipFile(archive) as contents:
        require(not any(part.startswith("._") for item in contents.infolist()
                        for part in item.filename.split("/")), "unexpected AppleDouble in new ZIP")


def check_zip(path):
    require(path.is_file() and not path.is_symlink() and path.stat().st_size <= MAX_ARCHIVE,
            "unexpected archive size or type")
    with zipfile.ZipFile(path) as archive:
        members = archive.infolist()
        require(0 < len(members) <= 128 and sum(e.file_size for e in members) <= MAX_ARCHIVE,
                "archive contents exceed trial bounds")
        seen = set()
        for entry in members:
            # ditto can store UTF-8 bytes without the language-encoding flag.
            # zipfile's CP437 fallback must be reversed before checking names.
            original = entry.filename
            if not entry.flag_bits & 0x800:
                original = original.encode("cp437").decode("utf-8")
            name = original[:-1] if entry.is_dir() else original
            parts = name.split("/")
            require(parts[0] == APP and (len(parts) > 1 or entry.is_dir()) and
                    not any(part in ("", ".", "..") for part in parts) and
                    "\\" not in name and ":" not in name and name.isprintable() and
                    entry.orig_filename == entry.filename, "unsafe archive name")
            key = unicodedata.normalize("NFC", name).casefold()
            require(key not in seen, "duplicate archive name")
            seen.add(key)
            kind = stat.S_IFMT(entry.external_attr >> 16)
            require(kind in (0, stat.S_IFDIR if entry.is_dir() else stat.S_IFREG) and
                    not entry.flag_bits & 1, "link, special file or encrypted ZIP member")
            check_mode(stat.S_IMODE(entry.external_attr >> 16),
                       app_mode("/".join(parts[1:]), entry.is_dir()))
        require(archive.testzip() is None, "damaged archive")


def rust_packages(path):
    # Cargo.lock v4 uses literal, single-line fields for these three columns.
    # The macOS system Python can predate tomllib. Never copy source URLs.
    text = path.read_text(encoding="utf-8")
    require(re.search(r"(?m)^version = 4$", text), "unexpected Cargo.lock format")
    result = []
    for block in re.split(r"(?m)^\[\[package\]\]$", text)[1:]:
        fields = dict(re.findall(r'(?m)^(name|version|checksum) = "([A-Za-z0-9_.+-]+)"$', block))
        require("name" in fields and "version" in fields, "malformed Cargo.lock package")
        require("checksum" not in fields or re.fullmatch(HEX, fields["checksum"]),
                "unexpected Cargo.lock checksum")
        result.append(fields)
    require(result, "no Cargo.lock packages")
    return result


def npm_packages(path):
    lock = json.loads(path.read_bytes())
    packages = []
    for location, record in sorted(lock["packages"].items()):
        if not location:
            continue
        name = record.get("name", location.split("node_modules/")[-1])
        require(re.fullmatch(r"(?:@[\w.-]+/)?[\w.-]+", name) and
                re.fullmatch(r"[\w.+-]+", record["version"]), "unexpected npm identity")
        package = {"name": name, "version": record["version"]}
        if "integrity" in record:
            require(re.fullmatch(r"sha(?:1|256|384|512)-[A-Za-z0-9+/=]+", record["integrity"]),
                    "unexpected npm integrity")
            package["integrity"] = record["integrity"]
        packages.append(package)
    require(packages, "no npm packages")
    return packages


def components():
    return {
        "scope": "Entire workspace lockfiles, including development and platform alternatives. "
                 "This inventory does not identify which packages were linked or executed.",
        "lockfiles": {
            name: {"sha256": sha256(ROOT / name), "packages": (
                rust_packages(ROOT / name) if name.endswith(".lock") else npm_packages(ROOT / name)
            )} for name in LOCKS
        },
    }


def tree_digest(paths):
    entries = {p.relative_to(ROOT).as_posix(): sha256(p) for p in paths
               if p.is_file() and p.name != ".DS_Store" and p.suffix != ".pyc"}
    return hashlib.sha256(canonical(entries)).hexdigest()


def local_sources():
    # Include the workspace path dependencies conservatively, even when built
    # from a source export without .git. Do not walk target/, integration test
    # artifacts or schema/golden/. nlos-schema's build.rs reads schema/nlos/.
    def crates():
        for manifest in (ROOT / "crates").glob("*/Cargo.toml"):
            yield manifest
            yield manifest.parent / "build.rs"
            yield from (manifest.parent / "src").rglob("*")

    return {"crates/": tree_digest(crates()),
            "schema/nlos/": tree_digest((ROOT / "schema/nlos").rglob("*"))}


def source_snapshot(env):
    # Do not disclose local checkout names, repository URLs or untracked paths.
    inputs = [
        "Cargo.toml", "examples/ecosystem-apps/Cargo.toml",
        "examples/ecosystem-apps/field-survey-app/Cargo.toml",
        "desktop/package.json", "desktop/scripts/build-survey-trial.py",
        "desktop/src-tauri/Cargo.toml", "desktop/src-tauri/build.rs",
        "desktop/src-tauri/tauri.conf.json", "desktop/src-tauri/tauri.survey.conf.json",
        "desktop/src-tauri/survey-host/Cargo.toml", "desktop/src-tauri/icons/survey.svg",
    ]
    groups = [
        "examples/ecosystem-apps/field-survey-app/src", "desktop/src",
        "desktop/src-tauri/survey-host/src", "desktop/src-tauri/src",
        "desktop/src-tauri/capabilities",
    ]
    for pattern in ("*.html", "vite.config.*", "tsconfig*.json"):
        inputs.extend(p.relative_to(ROOT).as_posix() for p in DESKTOP.glob(pattern))
    if (ROOT / "rust-toolchain.toml").is_file():
        inputs.append("rust-toolchain.toml")
    files = {name: sha256(ROOT / name) for name in sorted(inputs)}
    files.update(local_sources())
    for name in groups:
        files[name + "/"] = tree_digest((ROOT / name).rglob("*"))
    result = {"inputs": files, "locks": {name: sha256(ROOT / name) for name in LOCKS}}
    if (ROOT / ".git").exists():
        result["commit"] = command("/usr/bin/git", "rev-parse", "HEAD", env=env)
        require(re.fullmatch("[a-f0-9]{40,64}", result["commit"]), "invalid git revision")
        result["trackedChanges"] = bool(command("/usr/bin/git", "status", "--porcelain",
                                              "--untracked-files=no", env=env))
    return result


def versions(env):
    tools = {
        "cargo": ("cargo", "--version"), "rustc": ("rustc", "--version"),
        "node": ("node", "--version"), "npm": ("npm", "--version"),
        "tauri": (TAURI, "--version"), "macOS": ("/usr/bin/sw_vers", "-productVersion"),
        "sdk": ("/usr/bin/xcrun", "--sdk", "macosx", "--show-sdk-version"),
    }
    result = {name: command(*args, env=env, cwd=DESKTOP) for name, args in tools.items()}
    for version in result.values():
        require(re.fullmatch(r"[\w .()+-]{1,120}", version), "unexpected tool version")
    return result


def receipt(manifest, digest):
    return {**{key: manifest[key] for key in (
        "archive", "archiveSha256", "pin", "publisherKey", "executableSha256",
        "workerSha256", "packageSha256", "componentsSha256")},
        "manifestSha256": digest}


@contextmanager
def open_regular(path):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        info = os.fstat(stream.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, "invalid release file type")
        check_mode(stat.S_IMODE(info.st_mode), 0o644)
        yield stream


def copy_checked(source, target, digest):
    with open_regular(source) as stream, target.open("xb") as out:
        require(os.fstat(stream.fileno()).st_size <= MAX_ARCHIVE, "oversized release file")
        while chunk := stream.read(1024 * 1024):
            require(out.tell() + len(chunk) <= MAX_ARCHIVE, "oversized release file")
            out.write(chunk)
    require(sha256(target) == digest, f"unexpected {target.name} digest")


def verify(directory, expected=None):
    # Hash and parse the same bounded bytes. A concurrent replacement of the
    # input directory must never combine a prior receipt with a new payload.
    with open_regular(directory / "manifest.json") as stream:
        raw = stream.read(1024 * 1024)
    require(len(raw) < 1024 * 1024, "invalid build manifest")
    digest = hashlib.sha256(raw).hexdigest()
    if expected is not None:
        require(digest == expected, "unexpected manifest digest")
    manifest = json.loads(raw)
    require(manifest["schema"] == SCHEMA and manifest["archive"] == ARCHIVE,
            "unexpected manifest schema or archive")
    with tempfile.TemporaryDirectory(prefix="llmos-readback-") as temporary:
        stage = Path(temporary)
        for name, field in [("components.json", "componentsSha256"), (ARCHIVE, "archiveSha256")]:
            copy_checked(directory / name, stage / name, manifest[field])
        # Hash, inspect, and extract one private snapshot of the same ZIP.
        archive = stage / ARCHIVE
        check_zip(archive)
        app_info = inspect_app(directory / APP, manifest["pin"])
        require(all(manifest[k] == v for k, v in app_info.items()), "bundle manifest mismatch")
        unpack = stage / "readback"
        unpack.mkdir(mode=0o700)
        command("/usr/bin/ditto", "-x", "-k", archive, unpack)
        require(list(unpack.iterdir()) == [unpack / APP], "unexpected archive root")
        require(inspect_app(unpack / APP, manifest["pin"], extracted=True) == app_info,
                "archive readback mismatch")
    return receipt(manifest, digest)


def compile_bin(env, manifest, package, binary):
    offline = ["--offline"] if env["CARGO_NET_OFFLINE"] == "true" else []
    command("cargo", "build", "--release", "--locked", *offline, "--manifest-path", manifest,
            "-p", package, "--bin", binary, env=env, log=True)
    return Path(env["CARGO_TARGET_DIR"]) / "release" / binary


def compile_host(env, pin):
    # The Tauri CLI enables its custom protocol in release mode. Its configured
    # beforeBuildCommand generates the icons and survey-only embedded frontend.
    command(TAURI, "build", "--ci", "--no-sign", "--bundles", "app",
            "--config", "src-tauri/tauri.survey.conf.json", "--features", "local-survey",
            "--", "--locked", cwd=DESKTOP, env={**env, "LLMOS_SURVEY_PIN": pin}, log=True)
    cache = Path(env["CARGO_TARGET_DIR"])
    for base in (cache, cache / "aarch64-apple-darwin"):
        built = base / "release/bundle/macos" / APP
        if (built / HOST).is_file() and pin.encode() in (built / HOST).read_bytes():
            return built
    raise Invalid("Tauri did not produce the newly pinned application in CARGO_TARGET_DIR")


def seal_payloads(env, worker, package):
    built = compile_bin(env, "examples/ecosystem-apps/Cargo.toml",
                        "field-survey-app", "field-survey-app")
    macho(built)
    # Only change private distribution copies. Cargo's output and the sealer's
    # newly created file may both be group-writable with a shared build umask.
    shutil.copyfile(built, worker)
    worker.chmod(0o755)
    sign(worker, IDENTIFIER + ".worker")
    signature(worker, IDENTIFIER + ".worker")
    sealer = compile_bin(env, "desktop/src-tauri/Cargo.toml", "llmos-survey-host", "seal-survey")
    pin = command(sealer, worker, package, env=env)
    package.chmod(0o644)
    check_pin(pin, package, worker)
    return pin


def assemble(stage, env):
    require(TAURI.is_file(), "install the locked desktop npm dependencies before building")
    source = source_snapshot(env)
    tools = versions(env)
    (stage / "components.json").write_bytes(canonical(components()))
    with tempfile.TemporaryDirectory(dir=stage) as scratch:
        worker = Path(scratch) / "field-survey-app"
        package = Path(scratch) / "survey.nlos-pkg"
        pin = seal_payloads(env, worker, package)
        signed = sha256(worker)
        built_app = compile_host(env, pin)
        app = stage / APP
        shutil.copytree(built_app, app, symlinks=True)
        for target, payload in [(app / WORKER, worker), (app / PACKAGE, package)]:
            require(not target.parent.is_symlink() and not (app / "Contents").is_symlink()
                    and not target.exists() and not target.is_symlink(), "unexpected bundled payload")
            target.parent.mkdir(parents=True, exist_ok=True)
            payload.rename(target)
        sign_app(app)
        require(sha256(app / WORKER) == signed, "outer signing changed the sealed worker")
    details = inspect_app(app, pin)
    archive_app(app, stage / ARCHIVE)
    require(source_snapshot(env) == source, "source or lock files changed during build")
    manifest = {
        "schema": SCHEMA, **details, "archive": ARCHIVE,
        "archiveSha256": sha256(stage / ARCHIVE), "componentsSha256": sha256(stage / "components.json"),
        "source": source, "tools": tools, "cargoOffline": env["CARGO_NET_OFFLINE"] == "true",
        "distribution": "Internal macOS arm64 trial, ad hoc signatures, no Developer ID or notarization",
    }
    (stage / "manifest.json").write_bytes(canonical(manifest))
    for name in (ARCHIVE, "manifest.json", "components.json"):
        (stage / name).chmod(0o644)
    return verify(stage, sha256(stage / "manifest.json"))


def build(output, target_dir, allow_network):
    import fcntl

    if os.path.lexists(output):
        raise FileExistsError(f"output already exists: {output}")
    if target_dir:
        destination = output.resolve()
        cache = target_dir.resolve()
        require(cache != destination and cache not in destination.parents and
                destination not in cache.parents, "keep the output and Cargo cache separate")
    output.parent.mkdir(parents=True, exist_ok=True)
    # Build and verify next to the destination. The final name is never
    # reserved with a visible partial directory, even if assembly fails.
    with tempfile.TemporaryDirectory(dir=output.parent, prefix=".survey-build-") as temporary:
        stage = Path(temporary) / "release"
        stage.mkdir(mode=0o700)
        cache = target_dir or (Path(temporary) / "target")
        cache.mkdir(parents=True, exist_ok=True)
        # Tauri writes the final intermediate .app to a stable cargo bundle
        # location. Concurrent jobs may share the cache only in sequence.
        with (cache / ".survey-build.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            result = assemble(stage, build_environment(cache, allow_network))
        require({p.name for p in stage.iterdir()} == {APP, ARCHIVE, "components.json", "manifest.json"},
                "incomplete or unexpected build outputs")
        publish(stage, output)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--output", type=Path, help="new, exclusive output directory")
    modes.add_argument("--verify", type=Path, help="read back an existing build directory")
    parser.add_argument("--target-dir", type=Path, default=os.environ.get("CARGO_TARGET_DIR"),
                        help="dedicated, reusable Cargo cache (default CARGO_TARGET_DIR or temporary)")
    parser.add_argument("--allow-network", action="store_true",
                        help="allow Cargo to fetch locked dependencies on the build machine")
    parser.add_argument("--expected-manifest-sha256", metavar="HEX", help="trusted prior build digest")
    args = parser.parse_args()
    try:
        require(sys.platform == "darwin" and platform.machine() == "arm64", "requires macOS arm64")
        if args.verify:
            require(not args.allow_network, "verification is always offline")
            result = verify(args.verify.absolute(), args.expected_manifest_sha256)
        else:
            require(args.expected_manifest_sha256 is None, "--expected-manifest-sha256 requires --verify")
            result = build(args.output.absolute(), args.target_dir.resolve() if args.target_dir else None,
                           args.allow_network)
        print(json.dumps(result, sort_keys=True))
    except (OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError,
            plistlib.InvalidFileException, zipfile.BadZipFile) as error:
        print(f"Survey trial failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
