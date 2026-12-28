"""Synthetic controls for full reads and selection before body acquisition."""

import json
import os
import unittest
from unittest.mock import patch

import chat_decision
import early_chat as trial


def inputs(prompts, question="What is my badge colour for Moss in East?", candidates=None):
    turns = chat_decision.proposals(prompts, len(prompts))
    return dict(turns=turns, question=question, candidates=(
        [t["id"] for t in turns] if candidates is None else candidates))


FACT = "My badge colour for Moss in East is Azure."


class BodySelection(unittest.TestCase):
    def compare(self, *args, expected=None, **kwargs):
        result = trial.compare_case(inputs(*args, **kwargs))
        self.assertEqual(result["early"], expected)
        self.assertEqual(result["complete"], expected)
        return result

    def test_relationships_recover_an_answer_without_widening_citation_rights(self):
        prompts = [FACT, "My tag holder is Small."]
        self.assertIsNone(self.compare(prompts, expected=("0", "Azure"))["prior"])
        self.compare(prompts, candidates=["1"])
        self.compare(prompts + ["My badge colour for Moss in East is Amber."], candidates=["0"])

    def test_alias_ambiguity_and_old_review_cases_survive_selection(self):
        for objection in ("My tag colour for Moss in East is Red.",
                          "My badge shade for Moss in East is not Azure.",
                          "My badge appearance for Moss in East is anything other than Azure.",
                          "I changed my badge pigmentation for Moss in East from Azure to Amber.",
                          "My badge appearance in East in Campus is not Azure.",
                          "My badge colour in East in Campus is not Azure.",
                          "My badge colour in Moss in East is Azure.",
                          "That one might have been wrong."):
            self.compare([FACT, "My tag holder is Small.", objection], candidates=["0"])

    def test_unavailable_and_caution_rows_cannot_supply_an_exclusion(self):
        request = inputs([FACT, "My cap colour is Amber."], candidates=["0"])
        request["turns"][1].update(status="erased", text=None)
        self.assertTrue(all(x is None for x in trial.compare_case(request).values()))
        for text in ("My cap colour is not Amber.", "My cap colour is Wrong.",
                     "My tag holder is anything other than Blue.", "My tag holder is Red?",
                     "I changed my badge holder from Felt to Silk.", "My badge detail is colour."):
            self.assertIsNone(trial.classify(text)[0])

    def test_protect_predecessors_and_retain_every_candidate_interpretation(self):
        index = trial.SessionIndex()
        pairs = [("a", "b"), ("c", "d"), ("e", "f")]
        index.record(pairs[0], "My cap colour is Red.")
        index.record(pairs[1], "My tag holder is Small.")
        question = "What is my badge colour?"
        self.assertEqual(index.read(question, pairs[:2]), ())
        index.record(pairs[2], "I changed my cap colour from Red to Gold.")
        self.assertEqual(index.read(question, pairs), ("a", "e"))
        self.assertEqual(index.read("Which one?", pairs), ("a", "c", "e"))
        with self.assertRaises(ValueError):
            index.read(question, pairs[:2])
        self.assertEqual(set(trial.requests("What is my badge detail?")), {"badge colour", "badge code"})

    def test_selection_is_based_on_metadata_before_the_transport_opens_bodies(self):
        index = trial.SessionIndex()
        pairs = [("1", "2"), ("3", "4"), ("5", "6")]
        for pair, text in zip(pairs, [FACT, "My badge colour for Pine in East is Amber.",
                                     "My cap colour is Blue."], strict=True):
            index.record(pair, text)
        with patch.object(trial.phrasing, "read", side_effect=AssertionError("read during lookup")):
            self.assertEqual(index.read(inputs([])["question"], pairs), ("1",))

        def transport(route, payload):
            self.assertEqual(route, "/trial/read")
            self.assertEqual(payload, dict(receipts=pairs, selected=("1",)))
            return dict(opened=1, available=3, records=[dict(id="1", text=FACT)])

        answer, _, ids, cost = trial.read_once(transport, "early", inputs([])["question"], pairs, index)
        self.assertEqual((answer, ids, cost["opened"]), (("1", "Azure"), ("1",), 1))

    def test_current_and_replaced_literals_survive_relationship_filtering(self):
        for scope in ("", " in East", " in Moss in East", " for Moss in East"):
            self.compare([FACT, f"My tag holder{scope} is Azure."], candidates=["0"])
        rows = ["My paper weight is Light.", "I changed my paper weight from Light to Heavy.",
                "I confirm my paper weight is Heavy."]
        self.compare(rows + ["My paper colour is Light."], "What is my paper weight?")
        self.compare(rows + ["My paper colour is Pale."], "What is my paper weight?",
                     expected=("2", "Heavy"))

    def test_shifted_labels_cannot_clear_an_objection(self):
        for text in ("My tag colour for East in Moss is Red.",
                     "My tag colour for East in Moss is not Azure.",
                     "My badge colour for East in Moss is not Azure.",
                     "My badge colour in East in Campus is not Azure."):
            self.compare([FACT, text], candidates=["0"])
        self.compare([FACT, "My tag holder in East is Small."], candidates=["0"])
        self.compare([FACT, "My tag holder in Moss in East is Small."], candidates=["0"])

    def test_mentions_of_the_referent_and_repeated_labels(self):
        for name in ("Moss", "East", "Badge"):
            self.compare([FACT, f"My tag holder is {name}."], candidates=["0"])
        self.compare(["My badge colour for Moss in Moss is Azure."],
                     "What is my badge colour for Moss in Moss?", expected=("0", "Azure"))
        self.compare(["My badge colour for Moss in Moss is Azure.",
                      "My badge colour in Moss in Moss is not Azure."],
                     "What is my badge colour for Moss in Moss?")

    def test_invalid_counts_or_substituted_source_abort(self):
        for opened, available, key in ((0, 3, "a"), (1, 2, "a"), (1, 3, "wrong")):
            with self.assertRaises(ValueError):
                trial.verified_rows(dict(opened=opened, available=available,
                                         records=[dict(id=key, text=FACT)]), ("a",), 3)

    def test_frozen_public_panels_report_all_losses_and_gains(self):
        results = trial.panels()
        for name, positives, holds, before in (("earlier", 25, 23, 12), ("extended", 30, 11, 27)):
            row = results[name]
            self.assertEqual(row["early"], row["complete"])
            self.assertEqual(row["prior"]["counts"]["supported"], before)
            self.assertEqual(row["early"]["counts"],
                             dict(supported=before + 2, miss=positives - before - 2, silent=holds))
            self.assertEqual(row["early"]["paired"]["miss->supported"], 2)


if "PNEUMA_EARLY_TRIAL" in os.environ:
    class RealVault(unittest.TestCase):
        summary = {}

        @classmethod
        def tearDownClass(cls):
            print("EARLY-TRIAL " + json.dumps(cls.summary, sort_keys=True), flush=True)

        def test_independent_scripts_on_the_selected_and_complete_bridge(self):
            import fresh_panel
            scripts = fresh_panel.histories()
            result, cases = trial.run(os.environ["PNEUMA_EARLY_TRIAL"], scripts)
            type(self).summary["fresh"] = result
            self.assertEqual(len(cases), sum(len(keys) for _, keys in scripts))
            full, selected = result["complete"], result["early"]
            self.assertEqual(full["opened"], full["available"])
            self.assertLessEqual(selected["opened"], full["opened"])
            for field in ("counts", "groups", "paired", "context"):
                self.assertEqual(selected[field], full[field])

        def test_dense_known_relations_and_late_objection(self):
            result, _ = trial.run(os.environ["PNEUMA_EARLY_TRIAL"], trial.calibration())
            type(self).summary["controlled"] = result
            self.assertEqual(result["early"]["counts"], dict(supported=2, silent=1))
            self.assertLess(result["early"]["opened"], result["complete"]["opened"])
