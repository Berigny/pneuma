"""Scope, intent and literal regressions for the synthetic reader."""
import unittest

import role_read

LINES = ["My label colour for Finch in Mill Hall is Red.",
         "My label colour for Reed in Mill Hall is Blue Grey.",
         "My label text for Reed in Mill Hall is Rain.",
         "My label colour for Reed in Snow Hall is Pink."]
ASK = "What colour is Reed's label in Mill Hall?"


def read(question=ASK, lines=LINES, proposal=None, job="retrieval"):
    return role_read.decide("sample", job, lines, question, proposal)


class TestRole(unittest.TestCase):
    def test_explicit_reference_does_not_change_subject(self):
        for before in ["With Finch as the comparison, ", "I opened Finch's page to cross-check. ",
                       "Finch is holding the lamp. ", "I checked Finch's card first. "]:
            result = read(before + ASK, proposal="1")
            self.assertFalse(result["agrees"])
            answer = result["direct"]
            self.assertEqual(answer["value"], "Blue Grey")
            self.assertEqual(answer["domain"], "visual")
            cite = answer["citation"]
            self.assertEqual(cite, dict(project="sample", source=2, start=answer["start"], end=answer["end"]))
            self.assertEqual(LINES[1][cite["start"]:cite["end"]], "Blue Grey")

    def test_ambiguity_never_yields_to_a_nomination(self):
        for question in ["What colour is its label in Mill Hall?", "What is Reed's label in Mill Hall?",
                         "What colour is the label next to Reed in Mill Hall?",
                         "What colour is Reed's label near the mill in Mill Hall?",
                         "What colour is Reed's label in Mill Hall or Snow Hall?",
                         "What colour is Reed's label in mill hall?",
                         "What colour is Reed's label in Mill Hall and what does it say?",
                         "What colour is Reed's label in the other Mill Hall?",
                         "What colour is Reed's holder's label in Mill Hall?",
                         "What is the label colour for reed in Mill Hall using Finch as a reference?",
                         "What colour is wren's label on Reed in Mill Hall?",
                         "What colour is Wren's label on Reed in Mill Hall?",
                         "Wren's label on Reed in Mill Hall has what colour?",
                         "What colour is #Reed's label in Mill Hall?",
                         "What colour is Reed's label in @Mill Hall?",
                         "I checked Finch's card first. Which colour is its label in Mill Hall?",
                         "I used Reed's card for reference. What colour is Wren's label in Mill Hall?",
                         "What colour is Reed's label in Mill Hall? I only need Finch's setting.",
                         ASK + " What colour is Finch's label in Mill Hall?"]:
            with self.subTest(question=question):
                self.assertIsNone(read(question, proposal="2")["direct"])

    def test_objections_and_unaccounted_narration(self):
        for objection in ["I checked the sheet and it is now disputed.", "The colour is incorrect.",
                          "I checked it and withdrew the entry.", "I have changed the card.",
                          "The reference is no longer right.", "I am unsure.", "The card is in doubt.",
                          "I intend to change the reference.", "I checked the new card and it says white.",
                          "I checked the sheet before saving a correction.", "The reference is in conflict."]:
            with self.subTest(objection=objection):
                self.assertIsNone(read(objection + " " + ASK)["direct"])

    def test_current_evidence_only(self):
        for extra in ["I withdraw my label colour for Reed in Mill Hall.",
                      "My label colour for Reed in Mill Hall is Gold.",
                      "My label colour for Reed in Mill Hall changed from Brown to Gold.",
                      "I have more information."]:
            self.assertIsNone(read(lines=LINES + [extra], proposal="2")["direct"])
        self.assertIsNone(read(job="correction")["direct"])
        revised = LINES + ["My label colour for Reed in Mill Hall changed from Blue Grey to Gold."]
        result = read(lines=revised, job="correction", proposal="5")
        self.assertEqual(result["direct"]["value"], "Gold")
        self.assertEqual(result["direct"]["previous"], "Blue Grey")
        self.assertTrue(result["agrees"])

    def test_never_parse_a_number_out_of_a_sentence(self):
        for nomination in (True, 2, ["2"], "2 because", "02", "0", "two", None):
            result = read(proposal=nomination)
            self.assertEqual(result["direct"]["source"], 2)
            self.assertFalse(result["agrees"])
