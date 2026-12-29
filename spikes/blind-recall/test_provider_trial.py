"""Provider isolation and replay checks using synthetic values only."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import provider_trial as trial


class Comparison(unittest.TestCase):
    def setUp(self):
        self.histories = [(["My badge colour is Jade.", "What is my badge colour?"],
                          {1: dict(citation=0,answer="Jade")})]
        assertion = dict(subject="badge", field="badge colour", attribute="colour", scope=[],
                         value="Jade", evidence=dict(id="a", start=19, end=23, quote="Jade"))
        self.cases = [dict(question=self.histories[0][0][1], assertion=assertion)]
        self.keys = [dict(answer="Jade", citation="a")]
        self.receipts = [["a", "b"]]

    def test_only_the_keyed_original_can_be_cited(self):
        trial.source_check(self.cases, self.keys, self.histories, self.receipts)
        for ids in ([["a", "a"]], [["b","a"]], [[]], []):
            with self.assertRaises(ValueError):
                trial.source_check(self.cases, self.keys, self.histories, ids)
        self.cases[0]["assertion"]["evidence"]["start"] -= 1
        with self.assertRaises(ValueError):
            trial.source_check(self.cases, self.keys, self.histories, self.receipts)

    def test_rescore_both_providers_without_replaying_generation(self):
        with TemporaryDirectory() as tmp, patch.object(trial, "panels", return_value={"trial":self.histories}):
            root = Path(tmp)
            for key, data in (("cases", self.cases), ("keys", self.keys), ("receipts", self.receipts)):
                trial.save(root / f"trial-{key}.json", data)
            for alias, answer in (("first", "Jade"), ("second", "Jade and Red")):
                trial.generations.predict(self.cases, lambda _: answer, alias, root / f"trial-{alias}.jsonl")
            result = trial.rescore(root)["trial"]
            self.assertEqual(result["first"]["bare"]["released_support"], 1)
            self.assertEqual(result["second"]["structured"]["holds"], 1)
            with self.assertRaises(FileExistsError):
                trial.save(root / "trial-cases.json", {})
