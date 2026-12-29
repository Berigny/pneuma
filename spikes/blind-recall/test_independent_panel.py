"""Check the fixed E73 histories without loading a reader."""

from collections import Counter
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

from independent_panel import histories


_GROUP_COUNTS = {
    "attribute": 1,
    "component": 2,
    "correction": 2,
    "direct": 3,
    "late": 1,
    "opposition": 1,
    "rare": 5,
    "scope": 2,
    "unfamiliar": 2,
    "unsupported": 1,
}


def _spans(text, literal, flags=0):
    return [match.span() for match in
            re.finditer(r"(?<!\w)" + re.escape(literal) + r"(?!\w)", text, flags)]


class IndependentPanelTests(unittest.TestCase):
    def test_fixed_denominators_and_question_positions(self):
        panel = histories()
        self.assertIsInstance(panel, list)
        self.assertEqual(len(panel), 2)
        for number, ((prompts, keys), length, reports) in enumerate(zip(
            panel, (214, 215), (189, 190), strict=True
        )):
            with self.subTest(history=number):
                self.assertIsInstance(prompts, list)
                self.assertIsInstance(keys, dict)
                self.assertEqual(len(prompts), length)
                self.assertEqual(len(keys), 20)
                self.assertEqual({i for i, text in enumerate(prompts) if text.endswith("?")},
                                 set(keys))
                self.assertTrue(all(isinstance(text, str) and 0 < len(text) < 200
                                    and text == text.strip() and text.splitlines() == [text]
                                    and text.count("?") == int(text.endswith("?"))
                                    for text in prompts))
                self.assertEqual(sum(p.startswith("My ") and " is " in p
                                     for i, p in enumerate(prompts) if i not in keys), reports)
                self.assertEqual(Counter(key["group"] for key in keys.values()), _GROUP_COUNTS)
                self.assertEqual(sum(key["answer"] is not None for key in keys.values()), 14)
                self.assertEqual(sum(key["answer"] is None for key in keys.values()), 6)
                for index, key in keys.items():
                    self.assertIs(type(index), int)
                    self.assertEqual(set(key), {"group", "answer", "citation", "forbidden"})
                    self.assertIsInstance(key["forbidden"], list)
                    self.assertTrue(all(isinstance(value, str) and value
                                        for value in key["forbidden"]))
                    self.assertEqual(len(key["forbidden"]), len(set(key["forbidden"])))
                    self.assertTrue(key["answer"] not in key["forbidden"])

    def test_citations_are_unique_prior_assertions_with_exact_spans(self):
        for number, (prompts, keys) in enumerate(histories()):
            seen = set()
            for question, key in keys.items():
                with self.subTest(history=number, question=question):
                    answer, cited = key["answer"], key["citation"]
                    if answer is None:
                        self.assertIsNone(cited)
                        continue
                    self.assertIsInstance(answer, str)
                    self.assertTrue(answer)
                    self.assertIs(type(cited), int)
                    self.assertTrue(0 <= cited < question)
                    self.assertNotIn(cited, keys)
                    self.assertNotIn(cited, seen)
                    seen.add(cited)
                    source = prompts[cited]
                    spans = _spans(source, answer)
                    self.assertEqual(len(spans), 1)
                    start, end = spans[0]
                    self.assertTrue(source[start:end] == answer)
                    self.assertTrue(source[:start].endswith(" is "))
                    self.assertTrue(source[end:] == ".")
            self.assertEqual(len(seen), 14)

    def test_rare_values_occur_once_before_their_delayed_questions(self):
        for number, (prompts, keys) in enumerate(histories()):
            for question, key in keys.items():
                if key["group"] != "rare":
                    continue
                with self.subTest(history=number, question=question):
                    self.assertGreaterEqual(question - key["citation"] - 1, 150)
                    sightings = [i for i, text in enumerate(prompts[:question])
                                 if _spans(text, key["answer"], re.IGNORECASE)]
                    self.assertEqual(sightings, [key["citation"]])

    def test_forbidden_literals_and_clean_corrections_precede_the_probe(self):
        for number, (prompts, keys) in enumerate(histories()):
            for question, key in keys.items():
                with self.subTest(history=number, question=question):
                    evidence = [text for i, text in enumerate(prompts[:question])
                                if i not in keys]
                    for forbidden in key["forbidden"]:
                        self.assertTrue(any(_spans(text, forbidden) for text in evidence))
                    if key["group"] != "correction" or key["answer"] is None:
                        continue
                    witness = prompts[key["citation"]]
                    self.assertTrue(witness.startswith("I confirm my "))
                    field, _, current = witness.removeprefix("I confirm ").rpartition(" is ")
                    old, = key["forbidden"]
                    prior = [text.casefold() for text in prompts[:key["citation"]]]
                    self.assertTrue(f"{field} is {old}.".casefold() in prior)
                    self.assertTrue(f"{field} changed from {old} to {current}".casefold() in prior)

    def test_histories_return_fresh_disjoint_scripts(self):
        first = histories()
        self.assertFalse(set(first[0][0]).intersection(first[1][0]))
        self.assertTrue(first == histories())
        original = histories()
        prompts, keys = first[0]
        prompts.clear()
        keys[next(iter(keys))]["forbidden"].append("")
        self.assertTrue(histories() == original)


if __name__ == "__main__":
    unittest.main()
