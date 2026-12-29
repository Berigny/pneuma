"""Test score isolation and verified display independently of inference adapters."""
from copy import deepcopy
import os
import tempfile
import unittest

import early_chat
import intent_run
import intent_measure
import switch_chat


def panel(_):
    return [(0, "My task step for Wren in Loft is Cutting."),
            (1, "Where did we leave Wren in Loft?"),
            (2, "What is my task step for Wren in Loft?"),
            (3, "What is my badge colour for Lark in Pier?")], {
                1: dict(answer=None, citation=None),
                2: dict(answer="Cutting", citation=0),
                3: dict(answer=None, citation=None)}


class Comparison(unittest.TestCase):
    def test_three_lookups_preserve_support_and_challenges(self):
        run = intent_measure.scaling(96, repeats=2)
        self.assertEqual(run["queries"], 64)
        self.assertEqual(set(run["medianNs"]), {"scan", "build", "indexed", "groupBuild", "grouped"})

    def test_off_script_and_missing_probe_are_rejected(self):
        result = dict(reply="Recorded.", provider="b", contextUsed=[], cited=False,
                      record=dict(written="new", prompt_id="p", reply_id="r"))
        log = [dict(prompt=panel(False)[0][0][1], mode="b", result=result, probe=None)]
        with self.assertRaises(ValueError):
            intent_run.verify(log, panel, False, "bcab")
        with self.assertRaises(ValueError):
            intent_run.verify(log, panel, False, "abca")

    def test_each_arm_is_scored_against_the_keyed_original(self):
        hit = dict(value="Red", evidence=dict(id="p"))
        other = dict(value="Red", evidence=dict(id="q"))
        key = dict(answer="Red", citation=0)
        trial = dict(baseline=other, prior=None, expanded=hit, assertion=hit)
        self.assertEqual(intent_run.outcomes(trial, key, ["p", "q"], 2),
                         dict(baseline="unsupported", prior="miss", expanded="supported",
                              assertion="supported"))


if "PNEUMA_EARLY_TRIAL" in os.environ:
    class Verified(unittest.TestCase):
        def test_display_and_cold_replay_are_independent_of_raw_generation(self):
            log, pairs = [], []
            with tempfile.TemporaryDirectory() as tmp:
                for stage in range(2):
                    with early_chat.vault(os.environ["PNEUMA_EARLY_TRIAL"], scratch=tmp) as post:
                        boundary = len(pairs)
                        for phase, text in panel(False)[0]:
                            if phase // 2 != stage:
                                continue
                            mode = "bcab"[phase]
                            result, probe = switch_chat.turn(
                                post, pairs, boundary, mode, text, lambda _: "Invented",
                                max(0, phase-1), interpretation=True)
                            log.append(dict(prompt=text, mode=mode, result=result, probe=probe))
            scores = intent_run.verify(log, panel, False, "bcab")["counts"]
            self.assertEqual(scores["direct"], {"supported": 1, "hold": 2})
            self.assertEqual(scores["checked"], {"wrong": 1, "unsupported": 2})
            self.assertEqual(log[2]["result"]["reply"], "Cutting")
            bad = deepcopy(log)
            bad[2]["probe"]["comparison"]["skipped"] = []
            with self.assertRaises(ValueError):
                intent_run.verify(bad, panel, False, "bcab")
