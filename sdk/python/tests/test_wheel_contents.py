"""用临时源码树和 ZIP 检查 wheel 内容，无需构建、安装或启动守护进程。"""

from __future__ import annotations

import importlib.util
import zipfile
from collections.abc import Callable, Iterable
from pathlib import Path

import pytest

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/verify_wheel_daemon.py"
SDK = "nlos_sdk/client.py"
GENERATED = "nlos/sabi/v1/example_pb2.py"
METADATA = "nlos_sdk-0.1.0.dist-info/METADATA"
MEMBERS = {SDK: b"client = 1\n", GENERATED: b"message = 2\n", METADATA: b"Version: 0.1.0\n"}
Entries = Iterable[tuple[str, bytes]]


@pytest.fixture
def check(tmp_path: Path) -> Callable[[Entries], tuple[str, str]]:
    spec = importlib.util.spec_from_file_location("verify_wheel_daemon", SCRIPT)
    assert spec and spec.loader
    verifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verifier)
    verifier.REPO = tmp_path
    verifier.SDK = tmp_path / "sdk/python"
    for root, name in ((verifier.SDK, SDK), (tmp_path / "gen/python", GENERATED)):
        path = root / name
        path.parent.mkdir(parents=True)
        path.write_bytes(MEMBERS[name])

    def verify(entries: Entries) -> tuple[str, str]:
        wheel = tmp_path / "example.whl"
        with zipfile.ZipFile(wheel, "w") as archive:
            for name, data in entries:
                member = zipfile.ZipInfo(name)
                # Windows 在构造 ZipInfo 时会替换反斜杠，按测试输入保留原始成员名。
                member.filename = name
                archive.writestr(member, data)
        return verifier.verify_wheel_contents(wheel)

    return verify


@pytest.mark.parametrize("name", [SDK, GENERATED])
def test_missing_module(check, name: str) -> None:
    with pytest.raises(RuntimeError, match="missing Python sources"):
        check((key, value) for key, value in MEMBERS.items() if key != name)


@pytest.mark.parametrize("path", ["sdk/python/" + SDK, "gen/python/" + GENERATED])
def test_empty_source_tree(check, tmp_path: Path, path: str) -> None:
    (tmp_path / path).unlink()
    with pytest.raises(RuntimeError, match="no Python sources under"):
        check(MEMBERS.items())


def test_extra_module(check) -> None:
    with pytest.raises(RuntimeError, match="unexpected Python source"):
        check([*MEMBERS.items(), ("extra.PY", b"")])


def test_duplicate_member(check) -> None:
    with pytest.warns(UserWarning, match="Duplicate name"):
        with pytest.raises(RuntimeError, match="duplicate wheel member"):
            check([*MEMBERS.items(), (METADATA, MEMBERS[METADATA])])


def test_raw_backslash_is_rejected(check, tmp_path: Path) -> None:
    raw = METADATA.replace("/", "\\")
    with pytest.raises(RuntimeError, match="invalid wheel member"):
        check((raw if name == METADATA else name, data) for name, data in MEMBERS.items())
    with zipfile.ZipFile(tmp_path / "example.whl") as archive:
        assert raw in {entry.orig_filename for entry in archive.infolist()}


def test_directory_with_payload_is_rejected(check) -> None:
    with pytest.raises(RuntimeError, match="invalid wheel member"):
        check([*MEMBERS.items(), ("nlos_sdk/", b"payload")])


def test_empty_directory_does_not_affect_digests(check) -> None:
    assert check([*MEMBERS.items(), ("nlos_sdk/", b"")]) == check(MEMBERS.items())


@pytest.mark.parametrize("name,data", [(SDK, b"client = 1\r\n"), (GENERATED, b"message = 3\n")])
def test_source_bytes_must_match_checkout(check, name: str, data: bytes) -> None:
    with pytest.raises(RuntimeError, match="wheel source differs from checkout"):
        check((MEMBERS | {name: data}).items())


def test_digest_layers_ignore_order_and_separate_metadata(check) -> None:
    sources, contents = check(MEMBERS.items())
    assert check(reversed(MEMBERS.items())) == (sources, contents)
    updated = MEMBERS | {METADATA: b"Version: 0.2.0\n"}
    changed_sources, changed_contents = check(updated.items())
    assert changed_sources == sources
    assert changed_contents != contents


def test_updated_source_changes_both_digests(check, tmp_path: Path) -> None:
    sources, contents = check(MEMBERS.items())
    updated = MEMBERS | {GENERATED: b"message = 3\n"}
    (tmp_path / "gen/python" / GENERATED).write_bytes(updated[GENERATED])
    changed_sources, changed_contents = check(updated.items())
    assert changed_sources != sources
    assert changed_contents != contents
