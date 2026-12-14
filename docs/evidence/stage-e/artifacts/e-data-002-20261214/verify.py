"""Replay the fixed A/B document digests offline with python3 -IB verify.py [matrix.json].

This checks internal consistency. It cannot attest to a signature, a process
launch, a user's consent or a filesystem operation.
"""
import base64
import hashlib
import json
import re
import sys
from copy import deepcopy
from pathlib import Path

HERE = Path(__file__).resolve().parent
INPUTS = [
    "841bea61f4233b969e1ec364179f25e2b91542ed759ebbbbf0d519b65a8716c6",
    "4b25e22c3e7db795f07d617a3deb88c55573b962427afdd6326ca56a29b75b84",
]
ARCHIVED_RUN = "92f7e5d8140f1701973051008799c9159df5406220c168674954e7b6ee0b2663"


def require(ok, what):
    if not ok:
        raise ValueError(what)


def unique(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), "duplicate JSON key")
    return obj


def read(path):
    with path.open("rb") as stream:
        raw = stream.read(1048577)
    require(len(raw) <= 1048576, "oversized input")
    return raw, json.loads(raw.decode("utf-8"), object_pairs_hook=unique)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def encode(obj, *, sorted_keys=False):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":"), sort_keys=sorted_keys).encode()


def digests(report, request):
    # document.rs emits struct fields in declaration order and a final line feed.
    content = sha(encode(report))
    output = encode({"report": report, "report_sha256": content}) + b"\n"
    return sha(request), content, sha(output)


def edit(report, status, note):
    # install_test.rs edits the first checkpoint only. The host serializes the
    # request with sorted object keys, including the embedded base document.
    row = report["records"][0]
    base = sha(encode(report))
    request = dict(document=dict(report=report, report_sha256=base),
                   expected_revision=report["revision"], expected_sha256=base,
                   route=row["route"], checkpoint=row["checkpoint"], status=status, note=note)
    updated = deepcopy(report)
    updated["revision"] += 1
    updated["records"][0].update(status=status, note=note)
    return digests(updated, encode(request, sorted_keys=True))


def fields(obj, names, what):
    require(isinstance(obj, dict) and set(obj) == set(names.split()), what)


def hex_id(value, length=64):
    return isinstance(value, str) and len(value) == length and re.fullmatch("[0-9a-f]+", value)


def number(value, minimum=1):
    return type(value) is int and value >= minimum


def receipt(item, report, verb, full):
    fields(item, "artifactRevision commandId execution identity receiptId reportId revision sha256", "receipt keys")
    stage = 1 if verb == "create" else 2
    require(item["reportId"] == report["report_id"], "receipt report ID")
    for key, expected in [("artifactRevision", stage), ("revision", report["revision"] + stage - 1)]:
        require(number(item[key]) and item[key] == expected, key)
    identity, run = item["identity"], item["execution"]
    fields(identity, "executableSha256 packageSha256 generation" +
           (" applicationId installationId principal publisherKey" if full else ""), "identity keys")
    fields(run, "verb pid inputSha256 outputSha256" + (" executedAtMs" if full else ""), "execution keys")
    require(number(identity["generation"]) and hex_id(identity["packageSha256"])
            and hex_id(identity["executableSha256"]), "batch identity")
    require(number(run["pid"]) and run["verb"] == verb, "execution")
    if full:
        require(number(run["executedAtMs"]) and hex_id(identity["publisherKey"])
                and all(hex_id(identity[k], 32) for k in ("applicationId", "installationId", "principal")),
                "full receipt metadata")
    return run["inputSha256"], item["sha256"], run["outputSha256"]


def verify(path):
    raw, m = read(path or HERE / "run.json")
    fields(m, "archives inputSha256 imageSha256 created edited downloads mode signal recoveredDigest "
           "reopenAndConsentMs losingEditRecovered missingEntryRefused rollbackReadBoth", "matrix keys")
    require(m["mode"] == "installed-workers-with-test-consent" and number(m["reopenAndConsentMs"], 0),
            "mode or reopen duration")
    for key, expected in [("signal", 9), ("downloads", 4)]:
        require(number(m[key]) and m[key] == expected, key)
    for key in ("losingEditRecovered", "missingEntryRefused", "rollbackReadBoth"):
        require(m[key] is True, key)
    for key in ("archives", "created", "edited", "imageSha256"):
        require(isinstance(m[key], list) and len(m[key]) == 2, key)
    require(all(hex_id(v) for v in m["archives"]) and len(set(m["archives"])) == 2, "two archives")
    require(m["inputSha256"] == INPUTS, "A/B input digests")
    for key in ("commandId", "receiptId"):
        ids = [r[key] for r in m["created"] + m["edited"]]
        require(all(hex_id(v, 32) for v in ids) and len(set(ids)) == 4, key)
    a, b = [r["identity"] for r in m["created"]]
    full = "publisherKey" in a
    for i, name in enumerate("AB"):
        data, report = read(HERE / (name + ".json"))
        require(sha(data) == INPUTS[i], name + " frozen input")
        photo = report["records"][0]["photo"]
        png = base64.b64decode(photo["png_base64"], validate=True)
        require(sha(png) == photo["sha256"] == m["imageSha256"][i], name + " photo")
        new, changed = m["created"][i], m["edited"][i]
        require(receipt(new, report, "create", full) == digests(report, data), name + " create digests")
        actual = receipt(changed, report, "edit", full)
        require(new["identity"] == changed["identity"], name + " batch mismatch")
        choices = [("issue", "交接甲已复核"), ("issue", "交接乙已复核")] if i == 0 else [("ok", "另一批次已复核")]
        require(actual in [edit(report, *choice) for choice in choices], name + " edit digests")
    require(a["packageSha256"] != b["packageSha256"], "two packages")
    if full:
        require(a["applicationId"] == b["applicationId"] and a["installationId"] != b["installationId"],
                "application and installation relation")
    require(m["recoveredDigest"] == m["edited"][0]["sha256"], "restored A revision")
    if path is None:
        require(sha(raw.replace(b"\r\n", b"\n")) == ARCHIVED_RUN, "archived run digest")


if __name__ == "__main__":
    if len(sys.argv) > 2:
        sys.exit("Usage: python3 -IB verify.py [matrix.json]")
    try:
        verify(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
    except (OSError, UnicodeError, KeyError, TypeError, RecursionError, json.JSONDecodeError):
        sys.exit("FAIL  Unreadable or malformed evidence")
    except ValueError as error:
        sys.exit("FAIL  " + str(error))
    print("PASS  A/B inputs, photos, four receipts and recovery agree. Consistency check only.")
