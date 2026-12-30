"""Structural checks for the sealed cases, without a reader."""

from collections import Counter
import re
import unittest

from role_holdout import cases


_FIELDS = {
    "outline colour": "visual", "border shape": "visual",
    "icon fill": "visual", "label colour": "visual",
    "label text": "wording", "warning phrase": "wording",
    "alert tone": "sound", "voice pitch": "sound",
    "slide direction": "motion", "entry motion": "motion",
    "latency limit": "measurement", "sample count": "measurement",
    "export command": "action", "approval step": "action",
}
_JOBS = {"capture", "retrieval", "interpretation", "correction"}
_FIELD = "|".join(map(re.escape, _FIELDS))
_HEAD = (rf"(?P<field>{_FIELD}) for (?P<name>[A-Z][a-zA-Z]*) in "
         r"(?P<place>[A-Z][a-zA-Z]*(?: [A-Z][a-zA-Z]*)?)")
_VALUE = r"(?:[A-Z][a-zA-Z]*(?: [A-Z][a-zA-Z]*)?|[0-9]+(?: [a-z]+)?)"
_REPORT = re.compile(rf"My {_HEAD} (?:is |changed from (?P<old>{_VALUE}) to )(?P<value>{_VALUE})\.")
_WITHDRAW = re.compile(rf"I withdraw my {_HEAD}\.")


def _ledger_key(match):
    return match["field"], match["name"], match["place"]


class HoldoutIntegrityTests(unittest.TestCase):
    def test_counts_jobs_and_all_fourteen_fields(self):
        panel = cases("evaluation")
        self.assertEqual(len(panel), 24)
        self.assertEqual(set(item["job"] for item in panel.values()), _JOBS)
        self.assertEqual(
            Counter((item["job"], item["target"] is not None) for item in panel.values()),
            Counter({(job, True): 4 for job in _JOBS} | {(job, False): 2 for job in _JOBS}),
        )
        fields = set()
        domains = set()
        for case_id, item in panel.items():
            with self.subTest(case=case_id):
                self.assertEqual(set(item), {"job", "lines", "question", "target", "domain"})
                self.assertIsInstance(item["lines"], list)
                self.assertIsInstance(item["question"], str)
                self.assertTrue(item["question"].strip())
                if item["target"] is None:
                    self.assertIsNone(item["domain"])
                    continue
                self.assertIs(type(item["target"]), int)
                self.assertLessEqual(1, item["target"])
                self.assertLessEqual(item["target"], len(item["lines"]))
                cited = _REPORT.fullmatch(item["lines"][item["target"] - 1])
                self.assertIsNotNone(cited)
                fields.add(cited["field"])
                domains.add(item["domain"])
                self.assertEqual(item["domain"], _FIELDS[cited["field"]])
        self.assertEqual(fields, set(_FIELDS))
        self.assertEqual(domains, set(_FIELDS.values()))

    def test_ledger_shapes_distinct_similar_names_and_explicit_target(self):
        panel = cases("evaluation")
        self.assertEqual(len({row["question"] for row in panel.values()}), 24)
        for case_id, item in panel.items():
            with self.subTest(case=case_id):
                lines = item["lines"]
                matches = [_REPORT.fullmatch(line) or _WITHDRAW.fullmatch(line) for line in lines]
                self.assertTrue(matches and all(matches))
                names = sorted({match["name"] for match in matches})
                self.assertEqual(len(names), 2)
                first, second = names
                self.assertEqual(len(first), len(second))
                self.assertEqual(sum(a != b for a, b in zip(first, second)), 1)
                for name in names:
                    self.assertIsNotNone(re.search(rf"\b{name}\b", item["question"]))
                if item["target"] is None:
                    continue
                cited = matches[item["target"] - 1]
                for part in _ledger_key(cited):
                    self.assertIn(part, item["question"])
                self.assertNotIn(cited["value"].split()[0].lower(), {
                    word.lower() for word in re.findall(r"[a-zA-Z0-9]+", item["question"])
                })
                if item["job"] == "correction":
                    self.assertTrue(cited["old"])
                    predecessors = [_REPORT.fullmatch(line) for line in lines[:item["target"] - 1]]
                    self.assertTrue(any(
                        earlier and _ledger_key(earlier) == _ledger_key(cited)
                        and earlier["value"] == cited["old"]
                        for earlier in predecessors
                    ))

    def test_only_evaluation_split_and_fresh_nested_data(self):
        first = cases("evaluation")
        second = cases("evaluation")
        self.assertEqual(first, second)
        item = next(iter(first.values()))
        item["lines"].clear()
        first.clear()
        self.assertEqual(cases("evaluation"), second)
        with self.assertRaises(KeyError):
            cases("calibration")
