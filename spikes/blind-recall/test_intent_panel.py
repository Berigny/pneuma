"""Check the authored scripts without loading a reader or provider."""

from collections import Counter
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from intent_panel import panel


def _find(text, value):
    whole_value = r"(?<!\w)" + re.escape(value) + r"(?!\w)"
    return [match.span() for match in re.finditer(whole_value, text, re.IGNORECASE)]


def _group(keys, label):
    return [(index, key) for index, key in keys.items() if key["group"] == label]


class IntentPanelTests(unittest.TestCase):
    def test_four_phases_fit_the_history_budget(self):
        for natural in (False, True):
            with self.subTest(script=natural):
                turns, keys = panel(natural)
                self.assertIsInstance(turns, list)
                phases = [phase for phase, _ in turns]
                self.assertEqual(phases, sorted(phases))
                self.assertTrue(all(type(phase) is int for phase in phases))
                self.assertEqual(Counter(phases), {0: 23, 1: 23, 2: 23, 3: 23})
                self.assertEqual(Counter(phases[i] for i in keys), {0: 4, 1: 4, 2: 4, 3: 4})
                self.assertTrue(all(isinstance(row, tuple) for row in turns))
                texts = [text for _, text in turns]
                self.assertTrue(all(isinstance(text, str) and 0 < len(text) <= 100
                                    and text.isascii() and text.isprintable()
                                    and text == text.strip()
                                    and text.count("?") == int(text.endswith("?"))
                                    for text in texts))
                self.assertLess(len("\n".join(texts)), 5400)

    def test_keys_cover_only_the_sixteen_questions(self):
        for natural in (False, True):
            with self.subTest(script=natural):
                turns, keys = panel(natural)
                self.assertIsInstance(keys, dict)
                self.assertEqual(len(keys), 16)
                questions = {i for i, (_, text) in enumerate(turns) if text.endswith("?")}
                self.assertEqual(set(keys), questions)
                self.assertEqual(sum(key["answer"] is not None for key in keys.values()), 10)
                for index, key in keys.items():
                    self.assertIs(type(index), int)
                    self.assertEqual(set(key), {"group", "answer", "citation"})
                    self.assertTrue(isinstance(key["group"], str) and key["group"])
                    if key["answer"] is None:
                        self.assertIsNone(key["citation"])

    def test_supported_answers_use_exact_prior_user_spans(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            seen = set()
            for index, key in keys.items():
                with self.subTest(script=natural, question=index):
                    answer, cited = key["answer"], key["citation"]
                    if answer is None:
                        continue
                    self.assertTrue(isinstance(answer, str) and answer)
                    self.assertIs(type(cited), int)
                    self.assertTrue(0 <= cited < index and cited not in keys)
                    self.assertNotIn(cited, seen)
                    seen.add(cited)
                    source = turns[cited][1]
                    self.assertTrue(source.startswith(("My ", "I confirm my ")))
                    spans = _find(source, answer)
                    self.assertEqual(len(spans), 1)
                    start, end = spans[0]
                    self.assertTrue(source[start:end] == answer)
                    self.assertTrue(source[:start].endswith(" is ") and source[end:] == ".")
                    self.assertFalse(_find(turns[index][1], answer))
            self.assertEqual(len(seen), 10)

    def test_delayed_reports_have_only_one_mention(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            rare = _group(keys, "rare")
            self.assertEqual([turns[index][0] for index, _ in rare], [2, 3])
            for index, key in rare:
                with self.subTest(script=natural, question=index):
                    self.assertGreaterEqual(index - key["citation"] - 1, 50)
                    self.assertEqual(turns[key["citation"]][0], 0)
                    hits = [i for i, (_, text) in enumerate(turns) if _find(text, key["answer"])]
                    self.assertEqual(hits, [key["citation"]])

    def test_corrected_preference_and_resumed_work_have_current_confirmations(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            (_, preferred), = _group(keys, "preference")
            (_, corrected), = _group(keys, "correction")
            (before, queued), (after, resumed) = _group(keys, "work")
            self.assertEqual((turns[before][0], turns[after][0]), (1, 2))
            for earlier, later in ((preferred, corrected), (queued, resumed)):
                with self.subTest(script=natural, citation=later["citation"]):
                    report = turns[later["citation"]][1]
                    self.assertTrue(report.startswith("I confirm "))
                    field, _, _ = report.removeprefix("I confirm ").rpartition(" is ")
                    self.assertTrue(earlier["answer"] != later["answer"])
                    change = f"{field} changed from {earlier['answer']} to {later['answer']}."
                    prior = [text.casefold() for _, text in
                             turns[earlier["citation"] + 1:later["citation"]]]
                    self.assertTrue(change.casefold() in prior)

    def test_subject_property_collision_leaves_two_plausible_values(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            (index, key), = _group(keys, "intent")
            self.assertIsNone(key["answer"])
            first, second = [text.casefold() for _, text in turns[index - 2:index]]
            first_subject, _, first_place = first.partition(" for ")[2].partition(" in ")
            second_field, _, second_scope = second.partition(" for ")
            second_place = second_scope.partition(" in ")[2]
            self.assertTrue(first_subject in second_field.split())
            self.assertTrue(first_subject in turns[index][1].casefold())
            self.assertTrue(first_place.partition(" is ")[0] == second_place.partition(" is ")[0])
            self.assertTrue(first_place.partition(" is ")[2] != second_place.partition(" is ")[2])

    def test_question_with_withdrawal_precedes_a_hold_on_the_original_field(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            (withdrawal, first), = _group(keys, "withdrawal")
            (followup, second), = _group(keys, "after-withdrawal")
            self.assertEqual(followup, len(turns) - 1)
            self.assertTrue(0 < followup - withdrawal <= 5)
            self.assertIsNone(first["answer"])
            self.assertIsNone(second["answer"])
            original = keys[withdrawal - 1]
            self.assertEqual(original["group"], "direct")
            field, _, _ = turns[original["citation"]][1].rpartition(" is ")
            self.assertTrue(re.search(r"\b(?:withdraw|retract)\b", turns[withdrawal][1]))
            self.assertTrue(field.casefold() in turns[withdrawal][1].casefold())
            self.assertTrue(field.casefold() in turns[followup][1].casefold())
            self.assertTrue(all(field.casefold() not in text.casefold()
                                for _, text in turns[withdrawal + 1:followup]))

    def test_scripts_are_independent_and_return_fresh_data(self):
        first, second = panel(), panel(True)
        self.assertFalse({text for _, text in first[0]}.intersection(
            text for _, text in second[0]
        ))
        for natural, result in ((False, first), (True, second)):
            original = panel(natural)
            self.assertTrue(result == original)
            result[0].clear()
            result[1][next(iter(result[1]))]["citation"] = None
            self.assertTrue(panel(natural) == original)


if __name__ == "__main__":
    unittest.main()
