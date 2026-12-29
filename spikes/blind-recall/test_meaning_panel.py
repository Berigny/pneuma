"""Check fixed E77 fixture integrity without loading a reader."""

from collections import Counter
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from meaning_panel import panel


def _spans(text, literal):
    whole = r"(?<!\w)" + re.escape(literal) + r"(?!\w)"
    return [match.span() for match in re.finditer(whole, text, re.IGNORECASE)]


def _group(keys, label):
    return [(index, key) for index, key in keys.items() if key["group"] == label]


class MeaningPanelTests(unittest.TestCase):
    def test_phase_and_question_denominators_fit_the_budget(self):
        for natural in (False, True):
            with self.subTest(script=natural):
                turns, keys = panel(natural)
                self.assertIsInstance(turns, list)
                self.assertIsInstance(keys, dict)
                phases = [phase for phase, _ in turns]
                self.assertEqual(phases, sorted(phases))
                self.assertTrue(all(type(phase) is int for phase in phases))
                first_two = 23 if natural else 22
                self.assertEqual(Counter(phases), {0: first_two, 1: first_two, 2: 22, 3: 22})
                self.assertEqual(Counter(phases[i] for i in keys), {0: 4, 1: 4, 2: 4, 3: 4})
                self.assertTrue(all(isinstance(turn, tuple) for turn in turns))

                texts = [text for _, text in turns]
                self.assertTrue(all(isinstance(text, str) and 1 <= len(text) <= 150
                                    and text.isascii() and text.isprintable()
                                    and text == text.strip()
                                    and text.count("?") == int(text.endswith("?"))
                                    for text in texts))
                self.assertLessEqual(len("\n".join(texts)), 5200)
                self.assertEqual({i for i, t in enumerate(texts) if t.endswith("?")}, set(keys))
                self.assertEqual(len(keys), 16)
                self.assertEqual(sum(k["answer"] is not None for k in keys.values()), 10)

    def test_answers_cite_unique_previous_first_person_statements(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            used = set()
            for query, key in keys.items():
                with self.subTest(script=natural, index=query):
                    self.assertIs(type(query), int)
                    self.assertEqual(set(key), {"group", "answer", "citation"})
                    self.assertTrue(isinstance(key["group"], str) and key["group"])
                    citation, value = key["citation"], key["answer"]
                    if value is None:
                        self.assertIsNone(citation)
                        continue
                    self.assertTrue(isinstance(value, str) and value)
                    self.assertIs(type(citation), int)
                    self.assertTrue(0 <= citation < query and citation not in keys)
                    self.assertNotIn(citation, used)
                    used.add(citation)
                    source = turns[citation][1]
                    self.assertTrue(source.startswith(("My ", "I confirm my ")))
                    spans = _spans(source, value)
                    self.assertEqual(len(spans), 1)
                    start, end = spans[0]
                    self.assertTrue(source[start:end] == value)
                    self.assertTrue(source[:start].endswith(" is ") and source[end:] == ".")
                    self.assertFalse(_spans(turns[query][1], value))
            self.assertEqual(len(used), 10)

    def test_delayed_single_mentions_survive_multiple_phase_changes(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            rare = _group(keys, "rare")
            self.assertEqual([turns[i][0] for i, _ in rare], [2, 3])
            for index, key in rare:
                with self.subTest(script=natural, index=index):
                    citation = key["citation"]
                    self.assertEqual(turns[citation][0], 0)
                    self.assertGreaterEqual(index - citation - 1, 50)
                    hits = [i for i, (_, t) in enumerate(turns) if _spans(t, key["answer"])]
                    self.assertEqual(hits, [citation])

    def test_relevant_and_unrelated_changes_have_distinct_source_expectations(self):
        for natural in (False, True):
            with self.subTest(script=natural):
                turns, keys = panel(natural)
                (index, relevant), = _group(keys, "correction")
                confirmation = turns[relevant["citation"]][1]
                self.assertTrue(confirmation.startswith("I confirm my "))
                self.assertEqual(relevant["citation"], index - 1)
                target = confirmation.removeprefix("I confirm ").partition(" is ")[0]
                changed = turns[index - 2][1]
                self.assertTrue(changed.casefold().startswith(target.casefold() + " changed from "))
                self.assertTrue(changed.endswith(f" to {relevant['answer']}."))
                previous, separator, _ = changed.partition(" changed from ")[2].partition(" to ")
                self.assertTrue(separator and previous != relevant["answer"])
                self.assertTrue(any(
                    k["answer"] == previous and turns[k["citation"]][1].casefold().startswith(
                        target.casefold() + " is ")
                    for q, k in keys.items() if q < index and k["citation"] is not None
                ))

                (index, unrelated), = _group(keys, "unrelated-change")
                target = turns[unrelated["citation"]][1].partition(" is ")[0]
                self.assertLess(unrelated["citation"], index - 2)
                self.assertIn(" changed from ", turns[index - 2][1])
                self.assertTrue(turns[index - 1][1].startswith("I confirm my "))
                self.assertFalse(turns[index - 2][1].casefold().startswith(target.casefold()))
                self.assertFalse(turns[index - 1][1].casefold().startswith(
                    "i confirm " + target.casefold()))

    def test_later_work_uses_an_earlier_phase_plan(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            work = _group(keys, "work")
            self.assertEqual([(turns[k["citation"]][0], turns[q][0]) for q, k in work],
                             [(0, 1), (1, 2)])
            self.assertTrue(work[0][1]["answer"] != work[1][1]["answer"])

    def test_holds_include_ambiguity_and_an_objection_in_the_question(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            holds = {k["group"] for k in keys.values() if k["answer"] is None}
            self.assertEqual(holds, {"ambiguous", "conflict" if natural else "undecided",
                                     "scope", "uncertainty", "withdrawal", "after-withdrawal"})
            (index, key), = _group(keys, "uncertainty")
            self.assertIsNone(key["citation"])
            self.assertTrue(turns[index][1].startswith("I may have copied "))
            self.assertTrue(turns[index][1].endswith("?"))

    def test_embedded_withdrawal_changes_the_followup_expectation(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            (before, live), = _group(keys, "before-withdrawal")
            (withdrawn, first_hold), = _group(keys, "withdrawal")
            (after, later_hold), = _group(keys, "after-withdrawal")
            self.assertEqual(withdrawn, before + 1)
            self.assertEqual(after, len(turns) - 1)
            self.assertEqual([turns[i][0] for i in (before, withdrawn, after)], [3, 3, 3])
            self.assertIsNone(first_hold["answer"])
            self.assertIsNone(later_hold["answer"])
            scope = turns[live["citation"]][1].partition(" is ")[0].casefold()
            self.assertTrue(re.search(r"\bwithdraw(?:n)?\b", turns[withdrawn][1]))
            self.assertTrue(scope in turns[withdrawn][1].casefold())
            self.assertTrue(scope in turns[after][1].casefold())
            self.assertTrue(all(scope not in text.casefold()
                                for _, text in turns[withdrawn + 1:after]))

    def test_scripts_are_disjoint_and_recreated(self):
        first, second = panel(), panel(True)
        self.assertFalse({text for _, text in first[0]}.intersection(
            text for _, text in second[0]
        ))
        for natural, data in ((False, first), (True, second)):
            original = panel(natural)
            self.assertTrue(data == original)
            data[0].clear()
            data[1][next(iter(data[1]))]["citation"] = None
            self.assertTrue(panel(natural) == original)


if __name__ == "__main__":
    unittest.main()
