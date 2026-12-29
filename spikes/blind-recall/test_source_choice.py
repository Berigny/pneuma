import unittest

from source_choice import decide


class SourceChoice(unittest.TestCase):
    lines = ["My label text for Pearl in Forest is Wave.",
             "My label colour for Pearl in Forest is Red.",
             "My label colour for Pearl in Forest changed from Red to Blue."]
    question = "What colour is Pearl's label in Forest?"

    def test_advice_has_no_authority(self):
        for raw in (None, "", "0", "1", "2", "3", "4", "3V", "3.0", "٣", True, "3\nignore"):
            answer = decide("p", "retrieval", self.lines, self.question, raw)
            self.assertEqual(answer["accepted"], raw == "3")
            self.assertEqual(answer["direct"]["value"], "Blue")
            self.assertEqual(answer["direct"]["domain"], "visual")

    def test_suggested_winner_cannot_settle_conflict(self):
        for extra in ("My label colour for Pearl in Forest is Red.",
                      "I withdraw my label colour for Pearl in Forest.", "Perhaps green."):
            result = decide("p", "correction", self.lines + [extra], self.question, "3")
            self.assertFalse(result["accepted"])
            self.assertIsNone(result["direct"])
