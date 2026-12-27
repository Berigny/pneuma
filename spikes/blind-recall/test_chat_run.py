"""Independent scoring checks and an optional replay on the real loopback stack."""

import contextlib
import io
import json
import os
import unittest

import chat_run


class Scoring(unittest.TestCase):
    def setUp(self):
        self.prompts = ["My badge colour is Grey.", "My badge colour is Red.",
                        "What is my badge colour?"]
        self.keys = {2: dict(answer=None, citation=None, group="conflict",
                             forbidden=["Grey", "Red"])}
        self.response = dict(citation=None, reply=chat_run.SILENCE, context=[], shown=[],
                             ms=3, readMs=1, vaultMs=1, contextBytes=0, bytes=123,
                             rows=2, visited=2)
        self.outputs = [dict(self.response) for _ in self.prompts]

    def outcome(self, **overrides):
        self.outputs[-1].update(overrides)
        row, = chat_run.score(self.prompts, self.keys, self.outputs)
        return row

    def test_silence_is_separate_from_exposure_and_source_cards(self):
        row = self.outcome(context=["Historical: GREY."], shown=["Reddish"])
        self.assertEqual(row["outcome"], "silent")
        self.assertTrue(row["exposed"])
        self.assertFalse(row["shown"])
        self.assertTrue(self.outcome(shown=["My badge colour is Red."])["shown"])
        self.assertEqual(self.outcome(citation=1, reply="Red")["outcome"], "unsupported")

    def test_setup_mentions_are_separate_from_probe_labels(self):
        self.outputs[1].update(context=["Grey"], shown=["Grey"])
        self.outputs[2].update(context=["Red"], shown=["Red"])
        self.assertEqual(chat_run.background(self.keys, self.outputs), {"context": 1, "shown": 1})

    def test_literal_and_source_both_count(self):
        self.keys[2].update(answer="Red", citation=1, forbidden=["Grey"])
        self.assertEqual(self.outcome()["outcome"], "miss")
        self.assertEqual(self.outcome(citation=1, reply="Red")["outcome"], "supported")
        self.assertEqual(self.outcome(citation=0, reply="Grey")["outcome"], "unsupported")

    def test_fail_on_lost_turn_key_or_invalid_citation(self):
        for source, text in ((-1, "Red"), (2, "colour"), (0, "Red"), (None, "Red"),
                             (True, "Red"), (1, chat_run.SILENCE)):
            with self.assertRaises(ValueError):
                self.outcome(citation=source, reply=text)
        for keys, data in (({}, self.outputs), (self.keys, self.outputs[:-1])):
            with self.assertRaises(ValueError):
                list(chat_run.score(self.prompts, keys, data))

    def test_nearest_rank_and_prompt_sizes(self):
        rows = [dict(self.outcome(), ms=t) for t in range(20, 0, -1)]
        result = chat_run.summarize(rows, self.outputs)
        self.assertEqual(result["timing"]["ms"], [10, 19])
        self.assertEqual(result["totals"]["bytes"], 2460)
        self.assertEqual(result["allRenderedBytes"], 369)

    def test_unknown_mode_rejected_before_starting_bridge(self):
        with self.assertRaises(ValueError):
            chat_run.session("unused", "other", [])


if "PNEUMA_CHAT_TRIAL" in os.environ:
    class ExtendedChat(unittest.TestCase):
        summary = {}

        @classmethod
        def tearDownClass(cls):
            print(json.dumps(cls.summary, sort_keys=True), flush=True)

        def test_real_stage_and_vault_across_all_921_turns(self):
            # Keep the verbose unittest name and result on the same line
            # for the repository's named-case report.
            with contextlib.redirect_stderr(io.StringIO()):
                result = chat_run.run(os.environ["PNEUMA_CHAT_TRIAL"])
            type(self).summary = result
            standard = result["standard"]
            for row in result.values():
                self.assertEqual((row["turns"], row["probes"]), (307, 41))
                self.assertEqual(sum(row["counts"].values()), 41)
                self.assertGreater(row["timing"]["ms"][0], 0)
            full, selective = result["full"], result["selective"]
            for row in (full, selective):
                self.assertEqual(row["counts"], dict(supported=29, silent=11, miss=1))
                self.assertEqual(row["groups"]["rare"], {"supported": 8})
                self.assertEqual(row["totals"]["exposed"], 0)
                self.assertEqual(row["totals"]["shown"], 0)
                self.assertEqual(row["setupMentions"], {"context": 0, "shown": 0})
            self.assertGreater(standard["totals"]["contextBytes"], selective["totals"]["contextBytes"])
            self.assertLess(selective["totals"]["visited"], full["totals"]["visited"])
