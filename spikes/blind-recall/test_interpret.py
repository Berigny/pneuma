import unittest

import chat_decision
import interpret


def examine(question, *prompts):
    return interpret.evaluate(question, chat_decision.proposals(prompts, len(prompts)))


FACT = "My badge colour for Lark in Pier is Gold."
CODE = "My badge code for Lark in Pier is Zinc."
BINDING = "My badge detail for Lark in Pier is colour."
ASK = "What is my badge detail for Lark in Pier?"
COLOUR = "What is my badge colour for Lark in Pier?"


class Interpretation(unittest.TestCase):
    def test_ambiguity_needs_explicit_binding(self):
        for history in ([FACT], [FACT, CODE], [FACT, CODE, BINDING, BINDING.replace("colour", "code")]):
            trial = examine(ASK, *history)
            self.assertIsNone(trial["assertion"])
            self.assertEqual(len(trial["readings"]), 2)
        trial = examine(ASK, FACT, CODE, BINDING)
        self.assertEqual(sum(r["usable"] for r in trial["readings"]), 1)
        self.assertEqual(trial["assertion"]["evidence"]["id"], "0")
        self.assertEqual(trial["assertion"]["value"], "Gold")

    def test_request_after_change_cannot_imply_a_date(self):
        correction = "My badge colour for Lark in Pier changed from Gold to Jade."
        confirm = "I confirm my badge colour for Lark in Pier is Jade."
        history = [FACT, correction, confirm]
        trial = examine("What was my badge colour for Lark in Pier?", *history)
        self.assertEqual(trial["expanded"]["value"], "Jade")
        self.assertIsNone(trial["assertion"])
        self.assertEqual(examine(COLOUR, *history)["assertion"]["value"], "Jade")
        self.assertIsNone(examine(COLOUR, correction, confirm)["assertion"])
        self.assertIsNone(examine(COLOUR, *history, FACT)["assertion"])

    def test_subject_attribute_context_and_role_survive_indexing(self):
        rows = chat_decision.proposals([
            FACT, CODE, FACT.replace("badge", "badge holder"), FACT.replace("Pier", "Marsh"),
            FACT.replace("Lark", "Tern"), FACT.replace("is Gold", "is not Gold"),
            "My badge colour for Lark in Pier changed from Gold to Jade."], 7)
        reports = interpret.facts(rows)
        index = interpret.posting_lists(reports)
        for keys, _, _ in reports:
            flat = interpret.lookup(reports, keys[:3], None)
            self.assertEqual(flat, interpret.lookup(reports, keys[:3], index))
        self.assertEqual(interpret.lookup(reports, reports[0][0][:3], index),
                         ((0, 5, 6), (0, 6), (5, 6)))
        self.assertIsNone(examine(COLOUR, FACT, rows[5]["text"])["assertion"])
        self.assertIsNone(examine(COLOUR, rows[2]["text"])["assertion"])
        self.assertIsNone(examine(COLOUR, rows[3]["text"])["assertion"])
        self.assertIsNone(examine(COLOUR, rows[4]["text"])["assertion"])

    def test_historical_request_can_be_neutral_without_predetermining_a_new_value(self):
        then = "What did I say my badge colour for Lark in Pier was?"
        self.assertEqual(examine(then, FACT)["assertion"]["value"], "Gold")
        withdrawal = "I withdraw my badge colour for Lark in Pier. Did you hear?"
        self.assertIsNone(examine(COLOUR, FACT, then, withdrawal)["assertion"])
