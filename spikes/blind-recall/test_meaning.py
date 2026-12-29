import unittest

import chat_decision
import meaning
import speech


Q = "Which signal do I prefer for Oak in West?"
TEXT = "My preferred signal for Oak in West is Bell."
OTHER = "My preferred signal for Ash in West is Chime."


def evaluate(texts, nomination, question=Q):
    return meaning.evaluate(question, chat_decision.proposals(texts, len(texts)), nomination)


class Nominations(unittest.TestCase):
    def test_only_value_free_readings_go_to_the_model(self):
        acts = speech.read(chat_decision.proposals([TEXT, OTHER], 2))
        frame = meaning.frame(Q, meaning.choices(acts))
        self.assertIn("oak / preferred signal / west", frame["user"])
        for hidden in ("Bell", "Chime", "evidence", "citation"):
            self.assertNotIn(hidden, frame["user"])

    def test_preserve_accented_coordinates_and_quote(self):
        result = evaluate(["My entry mark for Åse in Vallée is Épi."], "1",
                          "What is my entry mark for Åse in Vallée?")
        self.assertEqual(result["status"], "verified")
        self.assertEqual(result["assertion"]["evidence"]["quote"], "Épi")

    def test_a_proposal_never_selects_a_different_source(self):
        for suggestion, status in (("2", "verified"), ("1", "rejected"), ("0", "no nomination"),
                                   ("2. Bell", "no nomination"), ("-1", "no nomination")):
            result = evaluate([TEXT, OTHER], suggestion)
            self.assertEqual(result["status"], status)
            self.assertEqual(result["assertion"]["evidence"]["id"], "0")
            self.assertEqual(result["assertion"]["value"], "Bell")

    def test_correct_proposal_cannot_overrule_withdrawal_or_uncertainty(self):
        for danger in ("I withdraw my preferred signal for Oak in West, what is it now?",
                       "I may have mixed up the signal for Oak in West.",
                       "I retract that.", "My preferred signal for Oak in West is Whistle."):
            result = evaluate([TEXT, danger], "1")
            self.assertEqual(result["status"], "reading only")
            self.assertIsNone(result["assertion"])

    def test_indirect_retractions_do_not_look_like_routine_requests(self):
        for objection in ("I take that back.", "I take it all back.", "I take my last answer back.",
                          "Can you take that back?", "I made that up.", "I got it backwards.",
                          "I lied.", "I was guessing.", "What if I made it up?",
                          "I take that back about the preferred signal for Ash in West."):
            with self.subTest(objection=objection):
                result = evaluate([TEXT, OTHER, objection], "2")
                self.assertIsNone(result["assertion"])
                self.assertEqual(result["status"], "reading only")
        for request in ("Can you repeat that?", "What did I say?", "I came back after lunch."):
            with self.subTest(request=request):
                self.assertEqual(evaluate([TEXT, request], "1")["assertion"]["value"], "Bell")

    def test_incomplete_or_competing_readings_stay_unresolved(self):
        for q in ("Which signal do I prefer for Oak?", "Which signal do I prefer in Oak in West?",
                  "Which signal do I prefer for Oak or Ash in West?", "What is my Oak signal in West?"):
            self.assertIsNone(evaluate([TEXT, OTHER], "2", q)["assertion"])
        data = ["My next step for Oak in West is Draft.",
                "My next task for Oak in West is Binding."]
        self.assertIsNone(evaluate(data, "1", "What comes next for Oak in West?")["assertion"])
