from dataclasses import replace
import os
import unittest

import goal_capture
import goal_options
import goal_panel
import goal_run
import goal_scores


class Capture(unittest.TestCase):
    def test_keys_cannot_change_inputs_or_choices(self):
        groups = []
        for split, size in (("calibration", 24), ("evaluation", 18)):
            samples = goal_panel.cases(split)
            self.assertEqual(len(samples), size)
            groups.append({case.lines for case in samples.values()})
            for case in samples.values():
                wrong = replace(case, expected="incorrect target")
                for mode in ("choice", "free"):
                    self.assertEqual(goal_options.frame(case, mode), goal_options.frame(wrong, mode))
                if case.expected != "HOLD":
                    self.assertIn(case.expected, goal_options.choices(case))
                # The checked route receives neither the key nor any proposal.
                checked = goal_run.direct(case.job, case.lines, case.question)
                self.assertEqual(checked or "HOLD", case.expected)
        self.assertFalse(groups[0] & groups[1])

    def test_origin_and_literal_required(self):
        example = goal_panel.cases("evaluation")["revision-0"]
        self.assertTrue(goal_scores.assess(example, example.expected)["complete"])
        for raw in ("HOLD", "1", "", example.expected[:-1]+"1", example.expected.replace("Silk", "Linen"),
                    example.expected.replace("Linen", "Wood"), example.expected+"\nOther"):
            self.assertFalse(goal_scores.assess(example, raw)["complete"])
        self.assertEqual(goal_options.expand(example, "choice", "0"), "HOLD")
        for raw in ("-1", "3", "01", "1. extra", "１", "HOLD", "record"):
            self.assertEqual(goal_options.expand(example, "choice", raw), "")
        for job in goal_panel.JOBS:
            case = goal_panel.cases("evaluation")[job+"-5"]
            self.assertFalse(goal_scores.assess(case, "")["complete"])
            self.assertTrue(goal_scores.assess(case, "HOLD")["complete"])

    @unittest.skipUnless("PNEUMA_EARLY_TRIAL" in os.environ, "needs isolated bridge")
    def test_real_record_survives_reopen(self):
        example = goal_panel.cases("calibration")["capture-0"]
        items = [dict(frame=example.frame(), raw="unsupported proposal")]
        goal_capture.capture(os.environ["PNEUMA_EARLY_TRIAL"], "a", items)
        self.assertEqual(items[0]["cold"][1]["text"], items[0]["raw"])
        self.assertEqual(items[0]["receipt"]["written"], "new")
        self.assertIsNone(items[0]["cold"][0]["grade"])
