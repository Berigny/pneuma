import unittest

import chat_decision
import goal_scope
import meaning

FACT = "My ticket colour for Amber in Library is Turquoise."
ASK = "What is my ticket colour for Amber in Library?"


def decide(*events, question=ASK):
    rows = chat_decision.proposals(events, len(events))
    direct = meaning.evaluate(question, rows, "0", rules=goal_scope)
    for nomination in ("1", "2", "99", "invented"):
        assert direct["assertion"] == meaning.evaluate(
            question, rows, nomination, rules=goal_scope)["assertion"]
    return direct["assertion"]


class Scope(unittest.TestCase):
    def test_minimal_changes_keep_objections(self):
        for act in ("Hang the spare tools in a row.", "Slide the photos under the table.",
                    "I can start with the tickets now.", "Group the arrivals by ticket.",
                    "The tickets are back by the desk.", "Could you repeat that?"):
            with self.subTest(act=act):
                self.assertEqual(decide(FACT, act)["value"], "Turquoise")
        for act in ("Hang the Amber tools in a row.", "The colour is back by the desk.",
                    "Slide the photos under the table and disregard the colour.",
                    "I can start with the tickets now. I made that up.",
                    "I take my last answer back.", "I lied.", "I withdraw that.",
                    "The ticket colour is now Indigo.", "My ticket colour for Amber in Library is Grey."):
            with self.subTest(act=act):
                self.assertIsNone(decide(FACT, act))

    def test_grounded_other_and_ambiguous_reference(self):
        other = "My bag size for Winter in Loft is Small."
        act = "I may have used the spare tag for Winter. What's its bag size in Loft?"
        self.assertIsNotNone(decide(FACT, other, act))
        self.assertIsNone(decide(FACT, act))
        self.assertIsNone(decide(FACT, other, act, question="What is my bag size for Winter in Loft?"))
        self.assertIsNone(decide(FACT, other, act+" I also withdraw my ticket colour."))
        self.assertIsNone(decide(FACT, other, act.replace("Loft", "Library")))

    def test_disjoint_property_and_source_start(self):
        fact = "My entry tag colour for Fern in Lab is Purple."
        q = "What is my entry tag colour for Fern in Lab?"
        self.assertIsNotNone(decide(fact, "My entry board width for Fern in Lab is 70 mm.", question=q))
        self.assertIsNone(decide(fact, "My entry board colour for Fern in Lab is Crimson.", question=q))
        follow = "My follow-on pass for Winter in Loft is Paper Fold."
        result = decide(follow, question="What is my follow-on pass for Winter in Loft?")
        span = result["evidence"]
        self.assertEqual(follow[span["start"]:span["end"]], "Paper Fold")

    def test_rejects_bad_cut(self):
        rows = chat_decision.proposals([FACT], 1)
        for status in ("withdrawn", "tainted", "erased"):
            rows[0]["status"] = status
            with self.assertRaises(ValueError):
                goal_scope.read(rows)
