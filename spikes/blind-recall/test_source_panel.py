"""Validate the source panel without importing the reader or inference code."""

from collections import Counter, defaultdict
import re
import unittest

from source_panel import cases


_SPLITS = ("calibration", "evaluation")
_JOBS = ("capture", "interpretation", "correction", "retrieval")
_FIELDS = {
    "outline colour": "visual", "border shape": "visual",
    "icon fill": "visual", "label colour": "visual",
    "label text": "wording", "warning phrase": "wording",
    "alert tone": "sound", "voice pitch": "sound",
    "slide direction": "motion", "entry motion": "motion",
    "latency limit": "measurement", "sample count": "measurement",
    "export command": "action", "approval step": "action",
}
_NAME = r"[A-Z][a-z]+"
_PLACE = rf"{_NAME}(?: {_NAME})?"
_VALUE = rf"(?:{_NAME}(?: {_NAME})?|[0-9]+ [a-z]+)"
_TOPIC = rf"(?P<field>{'|'.join(_FIELDS)}) for (?P<name>{_NAME}) in (?P<place>{_PLACE})"
_ASSERTION = re.compile(rf"My {_TOPIC} (?:is |changed from (?P<old>{_VALUE}) to )(?P<value>{_VALUE})\.")
_WITHDRAWAL = re.compile(rf"I withdraw my {_TOPIC}\.")


def _topic(report):
    return report["field"], report["name"], report["place"]


class SourcePanel(unittest.TestCase):
    def reports(self, lines):
        for line in lines:
            match = _ASSERTION.fullmatch(line) or _WITHDRAWAL.fullmatch(line)
            self.assertIsNotNone(match)
            yield match.groupdict()

    def test_shape_balance_and_blind_questions(self):
        for split in _SPLITS:
            panel = cases(split)
            self.assertIs(type(panel), dict)
            self.assertEqual(len(panel), 32)
            counted = Counter()
            for slug, case in panel.items():
                with self.subTest(split=split, slug=slug):
                    self.assertRegex(slug, r"\A[a-z0-9]+(?:-[a-z0-9]+)*\Z")
                    self.assertIs(type(case), dict)
                    self.assertEqual(set(case), {"job", "lines", "question", "target", "domain"})
                    self.assertIn(case["job"], _JOBS)
                    self.assertIs(type(case["lines"]), list)
                    self.assertIn(len(case["lines"]), range(1, 6))
                    self.assertEqual(len(set(case["lines"])), len(case["lines"]))
                    self.assertIs(type(case["question"]), str)
                    self.assertTrue(case["question"].strip())
                    self.assertNotRegex(case["question"], r"[\r\n]|\b(?:line|source) [0-9]+\b")
                    target = case["target"]
                    if target is None:
                        self.assertIsNone(case["domain"])
                    else:
                        self.assertIs(type(target), int)
                        self.assertIn(target, range(1, len(case["lines"]) + 1))
                        self.assertIn(case["domain"], _FIELDS.values())
                    counted[case["job"], target is None] += 1
            for job in _JOBS:
                self.assertEqual(counted[job, False], 6)
                self.assertEqual(counted[job, True], 2)

    def test_predecessors_withdrawals_and_current_keys(self):
        for split in _SPLITS:
            withdrawals = conflicts = 0
            for slug, case in cases(split).items():
                with self.subTest(split=split, slug=slug):
                    reports = list(self.reports(case["lines"]))
                    values = defaultdict(set)
                    for report in reports:
                        topic = _topic(report)
                        value, old = report.get("value"), report.get("old")
                        if value is None:
                            self.assertIsNone(case["target"])
                            self.assertEqual(len(values[topic]), 1)
                            del values[topic]
                            withdrawals += 1
                        elif old is not None:
                            self.assertEqual(values[topic], {old})
                            self.assertNotEqual(old, value)
                            values[topic] = {value}
                        else:
                            values[topic].add(value)

                    target = case["target"]
                    if target is None:
                        conflicts += any(len(current) > 1 for current in values.values())
                        continue
                    report = reports[target - 1]
                    self.assertEqual(case["domain"], _FIELDS[report["field"]])
                    self.assertEqual(values[_topic(report)], {report["value"]})
                    if case["job"] == "correction":
                        self.assertIsNotNone(report["old"])
            self.assertGreaterEqual(withdrawals, 2)
            self.assertGreaterEqual(conflicts, 1)

    def test_every_positive_has_both_kinds_of_distractor(self):
        for split in _SPLITS:
            for slug, case in cases(split).items():
                if case["target"] is None:
                    continue
                with self.subTest(split=split, slug=slug):
                    reports = list(self.reports(case["lines"]))
                    field, name, place = _topic(reports[case["target"] - 1])
                    topics = {_topic(report) for report in reports}
                    self.assertTrue(any(f == field and n != name and p == place for f, n, p in topics))
                    self.assertTrue(any(n == name and (f, p) != (field, place) for f, n, p in topics))

    def test_disjoint_splits(self):
        coverage = {}
        for split in _SPLITS:
            panel = cases(split)
            reports = [row for case in panel.values() for row in self.reports(case["lines"])]
            coverage[split] = (
                set(panel), {row["name"] for row in reports}, {row["place"] for row in reports},
                {case["question"] for case in panel.values()},
            )
        for left, right in zip(coverage["calibration"], coverage["evaluation"], strict=True):
            self.assertTrue(left.isdisjoint(right))

    def test_domain_coverage_and_source_position_variety(self):
        for split in _SPLITS:
            panel = cases(split)
            self.assertEqual({case["domain"] for case in panel.values() if case["domain"]},
                             set(_FIELDS.values()))
            for job in _JOBS:
                selected = [case for case in panel.values() if case["job"] == job and case["target"]]
                self.assertEqual(sum(case["domain"] == "visual" for case in selected), 3)
                self.assertGreaterEqual(len({case["target"] for case in selected}), 3)
            self.assertEqual({case["target"] for case in panel.values() if case["target"]},
                             set(range(1, 6)))

    def test_calls_preserve_order_and_return_independent_data(self):
        for split in _SPLITS:
            first, second = cases(split), cases(split)
            self.assertEqual(list(first.items()), list(second.items()))
            slug = next(iter(first))
            first[slug]["lines"].clear()
            first[slug]["question"] = ""
            first.pop(slug)
            self.assertEqual(list(second.items()), list(cases(split).items()))
        with self.assertRaises(KeyError):
            cases("unknown")


if __name__ == "__main__":
    unittest.main()
