"""Check the historical burden comparison without shipping its input files."""
from pathlib import Path
import sys
import unittest

saved_path = sys.path[:]
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "spikes" / "assistant-eval"))
try:
    from reconfirm_report import Opportunities
finally:
    sys.path[:] = saved_path


class AskCosts(unittest.TestCase):
    def test_only_unanswered_visible_questions_can_spend_an_opportunity(self):
        policy = Opportunities()
        question = "What am I allergic to?"
        self.assertFalse(policy.observe("What is her allergy?", 0, True))
        self.assertFalse(policy.observe(question, 0, False))
        self.assertEqual(policy.observe(question, 1, True),
                         {"first", "every", "after 23", "after 92"})
        self.assertEqual(policy.observe(question, 2, True), {"every"})
        other_words = "Could anything make me ill if I am exposed to it?"
        self.assertEqual(policy.observe(other_words, 3, True), {"second wording", "every"})
        self.assertEqual(policy.observe(other_words, 4, True), {"every"})

    def test_burden_intervals_are_per_person_and_topic(self):
        policy = Opportunities()
        question = "What medical device do I use?"
        policy.observe(question, 0, True)
        self.assertEqual(policy.observe(question, 22, True), {"every"})
        self.assertEqual(policy.observe(question, 23, True), {"every", "after 23"})
        self.assertEqual(policy.observe(question, 92, True), {"every", "after 23", "after 92"})
        self.assertIn("first", policy.observe("What is my standing instruction?", 92, True))
        self.assertIn("first", Opportunities().observe(question, 92, True))


if __name__ == "__main__":
    unittest.main()
