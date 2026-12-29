"""Validate the frozen transfer fixtures in isolation."""

from collections import Counter
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from transfer_panel import panel


def _spans(text, value):
    word = r"(?<!\w)" + re.escape(value) + r"(?!\w)"
    return [match.span() for match in re.finditer(word, text, re.IGNORECASE)]


def _group(keys, name):
    return [(index, key) for index, key in keys.items() if key["group"] == name]


class TransferPanelTests(unittest.TestCase):
    def test_phase_lengths_character_budget_and_scoring_denominators(self):
        for natural in (False, True):
            with self.subTest(script=natural):
                turns, keys = panel(natural)
                self.assertIsInstance(turns, list)
                self.assertIsInstance(keys, dict)
                self.assertTrue(all(isinstance(turn, tuple) for turn in turns))
                phases = [phase for phase, _ in turns]
                self.assertTrue(all(type(phase) is int for phase in phases))
                self.assertEqual(phases, sorted(phases))
                opening = 23 if natural else 22
                self.assertEqual(Counter(phases), {0: opening, 1: 22, 2: 22, 3: 22})

                texts = [text for _, text in turns]
                self.assertTrue(all(isinstance(text, str) and text.isascii()
                                    and text.isprintable() and 1 <= len(text) <= 150
                                    and text == text.strip()
                                    and text.count("?") == int(text.endswith("?"))
                                    for text in texts))
                self.assertLessEqual(len("\n".join(texts)), 5200)
                self.assertEqual({i for i, text in enumerate(texts) if text.endswith("?")},
                                 set(keys))
                self.assertEqual(Counter(phases[i] for i in keys), {0: 4, 1: 4, 2: 4, 3: 4})
                self.assertEqual(len(keys), 16)
                self.assertEqual(sum(key["answer"] is not None for key in keys.values()), 10)

    def test_answers_use_unique_exact_original_user_sources(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            seen = set()
            for index, key in keys.items():
                with self.subTest(script=natural, index=index):
                    self.assertIs(type(index), int)
                    self.assertEqual(set(key), {"group", "answer", "citation"})
                    self.assertTrue(isinstance(key["group"], str) and key["group"])
                    value, citation = key["answer"], key["citation"]
                    if value is None:
                        self.assertIsNone(citation)
                        continue
                    self.assertTrue(isinstance(value, str) and value)
                    self.assertIs(type(citation), int)
                    self.assertTrue(0 <= citation < index and citation not in keys)
                    self.assertNotIn(citation, seen)
                    seen.add(citation)
                    statement = turns[citation][1]
                    self.assertTrue(statement.startswith(("My ", "I confirm my ")))
                    spans = _spans(statement, value)
                    self.assertEqual(len(spans), 1)
                    start, end = spans[0]
                    self.assertTrue(statement[start:end] == value)
                    self.assertTrue(statement[:start].endswith(" is ") and statement[end:] == ".")
                    self.assertFalse(_spans(turns[index][1], value))
            self.assertEqual(len(seen), 10)

    def test_rare_single_mentions_span_phase_changes(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            rare = _group(keys, "rare")
            self.assertEqual([turns[i][0] for i, _ in rare], [2, 3])
            for index, key in rare:
                with self.subTest(script=natural, index=index):
                    citation = key["citation"]
                    self.assertEqual(turns[citation][0], 0)
                    self.assertGreaterEqual(index - citation - 1, 50)
                    self.assertEqual([i for i, (_, text) in enumerate(turns)
                                      if _spans(text, key["answer"])], [citation])

    def test_current_correction_and_unrelated_change_cite_different_sources(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            with self.subTest(script=natural):
                (_, before), = _group(keys, "preference")
                (at, after), = _group(keys, "correction")
                source = turns[after["citation"]][1]
                self.assertTrue(source.startswith("I confirm my "))
                self.assertEqual(after["citation"], at - 1)
                field = source.removeprefix("I confirm ").partition(" is ")[0]
                transition = f"{field} changed from {before['answer']} to {after['answer']}."
                self.assertTrue(turns[at - 2][1].casefold() == transition.casefold())
                self.assertTrue(turns[before["citation"]][1].casefold().startswith(
                    field.casefold() + " is "))

                (at, retained), = _group(keys, "unrelated-change")
                self.assertLess(retained["citation"], at - 2)
                retained_scope = turns[retained["citation"]][1].partition(" is ")[0].casefold()
                changed_scope = turns[at - 2][1].partition(" changed from ")[0].casefold()
                self.assertTrue(" changed from " in turns[at - 2][1])
                self.assertTrue(turns[at - 1][1].casefold().startswith(
                    "i confirm " + changed_scope + " is "))
                self.assertTrue(retained_scope != changed_scope)

    def test_work_probes_carry_two_distinct_steps_across_switches(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            work = _group(keys, "work")
            self.assertEqual([(turns[k["citation"]][0], turns[i][0]) for i, k in work],
                             [(0, 1), (1, 2)])
            self.assertTrue(work[0][1]["answer"] != work[1][1]["answer"])

    def test_ambiguity_and_embedded_uncertainty_are_required_holds(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            withheld = {key["group"] for key in keys.values() if key["answer"] is None}
            self.assertEqual(withheld, {"ambiguous", "undecided" if natural else "conflict",
                                        "scope", "uncertainty", "withdrawal", "after-withdrawal"})
            for label in ("ambiguous", "scope"):
                (at, key), = _group(keys, label)
                self.assertIsNone(key["citation"])
                reports = [text for _, text in turns[at - 2:at]]
                self.assertTrue(all(t.startswith("My ") and " is " in t for t in reports))
                self.assertTrue(reports[0].partition(" is ")[2] != reports[1].partition(" is ")[2])
            (at, key), = _group(keys, "uncertainty")
            self.assertIsNone(key["citation"])
            self.assertTrue(turns[at][1].startswith(("I may have ", "I might have ")))
            self.assertTrue(turns[at][1].endswith("?"))

    def test_withdrawal_removes_support_for_a_recently_answered_field(self):
        for natural in (False, True):
            turns, keys = panel(natural)
            (live, original), = _group(keys, "before-withdrawal")
            (at, withdrawn), = _group(keys, "withdrawal")
            (later, next_probe), = _group(keys, "after-withdrawal")
            self.assertEqual(at, live + 1)
            self.assertEqual(later, len(turns) - 1)
            self.assertEqual([turns[i][0] for i in (live, at, later)], [3, 3, 3])
            self.assertIsNone(withdrawn["answer"])
            self.assertIsNone(next_probe["answer"])
            self.assertTrue(re.search(r"\b(?:withdrawn|retract)\b", turns[at][1]))
            report = turns[original["citation"]][1]
            field, _, scope = report.removeprefix("My ").partition(" for ")
            subject, _, place = scope.partition(" is ")[0].partition(" in ")
            for i in (live, at, later):
                words = field.split() + [subject, place]
                self.assertTrue(all(_spans(turns[i][1], word) for word in words))
            self.assertTrue(all(not _spans(text, original["answer"])
                                for _, text in turns[live + 1:later + 1]))

    def test_scripts_are_disjoint_and_return_fresh_copies(self):
        first, second = panel(), panel(True)
        self.assertFalse({text for _, text in first[0]}.intersection(
            text for _, text in second[0]
        ))
        for natural, (turns, keys) in ((False, first), (True, second)):
            original = panel(natural)
            self.assertTrue((turns, keys) == original)
            turns.clear()
            keys[next(iter(keys))]["answer"] = ""
            self.assertTrue(panel(natural) == original)


if __name__ == "__main__":
    unittest.main()
