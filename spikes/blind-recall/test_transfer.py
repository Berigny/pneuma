import unittest

import chat_decision
import meaning
import transfer

FACT = "My sail width for Tern in Lake Hall is 38 cm."
ASK = "How wide did I measure the sail for Tern in Lake Hall?"


def try_read(*texts, prompt=ASK, raw="1"):
    return meaning.evaluate(prompt, chat_decision.proposals(texts, len(texts)), raw, rules=transfer)


class Transfer(unittest.TestCase):
    def test_role_and_property(self):
        for q in (ASK, "What width did I record for Tern's sail in Lake Hall?",
                  "Which width did I log for the sail marked Tern in Lake Hall?"):
            answer = try_read(FACT, prompt=q)
            self.assertEqual(answer["status"], "verified")
            self.assertEqual(answer["assertion"]["evidence"]["quote"], "38 cm")
            self.assertEqual(answer["assertion"], try_read(FACT, prompt=q, raw="0")["assertion"])
        for q in ("How wide did I measure the rudder for Tern in Lake Hall?",
                  "How wide did I measure the sail for Lake Hall in Tern?",
                  "What width did I log for Tern's red sail in Lake Hall?",
                  "What width did I log for Tern's sail?", "What width did I log for a sail?"):
            with self.subTest(q=q):
                self.assertIsNone(try_read(FACT, prompt=q)["assertion"])

    def test_objections_take_precedence(self):
        for line in ("Group the receipts by date.", "Slide the papers into the box.",
                     "Wipe the table and put it back in the case."):
            self.assertIsNotNone(try_read(FACT, line)["assertion"])
        for line in ("Group the sail receipts by date.", "I invalidate that.", "Ignore this.",
                     "Slide the papers back, my value is wrong.", "Wipe the earlier answer.",
                     "I withdraw that. What did I say?", "Slide the sail back.",
                     "I haven't chosen a width for the main sail.", "That was a different width."):
            with self.subTest(line=line):
                self.assertIsNone(try_read(FACT, line)["assertion"])

    def test_stages_need_exact_attribute(self):
        fact = "My next repair for Tern in Lake Hall is Reef Knot."
        q = "Which repair comes next for Tern in Lake Hall?"
        self.assertEqual(try_read(fact, prompt=q)["assertion"]["value"], "Reef Knot")
        self.assertIsNone(try_read(fact, prompt=q.replace("repair", "task"))["assertion"])
        self.assertIsNone(try_read(fact, "I withdraw my next repair for Tern in Lake Hall.",
                                   prompt=q)["assertion"])
