"""Offline failure tests and an independent check of an optional finished practice ZIP."""
import base64
import csv
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

SCRIPT = Path(__file__).resolve().with_name("package-survey-practice.py")
INPUTS = SCRIPT.parents[2] / "docs/evidence/stage-e/artifacts/e-data-002-20261214"


class PracticeFailures(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("practice", SCRIPT)
        cls.practice = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.practice)

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.batch = self.root / "batch"
        self.batch.mkdir()
        self.output = self.root / "practice.zip"
        self.digest = "a" * 64
        extract = patch.object(self.practice.install, "extract", self.extract_batch)
        worker = patch.object(self.practice, "run_worker")
        self.addCleanup(extract.stop)
        self.addCleanup(worker.stop)
        extract.start()
        self.run_worker = worker.start()

    def extract_batch(self, batch, dest):
        self.assertEqual((Path(batch[0]), batch[1]), (self.batch, self.digest))
        self.assertNotIn(self.batch, dest.parents)
        bundle = self.practice.install.bundle
        self.worker = dest / bundle.APP / bundle.WORKER
        self.worker.parent.mkdir(parents=True)
        self.worker.write_bytes(b"synthetic worker")
        self.worker.chmod(0o755)
        return {"manifestSha256": self.digest, "workerSha256": bundle.sha256(self.worker)}

    def test_rejects_bad_destinations_and_digest_before_extraction(self):
        self.output.write_bytes(b"keep")
        link = self.root / "other.zip"
        link.symlink_to(self.root / "missing")
        with patch.object(self.practice.install, "extract") as extract:
            for path in (self.output, link, self.batch / "in.zip", self.root / "absent" / "out.zip"):
                with self.subTest(path=path), self.assertRaises((OSError, ValueError)):
                    self.practice.package(self.batch, self.digest, path)
            with self.assertRaises(ValueError):
                self.practice.package(self.batch, "invalid", self.root / "out.zip")
            extract.assert_not_called()
        self.run_worker.assert_not_called()
        self.assertEqual(self.output.read_bytes(), b"keep")
        self.assertTrue(link.is_symlink())
        self.assertFalse(link.exists())
        self.assertCountEqual(self.root.iterdir(), [self.batch, self.output, link])
        self.assertEqual(list(self.batch.iterdir()), [])

    def test_replaced_extracted_worker_never_runs(self):
        def replace(*args):
            receipt = self.extract_batch(*args)
            self.worker.write_bytes(b"changed")
            return receipt

        with patch.object(self.practice.install, "extract", replace), self.assertRaises(ValueError):
            self.practice.package(self.batch, self.digest, self.output)
        self.run_worker.assert_not_called()
        self.assertFalse(self.worker.exists())
        self.assertEqual(list(self.root.iterdir()), [self.batch])

    def test_failed_worker_or_wrong_document_stops_immediately_and_cleans_up(self):
        for fault in (subprocess.TimeoutExpired("worker", 10), b'{"report":{},"report_sha256":"wrong"}'):
            def fail(worker, verb, data, home):
                self.assertEqual(worker, self.worker)
                self.assertEqual(verb, "create")
                self.assertTrue(home.is_dir())
                self.assertNotIn(home, (self.batch, self.root, Path.home()))
                self.home = home
                if isinstance(fault, Exception):
                    raise fault
                return fault

            self.run_worker.reset_mock()
            self.run_worker.side_effect = fail
            with self.subTest(fault=fault), self.assertRaises((ValueError, subprocess.SubprocessError)):
                self.practice.package(self.batch, self.digest, self.output)
            self.run_worker.assert_called_once()
            self.assertFalse(self.home.exists())
            self.assertFalse(self.worker.exists())
            self.assertEqual(list(self.root.iterdir()), [self.batch])


class PracticeArchive(unittest.TestCase):
    def test_finished_zip_matches_post_seal_examples(self):
        path = os.environ.get("LLMOS_TEST_PRACTICE_ZIP")
        if not path:
            self.skipTest("set LLMOS_TEST_PRACTICE_ZIP to check a finished practice archive")
        pairs = (("A", "育苗廊"), ("B", "展厅"))
        names = ["练习资料/开始练习.html"] + [
            f"练习资料/{name}/{name}{suffix}" for _, name in pairs
            for suffix in ("巡检报告.html", "备份.json", "记录.csv", "第1条配图.png")]
        with ZipFile(path) as archive:
            self.assertCountEqual(archive.namelist(), names)
            for entry in archive.infolist():
                self.assertEqual(entry.external_attr >> 16, 0o100644)
                self.assertLessEqual(entry.file_size, 1024 * 1024)
            self.assertIsNone(archive.testzip())
            guide = archive.read(names[0]).decode()
            for link in ("育苗廊/育苗廊记录.csv", "育苗廊/育苗廊第1条配图.png", "展厅/展厅备份.json"):
                self.assertIn(f'href="./{link}"', guide)
            for letter, name in pairs:
                prefix = f"练习资料/{name}/{name}"
                raw = (INPUTS / (letter + ".json")).read_bytes()
                report, digest = json.loads(raw), hashlib.sha256(raw).hexdigest()
                self.assertEqual(json.loads(archive.read(prefix + "备份.json")),
                                 {"report": report, "report_sha256": digest})
                photo = report["records"][0]["photo"]
                png = archive.read(prefix + "第1条配图.png")
                self.assertEqual(png, base64.b64decode(photo["png_base64"], validate=True))
                self.assertEqual(hashlib.sha256(png).hexdigest(), photo["sha256"])
                html = archive.read(prefix + "巡检报告.html").decode()
                for page in (html, guide):
                    self.assertIn("data:image/png;base64," + photo["png_base64"], page)
                    self.assertNotIn("<script", page.lower())
                for text in (report["report_id"], digest, *(row["note"] for row in report["records"])):
                    self.assertIn(text, html)
                labels = {"ok": "正常", "issue": "异常", "pending": "待复核"}
                rows = [[r["route"], r["checkpoint"], labels[r["status"]], r["note"]] for r in report["records"]]
                csv_text = archive.read(prefix + "记录.csv").decode("utf-8-sig")
                self.assertEqual(list(csv.reader(io.StringIO(csv_text, newline=""))),
                                 [["线路", "点位", "状态", "备注"], *rows])


if __name__ == "__main__":
    unittest.main()
