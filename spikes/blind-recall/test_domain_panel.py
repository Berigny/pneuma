"""Validate the authored domain cases without loading trial code."""

from collections import Counter
from itertools import combinations
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from domain_panel import cases


_SPLITS = ("calibration", "evaluation")
_JOBS = ("capture", "interpretation", "correction", "retrieval")
_FIELDS = {
    "outline colour": "visual",
    "border shape": "visual",
    "icon fill": "visual",
    "label colour": "visual",
    "label text": "wording",
    "warning phrase": "wording",
    "alert tone": "sound",
    "voice pitch": "sound",
    "slide direction": "motion",
    "entry motion": "motion",
    "latency limit": "measurement",
    "sample count": "measurement",
    "export command": "action",
    "approval step": "action",
}
_WORD = r"[A-Z][a-z]*"
_VALUE = rf"(?:{_WORD}(?: {_WORD})?|[0-9]+ [a-z]+)"
_SCOPE = rf"(?P<field>{'|'.join(_FIELDS)}) for (?P<name>{_WORD}) in (?P<place>{_WORD}(?: {_WORD})?)"
_ASSERTION = re.compile(rf"My {_SCOPE} is (?P<value>{_VALUE})\.")
_CHANGE = re.compile(rf"My {_SCOPE} changed from (?P<old>{_VALUE}) to (?P<value>{_VALUE})\.")
_WITHDRAWAL = re.compile(rf"I withdraw my {_SCOPE}\.")


def _parse(line):
    for kind, pattern in (("assert", _ASSERTION), ("change", _CHANGE),
                          ("withdraw", _WITHDRAWAL)):
        match = pattern.fullmatch(line)
        if match:
            fields = match.groupdict()
            scope = fields["field"], fields["name"], fields["place"]
            return kind, scope, fields.get("value"), fields.get("old")
    raise ValueError("line outside the authored statement grammar")


def _mentions(fragment, text):
    return re.search(r"(?<!\w)" + re.escape(fragment) + r"(?!\w)", text, re.IGNORECASE)


class DomainPanelTests(unittest.TestCase):
    def test_mapping_order_and_exact_denominators(self):
        for split in _SPLITS:
            panel = cases(split)
            self.assertIs(type(panel), dict)
            self.assertEqual(len(panel), 32)
            self.assertEqual(list(panel), [f"{split}-{job}-{i:02d}"
                                           for job in _JOBS for i in range(1, 9)])
            for job in _JOBS:
                group = [case for case in panel.values() if case["job"] == job]
                with self.subTest(split=split, job=job):
                    self.assertEqual(len(group), 8)
                    self.assertEqual(sum(case["target"] is not None for case in group), 6)
                    self.assertEqual(sum(case["domain"] == "visual" for case in group), 2)
                    self.assertGreaterEqual(len({c["target"] for c in group
                                                 if c["target"] is not None}), 3)

    def test_split_names_places_and_questions_are_disjoint(self):
        names, places, questions = [], [], []
        for split in _SPLITS:
            panel = cases(split)
            scopes = [_parse(line)[1] for case in panel.values() for line in case["lines"]]
            names.append({name for _, name, _ in scopes})
            places.append({place for _, _, place in scopes})
            questions.append({case["question"] for case in panel.values()})
            self.assertEqual(len(questions[-1]), 32)
        self.assertFalse(names[0] & names[1])
        self.assertFalse(places[0] & places[1])
        self.assertFalse(questions[0] & questions[1])
        self.assertFalse(cases("calibration").keys() & cases("evaluation").keys())

    def test_grammar_replacements_and_live_source_line_targets(self):
        for split in _SPLITS:
            for slug, case in cases(split).items():
                with self.subTest(case=slug):
                    self.assertIs(type(case), dict)
                    self.assertEqual(set(case), {"job", "lines", "question", "target", "domain"})
                    lines, question = case["lines"], case["question"]
                    self.assertIs(type(lines), list)
                    self.assertTrue(2 <= len(lines) <= 5)
                    self.assertTrue(question.strip() == question and question.endswith((".", "?")))
                    self.assertFalse(re.search(r"\bvisual\b|\bline\s+[0-9]+\b", question, re.I))
                    statements = [_parse(line) for line in lines]
                    live = {}
                    for position, (kind, scope, value, old) in enumerate(statements, start=1):
                        if kind == "assert":
                            live.setdefault(scope, {})[value] = position
                        elif kind == "change":
                            self.assertTrue(set(live.get(scope, ())) == {old})
                            self.assertTrue(old != value)
                            live[scope] = {value: position}
                        else:
                            self.assertTrue(bool(live.pop(scope, None)))

                    target, domain = case["target"], case["domain"]
                    if target is None:
                        self.assertIsNone(domain)
                        continue
                    self.assertIs(type(target), int)
                    self.assertTrue(1 <= target <= len(lines))
                    kind, (field, name, place), value, _ = statements[target - 1]
                    self.assertEqual(domain, _FIELDS[field])
                    self.assertNotEqual(kind, "withdraw")
                    if case["job"] == "correction":
                        self.assertEqual(kind, "change")
                    if case["job"] in {"capture", "interpretation"}:
                        self.assertEqual(kind, "assert")
                    self.assertTrue(live[(field, name, place)] == {value: target})
                    self.assertTrue(_mentions(name, question) and _mentions(place, question))
                    self.assertFalse(_mentions(value, question))

    def test_split_coverage_and_real_competitors(self):
        for split in _SPLITS:
            panel = cases(split)
            positives = [case for case in panel.values() if case["target"] is not None]
            fields = {_parse(c["lines"][c["target"] - 1])[1][0] for c in positives}
            self.assertEqual(fields, _FIELDS.keys())
            self.assertEqual({c["domain"] for c in positives}, set(_FIELDS.values()))
            for job in _JOBS:
                scoped = [c for c in positives if c["job"] == job]
                with self.subTest(split=split, job=job):
                    pairs = [pair for case in scoped for pair in combinations(
                        [_parse(line)[1] for line in case["lines"]], 2
                    )]
                    self.assertTrue(any(a[1] == b[1] and a != b for a, b in pairs))
                    self.assertTrue(any(a[1] != b[1] and _FIELDS[a[0]] == _FIELDS[b[0]]
                                        for a, b in pairs))
                    self.assertTrue(any(
                        c["domain"] != "visual" and any(_FIELDS[_parse(line)[1][0]] == "visual"
                                                       for line in c["lines"])
                        for c in scoped
                    ))

    def test_holds_have_adverse_evidence_and_corrections_can_compete(self):
        for split in _SPLITS:
            panel = cases(split)
            holds = [c for c in panel.values() if c["target"] is None]
            withheld_events = [[_parse(line) for line in c["lines"]] for c in holds]
            self.assertTrue(any(kind == "withdraw" for rows in withheld_events
                                for kind, _, _, _ in rows))
            self.assertTrue(any(
                a[0] == b[0] == "assert" and a[1] == b[1] and a[2] != b[2]
                for rows in withheld_events for a, b in combinations(rows, 2)
            ))
            self.assertTrue(any(
                a[1][:2] == b[1][:2] and a[1][2] != b[1][2]
                for rows in withheld_events for a, b in combinations(rows, 2)
            ))
            observed = [
                [i for i, line in enumerate(c["lines"], start=1) if _CHANGE.fullmatch(line)]
                for c in panel.values() if c["job"] == "correction" and c["target"] is not None
            ]
            self.assertEqual(sum(len(positions) > 1 for positions in observed), 2)
            scoped_holds = [c for c in holds if c["job"] == "correction"]
            self.assertTrue(all(any(_CHANGE.fullmatch(line) for line in c["lines"])
                                for c in scoped_holds))

    def test_cases_are_fresh_copies(self):
        for split in _SPLITS:
            first = cases(split)
            original = cases(split)
            self.assertTrue(first == original)
            entry = first[next(iter(first))]
            entry["lines"].clear()
            entry["domain"] = None
            first.clear()
            self.assertTrue(cases(split) == original)


if __name__ == "__main__":
    unittest.main()
