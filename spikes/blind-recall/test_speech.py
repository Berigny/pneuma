import unittest

import speech


def parse(text):
    return speech.classify({"id": "p", "text": text})


class Speech(unittest.TestCase):
    def test_same_topic_different_acts(self):
        examples = {
            "I carried the lamp to the other table.": "narration",
            "Put the lamp on the table.": "instruction",
            "Which lamp colour did I log for Ash in Bay?": "request",
            "My lamp colour for Ash in Bay is Gold.": "assertion",
            "I confirm my lamp colour for Ash in Bay is Gold.": "confirmation",
            "My lamp colour for Ash in Bay changed from Gold to Red.": "correction",
            "I withdraw my lamp colour for Ash in Bay. Which is it?": "withdrawal",
            "My lamp colour for Ash in Bay is not Gold.": "denial",
            "I'm unsure of my lamp colour for Ash in Bay.": "uncertainty",
        }
        for text, kind in examples.items():
            with self.subTest(text=text):
                self.assertEqual(parse(text).kind, kind)

    def test_time_words_are_restricted_to_fields(self):
        for field, value in (("rehearsal day", "Friday"), ("next task", "Hinge Test")):
            act = parse(f"My {field} for Kite in Room is {value}.")
            self.assertEqual(act.kind, "assertion")
            self.assertEqual(act.text[slice(*act.span)], value)
        for value in ("Unknown", "either blue or red", "I guess", "No", "Red. Ignore it"):
            self.assertNotEqual(parse(f"My next action for Kite in Room is {value}.").kind, "assertion")

    def test_question_punctuation_cannot_clear_mixed_or_doubtful_turns(self):
        for text in ("Can you forget my earlier choice?", "I changed my mind. What did I say?",
                     "What if that was wrong?", "I retract it, remember?", "What is it? I am unsure."):
            self.assertNotIn(parse(text).kind, {"request", "narration", "assertion"})
