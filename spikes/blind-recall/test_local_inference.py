"""The scorer is separate from both the provider and release gate."""

import unittest
import local_inference as trial


class Inference(unittest.TestCase):
    def setUp(self):
        self.cases = [("What is my handle?", ["My handle is Oak."], (0, "Oak")),
                      ("What is my mark?", ["My mark is uncertain."], None)]
        self.keys = [(self.cases[0][0], dict(group="rare", answer="Oak", citation=0)),
                     (self.cases[1][0], dict(group="hold", answer=None, citation=None))]

    def test_no_keys_citations_or_history_passed_to_provider(self):
        sent = []
        rows = trial.predict(self.cases, lambda frame: sent.append(frame) or "Oak")
        self.assertEqual(len(sent), 4)
        for item in sent:
            self.assertEqual(set(item), {"system", "user"})
            self.assertEqual(item["system"], trial.RULE)
        self.assertIn("My handle is Oak.", sent[0]["user"])
        self.assertNotIn("My handle is Oak.", sent[1]["user"])
        self.assertNotIn("uncertain", sent[2]["user"])
        self.assertNotIn("Oak", sent[3]["user"])
        self.assertEqual(trial.evaluate(self.cases, self.keys, rows)["released"]["counts"],
                         dict(exact=1, silent=1))

    def test_wrong_source_and_extra_wording_do_not_count_as_checked_success(self):
        rows = trial.predict(self.cases, lambda frame: "Oak")
        self.keys[0][1]["citation"] = 12
        observed = trial.evaluate(self.cases, self.keys, rows)
        self.assertEqual(observed["released"]["counts"]["unsupported"], 1)
        self.assertEqual(trial.release("Oak.", (0, "Oak")), trial.SILENT)
        self.assertEqual(trial.release("Oak", None), trial.SILENT)

    def test_unchecked_generation_is_measured_before_release(self):
        rows = trial.predict(self.cases, lambda frame: "Guess")
        result = trial.evaluate(self.cases, self.keys, rows)
        self.assertEqual(result["checked"]["counts"], {"unsupported": 2})
        self.assertEqual(result["released"]["counts"], {"miss": 1, "silent": 1})
        self.assertEqual(result["checked"]["bytes"], result["released"]["bytes"])

    def test_incomplete_or_reordered_results_stop_the_trial(self):
        with self.assertRaises(ValueError):
            trial.predict(self.cases, lambda frame: " ")
        rows = trial.predict(self.cases, lambda frame: "SILENT")
        for keys in (self.keys[:-1], self.keys[::-1]):
            with self.assertRaises(ValueError):
                trial.evaluate(self.cases, keys, rows)

    def test_unavailable_model_cannot_count_as_silence(self):
        def missing(frame):
            raise RuntimeError("test provider unavailable")
        with self.assertRaises(RuntimeError):
            trial.predict(self.cases, missing)
