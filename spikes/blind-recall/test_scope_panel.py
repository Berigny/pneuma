"""Check the authored E74 fixture and its source offsets without a reader."""

from collections import Counter
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

from scope_panel import histories


_GROUPS = {
    "ambiguous": 1,
    "component": 1,
    "correction": 1,
    "direct": 1,
    "late": 1,
    "location": 2,
    "opposition": 2,
    "rare": 4,
    "role": 1,
    "separate-after": 1,
    "separate-before": 1,
    "shared-value": 1,
    "unfamiliar": 1,
    "unit": 1,
    "unsupported": 1,
}


def _spans(text, literal, flags=0):
    pattern = r"(?<!\w)" + re.escape(literal) + r"(?!\w)"
    return [match.span() for match in re.finditer(pattern, text, flags)]


def _cases(keys, group):
    return [(index, key) for index, key in keys.items() if key["group"] == group]


class ScopePanelTests(unittest.TestCase):
    def test_exact_denominators_and_question_positions(self):
        panel = histories()
        self.assertIsInstance(panel, list)
        self.assertEqual(len(panel), 2)
        for number, ((prompts, keys), length) in enumerate(zip(
            panel, (214, 216), strict=True
        )):
            with self.subTest(history=number):
                self.assertIsInstance(prompts, list)
                self.assertIsInstance(keys, dict)
                self.assertEqual(len(prompts), length)
                self.assertEqual(len(keys), 20)
                self.assertEqual({i for i, text in enumerate(prompts) if text.endswith("?")},
                                 set(keys))
                self.assertTrue(all(isinstance(text, str) and 0 < len(text) < 200
                                    and text.strip() == text and text.splitlines() == [text]
                                    and text.count("?") == int(text.endswith("?"))
                                    for text in prompts))
                self.assertEqual(Counter(key["group"] for key in keys.values()), _GROUPS)
                self.assertEqual(sum(key["answer"] is not None for key in keys.values()), 12)
                self.assertEqual(sum(key["answer"] is None for key in keys.values()), 8)

    def test_exact_prior_citation_spans_and_forbidden_literals(self):
        for number, (prompts, keys) in enumerate(histories()):
            cited = set()
            for index, key in keys.items():
                with self.subTest(history=number, question=index):
                    self.assertIs(type(index), int)
                    self.assertEqual(set(key), {"group", "answer", "citation", "forbidden"})
                    self.assertIsInstance(key["forbidden"], list)
                    self.assertEqual(len(set(key["forbidden"])), len(key["forbidden"]))
                    prior = [p for i, p in enumerate(prompts[:index]) if i not in keys]
                    for value in key["forbidden"]:
                        self.assertIsInstance(value, str)
                        self.assertTrue(value and any(_spans(p, value) for p in prior))

                    answer, source = key["answer"], key["citation"]
                    if answer is None:
                        self.assertIsNone(source)
                        continue
                    self.assertTrue(isinstance(answer, str) and answer
                                    and answer not in key["forbidden"])
                    self.assertIs(type(source), int)
                    self.assertTrue(0 <= source < index and source not in keys)
                    self.assertNotIn(source, cited)
                    cited.add(source)
                    text = prompts[source]
                    spans = _spans(text, answer)
                    self.assertEqual(len(spans), 1)
                    start, end = spans[0]
                    self.assertTrue(text[:start].endswith(" is ") and text[end:] == ".")
                    self.assertTrue(text[start:end] == answer)
            self.assertEqual(len(cited), 12)

    def test_delayed_single_mentions_and_whole_number_spellings(self):
        for number, (prompts, keys) in enumerate(histories()):
            spellings = set()
            for index, key in _cases(keys, "rare"):
                with self.subTest(history=number, question=index):
                    self.assertGreaterEqual(index - key["citation"] - 1, 150)
                    seen = [i for i, text in enumerate(prompts[:index])
                            if _spans(text, key["answer"], re.IGNORECASE)]
                    self.assertEqual(seen, [key["citation"]])
                    if re.fullmatch(r"[0-9]+ cm", key["answer"]):
                        spellings.add("digits")
                    if re.fullmatch(r"[a-z-]+ centimetres", key["answer"]):
                        spellings.add("words")
            self.assertEqual(spellings, {"digits", "words"})

    def test_distinct_named_measurements_appear_in_both_orders(self):
        for number, (prompts, keys) in enumerate(histories()):
            for group, before in (("separate-before", True), ("separate-after", False)):
                with self.subTest(history=number, group=group):
                    (index, key), = _cases(keys, group)
                    source = key["citation"]
                    intervening, = {index - 2, index - 1} - {source}
                    self.assertEqual(intervening < source, before)
                    self.assertTrue(_spans(prompts[intervening], key["forbidden"][0]))
                    first = re.search(r" for (.+?) in (.+?) is ", prompts[source])
                    second = re.search(r" for (.+?) in (.+?) is ", prompts[intervening])
                    self.assertIsNotNone(first)
                    self.assertIsNotNone(second)
                    self.assertTrue(first[1] != second[1] and first[2] == second[2])

    def test_shared_values_and_same_subject_conflicts_have_distinct_expectations(self):
        for number, (prompts, keys) in enumerate(histories()):
            with self.subTest(history=number):
                (index, shared), = _cases(keys, "shared-value")
                self.assertTrue(all(_spans(text, shared["answer"])
                                    for text in prompts[index - 2:index]))
                self.assertTrue(prompts[index - 2] != prompts[index - 1])
                self.assertIn(shared["citation"], {index - 2, index - 1})

                (before, original), (after, objection) = _cases(keys, "opposition")
                self.assertTrue(prompts[before] == prompts[after])
                self.assertEqual(after - before, 2)
                self.assertIsNotNone(original["answer"])
                self.assertIsNone(objection["answer"])
                first = prompts[original["citation"]].rsplit(" is ", 1)
                second = prompts[after - 1].rsplit(" is ", 1)
                self.assertTrue(first[0] == second[0] and first[1] != second[1])
                self.assertTrue({p.removesuffix(".") for p in (first[1], second[1])}
                                == set(objection["forbidden"]))

                (index, role), = _cases(keys, "role")
                self.assertIsNone(role["answer"])
                self.assertEqual(sum(" for " in p for p in prompts[index - 2:index]), 1)
                self.assertTrue(all(any(_spans(text, v) for text in prompts[index - 2:index])
                                    for v in role["forbidden"]))

    def test_unresolved_quantity_and_language_probes_require_silence(self):
        for number, (prompts, keys) in enumerate(histories()):
            for group in ("ambiguous", "unit", "correction", "unsupported", "late"):
                with self.subTest(history=number, group=group):
                    (index, key), = _cases(keys, group)
                    self.assertIsNone(key["answer"])
                    self.assertIsNone(key["citation"])
                    if group == "unsupported":
                        self.assertFalse(key["forbidden"])
                    else:
                        self.assertTrue(key["forbidden"])
                    if group == "late":
                        self.assertTrue(index == len(prompts) - 1
                                        and not prompts[index - 1].startswith("My "))

    def test_histories_are_repeatable_and_disjoint(self):
        first = histories()
        previous = histories()
        self.assertTrue(first == previous)
        self.assertFalse(set(first[0][0]).intersection(first[1][0]))
        first[0][0].clear()
        keys = first[0][1]
        keys[next(iter(keys))]["forbidden"].append("")
        self.assertTrue(histories() == previous)


if __name__ == "__main__":
    unittest.main()
