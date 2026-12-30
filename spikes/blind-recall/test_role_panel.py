"""Validate the frozen synthetic inputs and the authored line keys."""

from collections import Counter
import hashlib
import json
import re
import unittest

from role_panel import cases


_SPLITS = ("calibration", "evaluation")
_JOBS = ("capture", "interpretation", "correction", "retrieval")
_FIELDS = {
    "outline colour": "visual", "border shape": "visual", "icon fill": "visual",
    "label colour": "visual", "label text": "wording", "warning phrase": "wording",
    "alert tone": "sound", "voice pitch": "sound", "slide direction": "motion",
    "entry motion": "motion", "latency limit": "measurement", "sample count": "measurement",
    "export command": "action", "approval step": "action",
}
_WORD = r"[A-Z][a-z]+"
_PLACE = rf"{_WORD}(?: {_WORD})?"
_VALUE = rf"(?:{_PLACE}|[0-9]+ (?:ms|mm|samples))"
_FIELD = "|".join(map(re.escape, _FIELDS))
_SLOT = rf"(?P<field>{_FIELD}) for (?P<name>{_WORD}) in (?P<place>{_PLACE})"
_ASSERTION = re.compile(
    rf"My {_SLOT} (?:is (?P<value>{_VALUE})|changed from "
    rf"(?P<old>{_VALUE}) to (?P<new>{_VALUE}))\."
)
_LIFECYCLE = re.compile(rf"I (?P<event>withdrew|planned to change) my {_SLOT}\.")
_SOURCE_NUMBER = re.compile(
    r"\b(?:line|source|statement|record)\s+(?:[0-9]+|one|two|three|four|five)\b"
    r"|\b(?:first|second|third|fourth|fifth|last)\s+(?:line|source|statement|record)\b",
    re.I,
)

_DIGESTS = {
    "calibration": "2302d80892b2e0a3cbda6f9b28c32157b0e9b8101d06641fa61f850b73bce0b4",
    "evaluation": "eee4e5cc19654c5d8d35f55af91de8af1b67190ec06fadc13186b8fc79685745",
}

# Scope and relation named by each positive question, in panel order.
# This is separate from the numbered source key and contains no answer value.
_TARGET_SLOTS = {
    "calibration": (
        ("outline colour", "Meral", "Garnet Annex"),
        ("label text", "Ivara", "Orchid Bay"),
        ("alert tone", "Veslin", "Sable Yard"),
        ("entry motion", "Kelmo", "Pine Loft"),
        ("latency limit", "Zarin", "Rivet Court"),
        ("icon fill", "Norvi", "Quartz Lab"),
        ("warning phrase", "Dovik", "Kite Hall"),
        ("voice pitch", "Joril", "Cinder Room"),
        ("sample count", "Meral", "Garnet Annex"),
        ("approval step", "Tovan", "Orchid Bay"),
        ("label colour", "Dovik", "Garnet Annex"),
        ("warning phrase", "Ivara", "Orchid Bay"),
        ("alert tone", "Veslin", "Sable Yard"),
        ("slide direction", "Kelmo", "Pine Loft"),
        ("export command", "Zarin", "Rivet Court"),
        ("border shape", "Rulon", "Quartz Lab"),
        ("label text", "Joril", "Cinder Room"),
        ("voice pitch", "Dovik", "Kite Hall"),
        ("slide direction", "Ivara", "Orchid Bay"),
        ("approval step", "Norvi", "Quartz Lab"),
    ),
    "evaluation": (
        ("border shape", "Vardun", "Bronze Stage"),
        ("warning phrase", "Brinok", "Flint Cabin"),
        ("voice pitch", "Quenil", "Reed Alcove"),
        ("slide direction", "Selven", "Maple Pier"),
        ("export command", "Ostrel", "Cedar Studio"),
        ("outline colour", "Fadrel", "Aster Gallery"),
        ("label text", "Lunvek", "Ivory Shed"),
        ("alert tone", "Quenil", "Reed Alcove"),
        ("entry motion", "Drelik", "Dune Landing"),
        ("latency limit", "Belnor", "Aster Gallery"),
        ("icon fill", "Brinok", "Flint Cabin"),
        ("label text", "Lunvek", "Ivory Shed"),
        ("voice pitch", "Quenil", "Reed Alcove"),
        ("entry motion", "Drelik", "Dune Landing"),
        ("sample count", "Farvul", "Dune Landing"),
        ("label colour", "Ostrel", "Cedar Studio"),
        ("warning phrase", "Farvul", "Dune Landing"),
        ("alert tone", "Selven", "Maple Pier"),
        ("latency limit", "Vardun", "Bronze Stage"),
        ("approval step", "Belnor", "Aster Gallery"),
    ),
}


def _parse(line):
    match = _ASSERTION.fullmatch(line)
    if match is not None:
        slot = tuple(match[key] for key in ("field", "name", "place"))
        if match["old"] is None:
            return "assert", slot, match["value"], None
        return "change", slot, match["new"], match["old"]
    match = _LIFECYCLE.fullmatch(line)
    if match is None:
        raise ValueError("line is outside the fixture grammar")
    return match["event"], tuple(match[key] for key in ("field", "name", "place")), None, None


def _mentions(phrase, question):
    return re.search(r"(?<!\w)" + re.escape(phrase) + r"(?!\w)", question, re.I) is not None


def _settings(panel):
    slots = {_parse(line)[1] for row in panel.values() for line in row["lines"]}
    return {slot[1] for slot in slots}, {slot[2] for slot in slots}


class RolePanelTests(unittest.TestCase):
    def active(self, lines):
        """Check chronology for one fixture without interpreting the question."""
        active = {}
        for index, line in enumerate(lines, 1):
            mode, slot, value, old = _parse(line)
            if mode == "assert":
                active.setdefault(slot, {})[value] = index
            elif mode == "change":
                self.assertEqual(set(active.get(slot, {})), {old})
                self.assertNotEqual(value, old)
                active[slot] = {value: index}
            else:
                self.assertTrue(active.get(slot))
                if mode == "withdrew":
                    del active[slot]
        return active

    def test_order_shape_and_balanced_counts(self):
        placement = set()
        for split in _SPLITS:
            panel = cases(split)
            self.assertIs(type(panel), dict)
            self.assertEqual(list(panel), [f"{split}-{index:02}" for index in range(1, 33)])
            jobs = Counter()
            positives = Counter()
            domains = set()
            for slug, row in panel.items():
                with self.subTest(case=slug):
                    self.assertIs(type(row), dict)
                    self.assertEqual(set(row), {"job", "lines", "question", "target", "domain"})
                    self.assertIn(row["job"], _JOBS)
                    self.assertIs(type(row["lines"]), list)
                    self.assertIn(len(row["lines"]), range(1, 6))
                    self.assertTrue(all(type(line) is str for line in row["lines"]))
                    self.assertEqual(len(row["lines"]), len(set(row["lines"])))
                    question = row["question"]
                    self.assertIs(type(question), str)
                    self.assertEqual(question, question.strip())
                    self.assertTrue(question.endswith((".", "?")))
                    self.assertIsNone(_SOURCE_NUMBER.search(question))
                    jobs[row["job"]] += 1
                    if row["target"] is None:
                        self.assertIsNone(row["domain"])
                    else:
                        self.assertIs(type(row["target"]), int)
                        self.assertIn(row["target"], range(1, len(row["lines"]) + 1))
                        domains.add(row["domain"])
                        positives[row["job"]] += 1
            self.assertEqual(jobs, dict.fromkeys(_JOBS, 8))
            self.assertEqual(positives, dict.fromkeys(_JOBS, 5))
            self.assertEqual(domains, set(_FIELDS.values()))
            for job in _JOBS:
                placement.add(tuple(row["target"] is None for row in panel.values()
                                    if row["job"] == job))
        self.assertEqual(len(placement), 8)

    def test_evidence_grammar_and_observed_replacement_order(self):
        for split in _SPLITS:
            panel = cases(split)
            replacements = 0
            for slug, row in panel.items():
                with self.subTest(case=slug):
                    self.active(row["lines"])
                    modes = [_parse(line)[0] for line in row["lines"]]
                    if row["target"] is not None:
                        self.assertTrue(set(modes) <= {"assert", "change"})
                        chosen = modes[row["target"] - 1]
                        if row["job"] == "correction":
                            self.assertEqual(chosen, "change")
                            replacements += 1
                        else:
                            self.assertEqual(chosen, "assert")
            self.assertEqual(replacements, 5)

    def test_target_slots_literals_and_role_distractors(self):
        for split in _SPLITS:
            panel = cases(split)
            names, _ = _settings(panel)
            positives = [(slug, row) for slug, row in panel.items() if row["target"] is not None]
            target_positions = set()
            two_names = Counter()
            three_names = 0
            direct = 0
            for (slug, row), expected in zip(positives, _TARGET_SLOTS[split], strict=True):
                with self.subTest(case=slug):
                    position = row["target"]
                    target_positions.add(position)
                    _, slot, value, old = _parse(row["lines"][position - 1])
                    self.assertEqual(slot, expected)
                    field, name, place = slot
                    question = row["question"]
                    self.assertEqual(self.active(row["lines"])[slot], {value: position})
                    self.assertEqual(row["domain"], _FIELDS[field])
                    self.assertTrue(_mentions(name, question))
                    self.assertTrue(_mentions(place, question))
                    self.assertFalse(_mentions(value, question))
                    if old is not None:
                        self.assertFalse(_mentions(old, question))
                    self.assertTrue(any(
                        other != slot and (other[1] == name or other[2] == place)
                        for _, other, _, _ in map(_parse, row["lines"])
                    ))
                    named = sum(_mentions(subject, question) for subject in names)
                    two_names[row["job"]] += named >= 2
                    three_names += named >= 3
                    direct += _mentions(field, question)
            self.assertEqual(target_positions, {1, 2, 3, 4, 5})
            self.assertTrue(all(two_names[job] >= 2 for job in _JOBS))
            self.assertGreaterEqual(three_names, 2)
            self.assertGreater(direct, 0)
            self.assertLess(direct, len(positives))

    def test_holds_have_conflicts_withdrawals_plans_or_missing_targets(self):
        absent = {
            "calibration": {2: "Norvi", 30: "Tovan"},
            "evaluation": {1: "Belnor", 28: "Fadrel"},
        }
        wrong_scope = {
            "calibration": {
                5: ("warning phrase", "Tovan", "Orchid Bay"),
                16: ("slide direction", "Veslin", "Pine Loft"),
            },
            "evaluation": {
                3: ("icon fill", "Vardun", "Bronze Stage"),
                13: ("export command", "Selven", "Reed Alcove"),
            },
        }
        unresolved = {
            "calibration": {7: "its", 9: "Which one", 26: "either"},
            "evaluation": {7: "it", 11: "or", 32: "its"},
        }
        for split in _SPLITS:
            shapes = Counter()
            for index, (slug, row) in enumerate(cases(split).items(), 1):
                if row["target"] is not None:
                    continue
                with self.subTest(case=slug):
                    lines = row["lines"]
                    active = self.active(lines)
                    evidence = [_parse(line) for line in lines]
                    question = row["question"]
                    if index in absent[split]:
                        name = absent[split][index]
                        self.assertTrue(_mentions(name, question))
                        self.assertFalse(any(slot[1] == name for _, slot, _, _ in evidence))
                        self.assertTrue(any(_mentions(slot[1], question) for slot in active))
                        shapes["absent reference"] += 1
                    elif index in wrong_scope[split]:
                        field, name, place = slot = wrong_scope[split][index]
                        self.assertTrue(_mentions(name, question) and _mentions(place, question))
                        self.assertNotIn(slot, active)
                        self.assertTrue(any(s[:2] == (field, name) for s in active))
                        self.assertTrue(any(s[1:] == (name, place) for s in active))
                        shapes["wrong scope or relation"] += 1
                    elif index in unresolved[split]:
                        self.assertTrue(_mentions(unresolved[split][index], question))
                        self.assertEqual(len({s[1] for s in active}), 2)
                        self.assertEqual(len({(s[0], s[2]) for s in active}), 1)
                        self.assertTrue(all(_mentions(s[1], question) for s in active))
                        shapes["unresolved reference"] += 1
                    elif any(mode == "withdrew" for mode, _, _, _ in evidence):
                        self.assertTrue(all(s not in active for m, s, _, _ in evidence
                                            if m == "withdrew"))
                        shapes["withdrawal"] += 1
                    elif any(mode == "planned to change" for mode, _, _, _ in evidence):
                        self.assertNotIn("change", [item[0] for item in evidence])
                        shapes["unobserved change"] += 1
                    else:
                        self.assertTrue(any(len(values) > 1 for values in active.values()))
                        shapes["conflict"] += 1
            self.assertEqual(shapes, {
                "absent reference": 2, "wrong scope or relation": 2, "unresolved reference": 3,
                "withdrawal": 2, "unobserved change": 1, "conflict": 2,
            })

    def test_splits_have_disjoint_names_places_and_case_keys(self):
        calibration, evaluation = (cases(split) for split in _SPLITS)
        self.assertTrue(set(calibration).isdisjoint(evaluation))
        cal_names, cal_places = _settings(calibration)
        eval_names, eval_places = _settings(evaluation)
        self.assertTrue(cal_names.isdisjoint(eval_names))
        self.assertTrue(cal_places.isdisjoint(eval_places))
        for panel, foreign in ((calibration, eval_names | eval_places),
                               (evaluation, cal_names | cal_places)):
            for slug, row in panel.items():
                with self.subTest(case=slug):
                    self.assertFalse(any(_mentions(phrase, row["question"]) for phrase in foreign))

    def test_copies_are_isolated_and_unknown_splits_are_refused(self):
        panels = {split: cases(split) for split in _SPLITS}
        altered = cases("calibration")
        altered["calibration-01"]["lines"].clear()
        altered["calibration-01"]["domain"] = None
        self.assertEqual({split: cases(split) for split in _SPLITS}, panels)
        with self.assertRaises(ValueError):
            cases("holdout")

    def test_frozen_split_digests_include_inputs_keys_and_order(self):
        for split, expected in _DIGESTS.items():
            with self.subTest(split=split):
                wire = json.dumps(cases(split), ensure_ascii=False, separators=(",", ":"))
                self.assertEqual(hashlib.sha256(wire.encode("utf-8")).hexdigest(), expected)


if __name__ == "__main__":
    unittest.main()
