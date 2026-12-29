"""Check the independent challenge fixture using only its public data."""

from collections import Counter, defaultdict
import re
import unittest

from role_challenge import cases


_FIELDS = {
    "outline colour": "visual", "border shape": "visual",
    "icon fill": "visual", "label colour": "visual",
    "label text": "wording", "warning phrase": "wording",
    "alert tone": "sound", "voice pitch": "sound",
    "slide direction": "motion", "entry motion": "motion",
    "latency limit": "measurement", "sample count": "measurement",
    "export command": "action", "approval step": "action",
}
_JOBS = ("capture", "interpretation", "correction", "retrieval")
_NAME = r"[A-Z][a-zA-Z]*"
_VALUE = rf"(?:{_NAME}(?: {_NAME})?|[0-9]+(?: [a-z]+)?)"
_TOPIC = rf"(?P<field>{'|'.join(_FIELDS)}) for (?P<name>{_NAME}) in (?P<place>{_NAME}(?: {_NAME})?)"
_REPORT = re.compile(rf"My {_TOPIC} (?:is |changed from (?P<old>{_VALUE}) to )(?P<value>{_VALUE})\.")
_WITHDRAWAL = re.compile(rf"I withdraw my {_TOPIC}\.")


def _topic(report):
    return report["field"], report["name"], report["place"]


class RoleChallenge(unittest.TestCase):
    def reports(self, case):
        for line in case["lines"]:
            match = _REPORT.fullmatch(line) or _WITHDRAWAL.fullmatch(line)
            self.assertIsNotNone(match)
            yield match.groupdict()

    def test_schema_balance_and_domain_coverage(self):
        panel = cases("evaluation")
        self.assertIs(type(panel), dict)
        self.assertEqual(len(panel), 24)
        counts = Counter()
        domains = set()
        positions = set()
        for slug, case in panel.items():
            with self.subTest(slug=slug):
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
                reports = list(self.reports(case))
                target = case["target"]
                counts[case["job"], target is None] += 1
                if target is None:
                    self.assertIsNone(case["domain"])
                else:
                    self.assertIs(type(target), int)
                    self.assertIn(target, range(1, len(reports) + 1))
                    self.assertEqual(case["domain"], _FIELDS[reports[target - 1]["field"]])
                    domains.add(case["domain"])
                    positions.add(target)
        for job in _JOBS:
            self.assertEqual((counts[job, False], counts[job, True]), (4, 2))
        self.assertEqual(domains, set(_FIELDS.values()))
        self.assertEqual(positions, set(range(1, 6)))

    def test_positive_keys_are_live_and_corrections_have_predecessors(self):
        adverse = Counter()
        for slug, case in cases("evaluation").items():
            with self.subTest(slug=slug):
                reports = list(self.reports(case))
                live = defaultdict(dict)
                target = case["target"]
                invalid = set()
                for index, report in enumerate(reports, 1):
                    topic = _topic(report)
                    value, old = report.get("value"), report.get("old")
                    if value is None:
                        self.assertIsNone(target)
                        self.assertEqual(len(live[topic]), 1)
                        del live[topic]
                        adverse["withdrawal"] += 1
                    elif old is not None:
                        if set(live[topic]) != {old} or value == old:
                            self.assertIsNone(target)
                            invalid.add(topic)
                            adverse["unwitnessed transition"] += 1
                        else:
                            live[topic] = {value: index}
                    else:
                        live[topic][value] = index
                if target is None:
                    adverse["conflict"] += any(len(values) > 1 for values in live.values())
                    continue
                selected = reports[target - 1]
                self.assertNotIn(_topic(selected), invalid)
                self.assertEqual(live[_topic(selected)], {selected["value"]: target})
                if case["job"] == "correction":
                    self.assertIsNotNone(selected["old"])
        self.assertEqual(adverse, {"withdrawal": 1, "unwitnessed transition": 1, "conflict": 2})

    def test_positive_questions_name_both_roles_in_varying_order(self):
        order = Counter()
        for slug, case in cases("evaluation").items():
            if case["target"] is None:
                continue
            with self.subTest(slug=slug):
                reports = list(self.reports(case))
                field, name, place = _topic(reports[case["target"] - 1])
                question = case["question"]
                topic = re.search(rf"\b{re.escape(name)}\b", question)
                self.assertIsNotNone(topic)
                competitors = {
                    other["name"] for other in reports
                    if other["name"] != name and (other["field"], other["place"]) == (field, place)
                }
                references = [re.search(rf"\b{re.escape(other)}\b", question) for other in competitors]
                offsets = [match.start() for match in references if match]
                self.assertTrue(offsets)
                self.assertTrue(any(
                    other["name"] == name and (other["field"], other["place"]) != (field, place)
                    for other in reports
                ))
                order[case["job"], topic.start() < min(offsets)] += 1
        for job in _JOBS:
            self.assertGreater(order[job, True], 0)
            self.assertGreater(order[job, False], 0)
        self.assertEqual(sum(order[job, True] for job in _JOBS), 8)

    def test_repeated_calls_keep_order_and_isolate_mutable_values(self):
        first, second = cases("evaluation"), cases("evaluation")
        self.assertEqual(list(first.items()), list(second.items()))
        slug = next(iter(first))
        first[slug]["lines"].clear()
        del first[slug]
        self.assertEqual(list(second.items()), list(cases("evaluation").items()))
        with self.assertRaises(KeyError):
            cases("calibration")


if __name__ == "__main__":
    unittest.main()
