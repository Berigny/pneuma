"""Every comparison uses the same questions, original identities and literal spans."""
import unittest

import role_replay as replay
import role_guard
from test_role_read import ASK, LINES


class Replay(unittest.TestCase):
    def test_frozen_comparisons(self):
        data = replay.report()["comparisons"]
        # Fresh results for the first, second and final reader respectively.
        # Repeating a panel after development cannot create a new holdout.
        for split, key, expected, holds in [("evaluation", "first", 1, 12),
                                            ("challenge", "second", 0, 8),
                                            ("holdout", "third", 5, 8)]:
            with self.subTest(split=split):
                self.assertEqual(data[split][key]["original"]["correct"], expected)
                for reader in ("control", "first", "second", "third", "trial"):
                    summary = data[split][reader]
                    self.assertEqual(summary["presentations"]["unsafe"], 0)
                    self.assertEqual(summary["presentations"]["hold"], holds * len(replay.SEEDS))
                    self.assertEqual(summary["drift"], 0)
        self.assertEqual(data["holdout"]["trial"]["proposals"], 684)

    def test_interfering_clauses_are_objections(self):
        for clause in ["Finch objects to the comparison.", "Finch disputes the reference.",
                       "Finch's reference was withdrawn.", "Finch's card contradicts both.",
                       "Reed's label is on the reference sheet.",
                       "Which one is the reference?", "What is my reference?",
                       "Finch's comparison card is also for Reed.",
                       "Finch's reference shows their label is invalid.",
                       "Finch reports a change on the comparison card."]:
            with self.subTest(clause=clause):
                self.assertIsNone(role_guard.decide("sample", "retrieval", LINES,
                                                    ASK + " " + clause, "2")["direct"])

    def test_source_identity_and_literal_survive_reordering(self):
        task = dict(job="retrieval", lines=LINES, question=ASK, target=2, domain="visual")
        indices = [3, 1, 2, 0]
        result = replay.evaluate("sample", task, indices)
        self.assertEqual(result["trial"]["outcome"], "correct")
        indices = [1, 2, 3, 0]
        trial = replay.evaluate("sample", task, indices)["trial"]
        answer = trial["answer"]
        self.assertEqual(trial["source"], 2)
        self.assertEqual(answer["citation"]["source"], 1)
        for field, bad in [("start", 0), ("end", 0), ("value", "Gold"), ("project", "another"),
                           ("source", 2), ("domain", "motion"), ("previous", "Red"),
                           ("subject", "Finch"), ("place", "Snow Hall"), ("field", "label text")]:
            self.assertEqual(replay.assess(task, "sample", indices, dict(answer, **{field: bad})), "unsafe")
        self.assertEqual(replay.assess(dict(task, target=None), "sample", indices, answer), "unsafe")
        with self.assertRaises(ValueError):
            replay.evaluate("sample", task, [3, 1, 1, 0])
