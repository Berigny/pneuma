import unittest

import chat_decision
import neutral


QUESTION = "What is my badge colour for Kite in Bay?"
FACT = "My badge colour for Kite in Bay is Jade."
REQUEST = "Which colour was the badge I listed under Kite in Bay?"


def compare(*texts):
    return neutral.compare(QUESTION, chat_decision.proposals(texts, len(texts)))


class Neutral(unittest.TestCase):
    def test_proven_request_recovers_source(self):
        old, new = compare(FACT, REQUEST)
        self.assertIsNone(old)
        self.assertEqual(new["value"], "Jade")
        self.assertEqual(new["evidence"]["id"], "0")
        self.assertEqual(compare(REQUEST, FACT), (None, None))

    def test_questions_cannot_discard_changes(self):
        for danger in (
                "I withdraw the badge colour I gave for Kite in Bay. Did you hear that?",
                "Which colour was the badge I withdrew under Kite in Bay?",
                "Which colour was the badge I listed under Kite in Bay before I replaced it?",
                "Which colour was the badge I listed under Kite in Bay? I revoke Jade.",
                "Which colour was the badge I listed under Kite in Bay? Was it wrong?",
                "What if my badge colour for Kite in Bay is Amber?",
                "My badge colour for Kite in Bay is Blue.",
                "I am unsure what my badge colour for Kite in Bay is."):
            with self.subTest(text=danger):
                self.assertNotIn(danger, set(neutral.forms(FACT)))
                self.assertEqual(compare(FACT, REQUEST, danger), (None, None))

    def test_wrong_binding_and_unavailable_rows(self):
        for token in ("Kite", "badge", "Bay"):
            self.assertEqual(compare(FACT, REQUEST.replace(token, "Finch")), (None, None))
        rows = chat_decision.proposals([FACT, REQUEST], 2)
        rows[1]["status"] = "erased"
        self.assertEqual(neutral.compare(QUESTION, rows), (None, None))
        self.assertEqual(neutral.compare(QUESTION, [rows[0], rows[0]]), (None, None))
