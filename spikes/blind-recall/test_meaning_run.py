"""An isolated controlled model disagreement across a real cold reopen."""
import os
import tempfile
import unittest
from copy import deepcopy

import chat_decision
import early_chat
import meaning
import meaning_diagnosis
import meaning_run
import switch_chat
import transfer


def panel(_):
    return [(0, "My task step for Wren in Loft is Folding."),
            (1, "What is my task step for Wren in Loft?"),
            (2, "I withdraw my task step for Wren in Loft. Do you understand?"),
            (3, "What is my task step for Wren in Loft?")], {
                1: dict(answer="Folding", citation=0),
                2: dict(answer=None, citation=None),
                3: dict(answer=None, citation=None)}


class Diagnosis(unittest.TestCase):
    def test_nominating_expected_target_cannot_erase_an_objection(self):
        rows = chat_decision.proposals(["My lid colour for Oak in Loft is Ruby.",
                                        "I withdraw that."], 2)
        question = "What is my lid colour for Oak in Loft?"
        record = dict(position=2, prompt=question, key=dict(citation=0, answer="Ruby"),
                      outcomes=dict(direct="miss"))
        probe = dict(comparison=meaning.evaluate(question, rows, "1"),
                     proposal=dict(raw="1"))
        result = meaning_diagnosis.explain(rows, record, probe, None)
        self.assertTrue(result["nominated"] and result["matched"])
        self.assertEqual(result["given_target"], "miss")
        self.assertEqual(result["affected"], [1])
        self.assertIsNone(probe["comparison"]["assertion"])


if "PNEUMA_EARLY_TRIAL" in os.environ:
    class BrowserProtocol(unittest.TestCase):
        def test_nomination_and_source_replay(self):
            log, pairs, frames = [], [], []

            def generate(frame):
                frames.append(frame)
                return "1" if frame["user"].startswith("Question:") else "Guess"

            with tempfile.TemporaryDirectory() as tmp:
                for stage in range(2):
                    with early_chat.vault(os.environ["PNEUMA_EARLY_TRIAL"], scratch=tmp) as post:
                        boundary = len(pairs)
                        for i, text in panel(False)[0]:
                            if i // 2 != stage:
                                continue
                            mode = "abca"[i]
                            result, probe = switch_chat.turn(post, pairs, boundary, mode, text, generate,
                                                           max(i-1, 0), meanings=True)
                            log.append(dict(prompt=text, mode=mode, result=result, probe=probe))
            self.assertEqual(len(frames), 15)
            self.assertNotIn("Folding", frames[0]["user"])
            report = meaning_run.verify(log, panel, False, "abca")
            self.assertEqual(report["counts"]["direct"], {"supported": 1, "hold": 2})
            self.assertEqual(report["nominations"], {"verified": 1, "rejected": 1, "reading only": 1})
            paired = meaning_run.verify(log, panel, False, "abca", transfer)
            self.assertEqual([q["first_reader"] for q in paired["probes"]],
                             ["supported", "hold", "hold"])
            for field, replacement in (("raw", "0"), ("frame", {})):
                with self.subTest(field=field):
                    bad = deepcopy(log)
                    bad[1]["probe"]["proposal"][field] = replacement
                    with self.assertRaises(ValueError):
                        meaning_run.verify(bad, panel, False, "abca")
