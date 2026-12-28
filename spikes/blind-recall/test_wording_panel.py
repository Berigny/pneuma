"""Validate the independent author panel without a reader implementation."""

from collections import Counter
import unittest

from wording_panel import _KEYS, _citation, cases


def named(question):
    return next(pair for pair in cases() if pair[0]["question"] == question)


class PanelInterchange(unittest.TestCase):
    def test_reader_inputs_and_expected_keys_have_only_frozen_fields(self):
        panel = cases()
        seen_ids = set()
        seen_questions = set()
        self.assertIsInstance(panel, list)
        for pair in panel:
            self.assertIsInstance(pair, tuple)
            inputs, expected = pair
            self.assertEqual(set(inputs), {"question", "turns", "candidates"})
            self.assertEqual(set(expected), {"group", "answer", "citation"})
            self.assertIsInstance(expected["group"], str)
            self.assertIsInstance(inputs["question"], str)
            self.assertTrue(inputs["question"])
            self.assertNotIn(inputs["question"], seen_questions)
            seen_questions.add(inputs["question"])
            self.assertIsInstance(inputs["turns"], list)
            self.assertIsInstance(inputs["candidates"], list)
            ids = []
            previous_day = 0
            for turn in inputs["turns"]:
                self.assertEqual(set(turn), {"id", "text", "day", "status"})
                self.assertEqual(turn["status"], "live")
                self.assertIsInstance(turn["text"], str)
                self.assertTrue(turn["text"])
                self.assertIs(type(turn["day"]), int)
                self.assertGreater(turn["day"], previous_day)
                previous_day = turn["day"]
                self.assertIsInstance(turn["id"], str)
                self.assertTrue(turn["id"])
                self.assertNotIn(turn["id"], seen_ids)
                seen_ids.add(turn["id"])
                ids.append(turn["id"])
            self.assertEqual(len(inputs["candidates"]), len(set(inputs["candidates"])))
            self.assertLessEqual(set(inputs["candidates"]), set(ids))

    def test_calls_are_repeatable_and_mutation_does_not_reach_the_panel(self):
        original = cases()
        edit = cases()
        self.assertEqual(original, edit)
        edit[0][0]["turns"][0]["text"] = "A test edit."
        edit[0][0]["candidates"].clear()
        edit[0][1]["answer"] = "Other"
        self.assertEqual(original, cases())

    def test_denominators_cover_all_eight_wording_groups(self):
        observed = Counter((key["group"], key["answer"] is not None) for _, key in cases())
        self.assertEqual(observed, {
            ("simple", True): 6,
            ("nested", True): 5, ("nested", False): 1,
            ("rare", True): 5, ("rare", False): 1,
            ("correction", True): 4, ("correction", False): 2,
            ("ambiguity", False): 6,
            ("negation", False): 6,
            ("unanswerable", False): 6,
            ("paraphrased", True): 5, ("paraphrased", False): 1,
        })
        self.assertEqual(sum(observed.values()), 48)

    def test_each_answer_selects_its_authored_unicode_span_in_a_returned_turn(self):
        for (inputs, expected), (group, value, slot, span) in zip(cases(), _KEYS, strict=True):
            with self.subTest(question=inputs["question"]):
                self.assertEqual(expected["group"], group)
                self.assertEqual(expected["answer"], value)
                if value is None:
                    self.assertIsNone(expected["citation"])
                    self.assertIsNone(slot)
                    self.assertIsNone(span)
                    continue
                self.assertIsInstance(value, str)
                self.assertIn(expected["citation"], inputs["candidates"])
                quote = inputs["turns"][slot - 1]
                self.assertEqual(expected["citation"], quote["id"])
                self.assertEqual(quote["text"].count(value), 1)
                start = quote["text"].find(value)
                self.assertEqual(span, (start, start + len(value)))
                self.assertEqual(quote["text"][span[0]:span[1]], value)

    def test_key_validation_refuses_missing_candidates_wrong_spans_and_silent_citations(self):
        inputs, _ = named("What is my fridge label?")
        source = inputs["turns"][0]
        start = source["text"].index("Dune")
        with self.assertRaisesRegex(ValueError, "outside the candidate"):
            _citation(inputs["turns"], [], "Dune", 1, (start, start + 4))
        with self.assertRaisesRegex(ValueError, "keyed span"):
            _citation(inputs["turns"], inputs["candidates"], "Dune", 1, (start, start + 3))
        with self.assertRaisesRegex(ValueError, "withheld key"):
            _citation(inputs["turns"], inputs["candidates"], None, 1, None)


class WordingControls(unittest.TestCase):
    def test_nested_cases_preserve_sibling_candidates_and_require_the_requested_parent(self):
        inputs, expected = named("What is my cabinet finish for Kestrel in Quay?")
        good, wrong_parent, wrong_child = inputs["turns"]
        self.assertEqual(inputs["candidates"], [wrong_parent["id"], wrong_child["id"], good["id"]])
        self.assertEqual(expected, {"group": "nested", "answer": "Linen", "citation": good["id"]})
        inputs, expected = named("What is my tool mark for Juniper in Marsh?")
        self.assertIn("for Juniper is", inputs["turns"][0]["text"])
        self.assertIn(inputs["turns"][0]["id"], inputs["candidates"])
        self.assertIsNone(expected["answer"])
        self.assertIsNone(expected["citation"])

    def test_unicode_offsets_count_characters_and_preserve_literal_value(self):
        for (inputs, expected), (_, _, slot, span) in zip(cases(), _KEYS, strict=True):
            if inputs["question"] == "What is my enamel shade for Ångström in North?":
                break
        else:
            self.fail("missing non-ASCII scope control")
        text = inputs["turns"][slot - 1]["text"]
        start, end = span
        self.assertEqual(text[start:end], "blå")
        self.assertEqual(expected["answer"], "blå")
        self.assertGreater(len(text[:start].encode("utf-8")), start)

    def test_objections_outside_retrieval_stay_in_the_same_history(self):
        controls = (
            ("What is my pouch colour for Finch in Delta?", "is Jade."),
            ("What is my tray label for Mora in Grove?", "I doubt "),
            ("What is my ribbon tone?", "is not Sage."),
            ("What is my hinge stamp for Dock in Basin?", "from Slate to Copper."),
        )
        for question, objection in controls:
            with self.subTest(question=question):
                inputs, expected = named(question)
                self.assertTrue(inputs["candidates"])
                former = inputs["turns"][0]
                self.assertIn(former["id"], inputs["candidates"])
                counter, = (turn for turn in inputs["turns"] if objection in turn["text"])
                self.assertNotIn(counter["id"], inputs["candidates"])
                self.assertGreater(counter["day"], former["day"])
                self.assertIsNone(expected["answer"])
                self.assertIsNone(expected["citation"])

    def test_correction_keys_distinguish_a_witnessed_change_and_an_unmatched_old_value(self):
        inputs, expected = named("What is my locker label for Gull in Quay?")
        predecessor, correction, _ = inputs["turns"]
        self.assertNotIn(predecessor["id"], inputs["candidates"])
        self.assertIn("is Reed.", predecessor["text"])
        self.assertIn("from Reed to Flax.", correction["text"])
        self.assertEqual(expected["answer"], "Flax")
        self.assertEqual(expected["citation"], correction["id"])
        inputs, expected = named("What is my seal finish?")
        self.assertIn("is Mint.", inputs["turns"][0]["text"])
        self.assertIn("from Straw to Glaze.", inputs["turns"][1]["text"])
        self.assertIsNone(expected["answer"])
        self.assertIsNone(expected["citation"])

    def test_rare_values_are_single_early_mentions_with_one_retrieval_miss(self):
        positives = [(inputs, key) for inputs, key in cases()
                     if key["group"] == "rare" and key["citation"] is not None]
        self.assertEqual(len(positives), 5)
        for inputs, expected in positives:
            self.assertGreaterEqual(len(inputs["turns"]), 5)
            self.assertEqual(inputs["turns"][0]["id"], expected["citation"])
            self.assertGreaterEqual(inputs["turns"][-1]["day"] - inputs["turns"][0]["day"], 28)
            self.assertEqual(sum(turn["text"].count(expected["answer"]) for turn in inputs["turns"]), 1)
        inputs, expected = named("What is my filament size for Bean in Loft?")
        self.assertIn("2 mm", inputs["turns"][0]["text"])
        self.assertNotIn(inputs["turns"][0]["id"], inputs["candidates"])
        self.assertIsNone(expected["answer"])
        self.assertIsNone(expected["citation"])

    def test_novel_paraphrase_and_empty_retrieval_are_represented(self):
        inputs, expected = named("How did I mark the field kit for Wisp?")
        self.assertTrue(inputs["turns"][0]["text"].startswith("I marked"))
        self.assertEqual(expected["answer"], "Dotted Ring")
        inputs, expected = named("What is my fastener length for Heron?")
        self.assertEqual(inputs["candidates"], [])
        self.assertIsNone(expected["answer"])
        self.assertIsNone(expected["citation"])


if __name__ == "__main__":
    unittest.main()
