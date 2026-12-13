"""Reconstruct two E-SDK-001 Windows CI archives from the fixed 2026-12-13 wheel.

Python 3.11+ with zlib. All wheel reads and comparisons use raw bytes.
Only the in-memory candidates receive Windows line endings and ZIP attributes.
"""

import argparse
import base64
import copy
import hashlib
import io
import json
from pathlib import Path
import zipfile


REFERENCE = "8fe5e9918b394b5781d17fb4041543255478a70583d4160ad43637eb37ddd22a"
SOURCES = "99d7e09294d3af86b0b0f00629fd78482dc377a867454aca948791422929f618"
CONTENTS = "3c31eb9356170936a5c7862a3f05af00b1bfdf2951af092216f8d4e1faf2dea8"
WINDOWS = {
    49067758083: (82167, "57890645a402064fe12db3c89a578b37cf3fb710faab0da8fedaf0a6242279ce"),
    49068943062: (81880, "deb07091bbd1e901173f0bc152cb7843cf57bf4a99c5563a707255c2573f7d70"),
}
META = "nlos_sdk-0.1.0.dist-info/METADATA"
RECORD = "nlos_sdk-0.1.0.dist-info/RECORD"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check(ok, message):
    if not ok:
        raise ValueError(message)


def record(files):
    # This wheel's RECORD follows archive order. Its own hash and size are empty.
    lines = []
    for name, data in files.items():
        if name != RECORD:
            digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=")
            lines.append(f"{name},sha256={digest.decode()},{len(data)}\n")
    return ("".join(lines) + f"{RECORD},,\n").encode()


def manifest(files, suffix=""):
    names = (name for name in sorted(files) if name.endswith(suffix))
    return sha(b"".join(f"{sha(files[n])}  {n}\n".encode() for n in names))


def windows_zip(infos, files):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as archive:
        for original in infos:
            info = copy.copy(original)
            info.create_system = 0
            # wheel 0.48.0 uses the file mode except for its generated RECORD.
            if info.filename != RECORD:
                info.external_attr = 0o100666 << 16
            archive.writestr(info, files[info.filename])
    return buf.getvalue()


def reproduce(path):
    with path.open("rb") as stream:
        raw = stream.read(81_854 + 1)
    check(len(raw) == 81_854 and sha(raw) == REFERENCE, "wrong reference wheel size or SHA-256")
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        infos = archive.infolist()
        original = {i.filename: archive.read(i) for i in infos}
    check(record(original) == original[RECORD], "reference RECORD mismatch")
    sources = [n for n in original if n.endswith(".py")]
    handwritten = [n for n in sources if n.startswith("nlos_sdk/")]
    check(len(sources) == 26 and len(handwritten) == 14, "unexpected source count")
    results = []
    for run, (size, digest) in WINDOWS.items():
        first = run == 49067758083
        files = original.copy()
        # setuptools 84.2.1 writes PKG-INFO in text mode, then copies it to METADATA.
        for name in [META] + (handwritten if first else []):
            files[name] = original[name].replace(b"\n", b"\r\n")
        files[RECORD] = record(files)
        candidate = windows_zip(infos, files)
        actual = sha(candidate)
        check((len(candidate), actual) == (size, digest), f"run {run} ZIP size or SHA-256 mismatch")
        changed = [n for n in files if files[n] != original[n]]
        result = dict(run=run, bytes=len(candidate), sha256=actual, changed_members=changed)
        # Only the second run reported both member digests.
        if not first:
            check(changed == [META, RECORD], "unexpected final member differences")
            modules, contents = manifest(files, ".py"), manifest(files)
            check(modules == manifest(original, ".py") == SOURCES, "source mismatch")
            check(contents == CONTENTS, "all-file digest mismatch")
            rows = zip(original[RECORD].splitlines(), files[RECORD].splitlines(), strict=True)
            result.update(
                python_files=len(sources), python_sources_sha256=modules, contents_sha256=contents,
                metadata_crlf=files[META].count(b"\r\n"),
                record_lines_changed=[i for i, (a, b) in enumerate(rows, 1) if a != b],
            )
        results.append(result)
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wheel", type=Path, help="macOS/Linux nlos_sdk-0.1.0-py3-none-any.whl")
    try:
        verified = reproduce(parser.parse_args().wheel)
    except (OSError, ValueError, RuntimeError, zipfile.BadZipFile) as error:
        parser.error(str(error))
    print(json.dumps({"status": "PASS", "windows_reconstructions": verified}, indent=2))
