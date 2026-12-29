import unittest

import chat_decision
import intent


FACT = "My task step for Wren in Loft is Cutting."
ASK = "What is my task step for Wren in Loft?"
REQUEST = "Where did we leave Wren in Loft?"


def cut(*texts):
    return chat_decision.proposals(texts, len(texts))


class Requests(unittest.TestCase):
    def test_earlier_request_does_not_choose_a_current_answer(self):
        rows, forms, skipped = intent.prepare(cut(FACT, REQUEST))
        self.assertEqual(skipped, ["1"])
        self.assertEqual(intent.proposals(REQUEST, forms), ())
        self.assertEqual(intent.checked(ASK, rows)["value"], "Cutting")
        self.assertFalse(intent.prepare(cut(REQUEST, FACT))[2])

    def test_embedded_objections_survive(self):
        for question in (
            "I withdraw my task step. Did you hear that?",
            "Where did we leave Wren in Loft before I changed my mind?",
            "Where did we leave Wren in Loft? Is Cutting still correct?",
            "I am unsure what my task step for Wren in Loft is.",
            "I corrected my task step for Wren in Loft from Folding to Sewing.",
            "Isn't my task step for Wren in Loft Folding?",
            "Where did we leave Wren in Loft? I withdraw Cutting.",
        ):
            with self.subTest(question=question):
                rows, _, skipped = intent.prepare(cut(FACT, REQUEST, question))
                self.assertEqual(skipped, ["1"])
                self.assertEqual(rows[-1]["text"], question)
                self.assertIsNone(intent.checked(ASK, rows))

    def test_exact_slots_and_order(self):
        for token in ("Wren", "Loft"):
            self.assertFalse(intent.prepare(cut(FACT, REQUEST.replace(token, "Elm")))[2])
        rows = cut(FACT, REQUEST)
        for status in ("erased", "withdrawn", "tainted"):
            rows[-1]["status"] = status
            with self.assertRaises(ValueError):
                intent.prepare(rows)
        with self.assertRaises(ValueError):
            intent.prepare([rows[0], rows[0]])
