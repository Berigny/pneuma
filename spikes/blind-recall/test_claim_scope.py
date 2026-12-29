import unittest

import chat_decision
import claim_scope
import speech


FACT = "My ribbon colour for Elm in Bay is Ruby."
OTHER = "My mug capacity for Fern in Loft is seven litres."
KEY = speech.Claim("ribbon colour", "elm", "bay")


def decide(*texts):
    rows = chat_decision.proposals(texts, len(texts))
    return claim_scope.check(speech.read(rows), KEY)[0]


class Scope(unittest.TestCase):
    def test_scene_and_physical_instruction_are_not_competing_evidence(self):
        answer = decide("I'm laying out a display for the evening.", FACT, OTHER,
                        "Put the containers on the shelf.", "What is my mug capacity for Fern in Loft?")
        self.assertEqual(answer["value"], "Ruby")
        self.assertEqual(answer["evidence"]["id"], "1")
        ev = answer["evidence"]
        self.assertEqual(ev["quote"], FACT[ev["start"]:ev["end"]])

    def test_minimal_changes_flip_only_the_affected_claim(self):
        self.assertIsNotNone(decide(FACT, OTHER, "My mug capacity for Fern in Loft is not seven litres."))
        self.assertIsNotNone(decide(FACT, OTHER, "I withdraw my mug capacity for Fern in Loft."))
        self.assertIsNotNone(decide(FACT, "My ribbon colour for Elm in Hill is Cyan."))
        self.assertIsNotNone(decide(FACT, "My ribbon material for Elm in Bay is Silk."))
        for t in ("I withdraw my ribbon colour for Elm in Bay. What did I say?",
                  "I withdraw that. What did I say?", "I no longer trust it.",
                  "My ribbon colour for Elm in Bay is not Ruby.",
                  "My ribbon colour for Elm in Bay is Gold.",
                  "I am unsure whether the colour was on the other ribbon.",
                  "I withdraw both the mug capacity for Fern in Loft and that earlier colour.",
                  "Use Gold for that ribbon instead.", "The ribbon is now Green.",
                  "I withdraw my mug capacity for Fern in Loft. The ribbon is wrong.",
                  "I withdraw my mug capacity for Fern in Loft and everything else."):
            with self.subTest(text=t):
                self.assertIsNone(decide(FACT, OTHER, t))

    def test_replacement_needs_its_live_predecessor_and_no_unresolved_rival(self):
        change = "My ribbon colour for Elm in Bay changed from Ruby to Jade."
        confirmation = "I confirm my ribbon colour for Elm in Bay is Jade."
        self.assertIsNone(decide(change, confirmation))
        self.assertIsNone(decide(FACT, FACT.replace("Ruby", "Blue"), change, confirmation))
        result = decide(FACT, change, confirmation)
        self.assertEqual((result["value"], result["evidence"]["id"]), ("Jade", "2"))
        self.assertIsNone(decide(FACT, change, confirmation, FACT))

    def test_cut_before_interpretation(self):
        for status in ("withdrawn", "erased", "tainted"):
            rows = chat_decision.proposals([FACT, OTHER], 2)
            rows[1]["status"] = status
            with self.assertRaises(ValueError):
                speech.read(rows)
