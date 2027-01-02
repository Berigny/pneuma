"""Check the independent export with synthetic run and test-report evidence."""
import hashlib
import io
import json
import unittest
import zipfile
from unittest.mock import patch

import project_check as checks


class CheckExport(unittest.TestCase):
    def setUp(self):
        self.commit = "a" * 40
        self.meta = dict(id=12, path=checks.walk.WORKFLOW, event="push", run_attempt=1,
                         head_sha=self.commit, status="completed", conclusion="success",
                         repository={"full_name": "fixture/app"}, head_repository={"full_name": "fixture/app"})
        self.report = dict(format=checks.walk.REPORT_FORMAT, commit=self.commit, run="12",
                           attempt="1", job="rust", commands=[{"exit": 0}],
                           tests=[{"id": "scope::check", "result": "ok"}])

    def extract(self, bad_digest=False, changed=False):
        data = io.BytesIO()
        with zipfile.ZipFile(data, "w") as archive:
            archive.writestr(checks.walk.REPORT_FILE, json.dumps(self.report))
        sha = hashlib.sha256(data.getvalue()).hexdigest()
        artifact = {"name": "test-report-rust", "expired": False, "zip": data.getvalue,
                    "digest": "sha256:" + ("b" * 64 if bad_digest else sha)}
        run = dict(self.meta, jobs=[{"name": "Rust", "conclusion": "success"}], artifacts=lambda: [artifact])
        reads = iter([self.meta, dict(self.meta, run_attempt=2) if changed else self.meta])
        with patch.object(checks.walk, "job_names", return_value={"rust": "Rust"}):
            return checks.extract("fixture/app", self.commit, "rust", "scope::check", "12",
                                  lambda _: run, lambda: next(reads))

    def test_exact_receipt(self):
        self.report["tests"].append({"id": "private::other", "result": "ok"})
        self.assertEqual(self.extract()["report"]["tests"], [self.report["tests"][0]])

    def test_digest_and_rerun(self):
        with self.assertRaises(ValueError):
            self.extract(bad_digest=True)
        with self.assertRaises(ValueError):
            self.extract(changed=True)

    def test_other_run_or_report(self):
        for key, value in (("commit", "b" * 40), ("attempt", "2"), ("run", "13"),
                           ("commands", [{"exit": 1}]), ("job", "other"),
                           ("tests", [{"id": "scope::check", "result": "skipped"}])):
            with self.subTest(key=key), patch.dict(self.report, {key: value}), self.assertRaises(ValueError):
                self.extract()
        for key, value in (("event", "pull_request"), ("path", "unknown"),
                           ("conclusion", "failure"), ("repository", {"full_name": "another/app"})):
            with self.subTest(key=key), patch.dict(self.meta, {key: value}), self.assertRaises(ValueError):
                self.extract()
