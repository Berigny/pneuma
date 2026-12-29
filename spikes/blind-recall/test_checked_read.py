"""Known controls for the checked reader. Independent panels are run only by opt-in."""

from unittest import TestCase, mock
import json
import os

import chat_decision
import checked_read as c
import delivery


def index_for(texts):
    index = c.Index()
    pairs = [(str(n), f'r{n}') for n in range(len(texts))]
    for pair, text in zip(pairs, texts, strict=True):
        index.record(pair, text)
    return index, pairs


class Selection(TestCase):
    def compare(self, texts, question, expected):
        index, pairs = index_for(texts)
        selected, counts = index.select(question, pairs)
        rows = chat_decision.proposals(texts, len(texts))
        retained = c.exhaustive(question, rows)
        self.assertEqual(selected, tuple(r["id"] for r in retained))
        self.assertEqual(len(texts), len(retained) + sum(counts.values()))
        result = delivery.confirm(question, retained, selected)
        self.assertEqual(expected, result and result["value"])
        return result, counts

    def test_expanded_attribute_preserves_live_source(self):
        result, counts = self.compare(["My tripod height is Short.", "My tripod material is Iron."],
                                      "What is my tripod height?", "Short")
        self.assertEqual(counts, {"field":1})
        self.assertEqual((result["subject"], result["attribute"], result["evidence"]["id"]),
                         ("tripod", "height", "0"))

    def test_protect_original_and_superseded_values(self):
        self.compare(["My mug capacity is Tall.", "My mug material is Tall."],
                     "What is my mug capacity?", None)
        self.compare(["My mug capacity is Tall.", "I changed my mug capacity from Tall to Small.",
                      "I confirm my mug capacity is Small.", "My mug material is Tall."],
                     "What is my mug capacity?", None)

    def test_unknowns_disagreement_and_shifted_scope_are_retained(self):
        for text in ("My tag colour for Moss in East is Red.",
                     "My badge colour in East in Campus is not Jade.",
                     "My badge colour for Moss in East is not Jade.",
                     "That one might have been wrong."):
            self.compare(["My badge colour for Moss in East is Jade.", "My tag holder is Small.", text],
                         "What is my badge colour for Moss in East?", None)

    def test_no_missing_receipt_or_body(self):
        index, pairs = index_for(["My tripod height is Short."])
        post = mock.Mock(return_value={"opened":0, "available":1, "records":[]})
        with self.assertRaises(ValueError):
            c.read(post, "What is my tripod height?", index, [])
        post.assert_not_called()
        with self.assertRaises(ValueError):
            c.read(post, "What is my tripod height?", index, pairs)
        post.side_effect = RuntimeError("unavailable")
        with self.assertRaises(RuntimeError):
            c.read(post, "What is my tripod height?", index, pairs)

    def test_unknown_question_and_uncertain_labels_save_no_bodies(self):
        index, pairs = index_for(["My badge colour is Jade.", "My badge appearance is Plain.",
                                  "My paper weight is Heavy."])
        for question in ("Which one?", "What is my badge colour?"):
            self.assertEqual(index.select(question, pairs)[0], ("0","1","2"))


if "PNEUMA_EARLY_TRIAL" in os.environ:
    class VaultComparison(TestCase):
        reports = {}

        @classmethod
        def tearDownClass(cls):
            print("CITED-TRIAL " + json.dumps(cls.reports, sort_keys=True), flush=True)

        def check_panel(self, name, histories):
            import provider_trial
            log = []
            report, cases, keys = c.run(os.environ["PNEUMA_EARLY_TRIAL"], histories, receipts_log=log)
            self.reports[name] = report
            provider_trial.source_check(cases, keys, histories, log)
            full, early = report["complete"], report["early"]
            self.assertEqual(full["counts"], early["counts"])
            self.assertEqual(full["opened"], early["available"])
            self.assertEqual(full["opened"], sum(early[k] for k in ("opened","field","both","name")))
            self.assertEqual(early["exposed"], 0)
            self.assertNotIn("unsupported", early["counts"])

        def test_public_comparison(self):
            import fresh_panel
            self.check_panel("prior", fresh_panel.histories())

        def test_separately_authored_comparison(self):
            import independent_panel
            self.check_panel("independent", independent_panel.histories())
