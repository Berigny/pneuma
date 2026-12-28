"""Scoring controls and optional paired reads through the real bridge."""

import json
import os
import unittest
from unittest.mock import Mock

import checked_read
import scope_run
from scoped import Trial


class Accounting(unittest.TestCase):
    def test_answer_needs_both_the_value_and_prior_receipt(self):
        key = dict(answer="Red", citation=0)
        ids = ["r1", "r2"]
        for value, source, expected in (("Red", "r1", "supported"), ("Red", "r2", "unsupported"),
                                        ("red", "r1", "unsupported")):
            self.assertEqual(scope_run.verdict(dict(value=value, evidence=dict(id=source)), key, ids, 2),
                             expected)
        self.assertEqual(scope_run.verdict(None, key, ids, 2), "miss")
        self.assertEqual(scope_run.verdict(None, dict(answer=None, citation=None), ids, 2), "hold")
        with self.assertRaises(ValueError):
            scope_run.verdict(None, key, ids, 0)

    def test_both_paths_refuse_a_missing_body(self):
        index = checked_read.Index()
        receipt = ("p1", "r1")
        index.record(receipt, "My flask volume is 300 ml.")
        post = Mock(return_value=dict(available=1, opened=0, records=[]))
        for full in (False, True):
            with self.assertRaises(ValueError):
                checked_read.read(post, "What is my flask volume?", index, [receipt],
                                  complete=full, trial=Trial.COMBINED)


if os.environ.get("PNEUMA_EARLY_TRIAL"):
    class PairedVault(unittest.TestCase):
        def test_all_histories_with_full_and_selected_bodies(self):
            for name, histories in scope_run.panels().items():
                with self.subTest(panel=name):
                    report = scope_run.run(os.environ["PNEUMA_EARLY_TRIAL"], histories)
                    print("SCOPED-TRIAL", name, json.dumps(report, sort_keys=True), flush=True)
                    expected = sum(len(keys) for _, keys in histories)
                    self.assertGreater(expected, 0)
                    for arm, counts in report["counts"].items():
                        self.assertEqual(sum(counts.values()), expected)
                        self.assertEqual(counts["unsupported"], 0, arm)
                    self.assertEqual(report["changes"]["supported->miss"], 0)
                    full, early = report["full"], report["early"]
                    self.assertEqual(full["opened"], early["available"])
                    self.assertEqual(full["opened"], sum(early[k] for k in ("opened","field","name","both")))
                    if name == "earlier":
                        self.assertEqual(report["counts"]["baseline"]["supported"], 18)
                    if name == "development":
                        self.assertEqual(report["counts"]["baseline"]["supported"], 0)
                        self.assertGreater(report["counts"]["combined"]["supported"], 0)
