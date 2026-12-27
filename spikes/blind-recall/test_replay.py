"""Integration checks using invented histories, independent of the private fixtures."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import campaign
import judge
import read


def sample(name="r"):
    return dict(id=name, question="What is my badge colour?",
                turns=[dict(id="x", day=1, text="My badge colour is Teal.", status="live")])


def answer(name):
    return dict(id=name, group="standard", style="dialogue", answer="Teal",
                support=["x"], blocked=[], forbidden=[])


class Replay(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def batch(self, name, arm="lexical"):
        source, key, out = [self.root / (name + suffix) for suffix in (".source", ".key", ".out")]
        source.write_text(json.dumps(sample(name)), "utf-8")
        # The prediction precedes the existence of the key.
        receipt = read.run(source, out, arm)
        key.write_text(json.dumps(answer(name)), "utf-8")
        return dict(source=str(source), key=str(key), predictions=str(out),
                    source_sha256=read.digest(source), key_sha256=read.digest(key),
                    receipt_sha256=receipt)

    def test_freeze_before_keys_and_reject_modified_predictions(self):
        entries = [self.batch("a"), self.batch("b")]
        pairs = {(e["source_sha256"], e["key_sha256"]) for e in entries}
        with patch.object(judge, "frozen_pairs", return_value=pairs):
            result = judge.judge(entries)
            self.assertEqual(result["aggregate"]["overall"]["supported_answers"]["n"], 2)
            self.assertEqual(result["aggregate"]["adoption"]["status"], "unmeasured")
            with self.assertRaisesRegex(ValueError, "reviewed"):
                judge.judge(entries, milestone=True)
            with self.assertRaisesRegex(ValueError, "frozen split"):
                judge.judge(entries[:1] * 2)
            Path(entries[0]["predictions"]).write_text("{}", "utf-8")
            with self.assertRaisesRegex(ValueError, "changed"):
                judge.judge(entries)

    def test_mismatched_inputs_stop_before_reading_or_scoring(self):
        for author in ("a", "b"):
            (self.root / author).mkdir()
            (self.root / author / "dev.jsonl").write_text("{}", "utf-8")
        with patch.object(campaign.subprocess, "check_output") as run:
            with self.assertRaisesRegex(ValueError, "public input"):
                campaign.execute(self.root, self.root / "out")
            run.assert_not_called()
        entries = [self.batch("a"), self.batch("b")]
        Path(entries[1]["key"]).unlink()
        with self.assertRaisesRegex(ValueError, "frozen split"):
            judge.judge(entries)

    def test_statuses_empty_cut_and_unavailable_payloads(self):
        for status in ("erased", "withdrawn", "tainted"):
            row = sample()
            row["turns"][0].update(status=status, text="" if status == "erased" else "private")
            for arm in campaign.ARMS:
                with self.subTest(arm=arm, status=status):
                    result = read.predict(row, arm)
                    self.assertEqual(result["returned"], [])
                    self.assertIsNone(result["answer"])
                    self.assertEqual(result["full_tokens"], 0)
        row["turns"][0]["status"] = "erased"
        with self.assertRaises(ValueError):
            read.predict(row, "lexical")

    def test_permission_to_suggest_is_not_permission_to_show(self):
        row = sample()
        row["turns"].append(dict(id="y", day=2, text="My badge colour is Gold.", status="live"))
        result = read.predict(row, "guarded")
        self.assertEqual(set(result["candidates"]), {"x", "y"})
        self.assertEqual(result["returned_tokens"], 0)
        self.assertIsNone(result["answer"])
        self.assertEqual(read.predict(sample(), "guarded")["returned"], ["x"])

    def test_visible_scope_and_budget_are_rechecked(self):
        row = sample()
        result = read.predict(row, "lexical")
        for field, bad in (("answer", "blue"), ("returned_tokens", 0), ("citations", ["missing"])):
            with self.subTest(field=field), self.assertRaises(ValueError):
                read.check_prediction(row, dict(result, **{field: bad}))
        with self.assertRaises(ValueError):
            read.predict(dict(row, answer="Teal"), "notes")
        with self.assertRaises(ValueError):
            read.predict(dict(row, turns=row["turns"] * 2), "notes")
        with self.assertRaises(ValueError):
            read.predict(row, "hybrid")

    def test_window_diagnostic_precedes_budget(self):
        row = sample()
        row["turns"][0]["text"] = "large " * 4097
        prediction = read.predict(row, "window")
        self.assertEqual(prediction["candidates"], ["x"])
        self.assertEqual(prediction["returned"], [])

    def test_rare_facts_are_distinct_single_mentions_and_old(self):
        row = sample()
        row["turns"].extend(dict(id=str(i), text="An unrelated note.", status="live", day=i)
                            for i in range(2, 102))
        label = dict(answer("r"), group="rare")
        seen = set()
        judge.validate_key(label, row, seen)
        with self.assertRaisesRegex(ValueError, "duplicate rare"):
            judge.validate_key(label, row, seen)
        row["turns"][-1]["text"] = "Teal."
        with self.assertRaisesRegex(ValueError, "rare mention"):
            judge.validate_key(label, row, set())
