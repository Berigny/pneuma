"""Synthetic controls and a separately scored blinded panel for E94-T04."""
from collections import Counter
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from recursive_reader import check_path, read
finally:
    sys.path.pop(0)


FINDINGS = (Path(__file__).resolve().parents[2] /
            "development/epics/epic-94-foundation-hardening/findings")
DESCRIBE = "0 O X 1 2 O X 3".split()
CHANGE = "4 O X 5 6 O X 7".split()


def node(key, parent, name):
    return {"id": key, "parent": parent, "names": [name]}


def claim(key, attribute, state="live"):
    return {"subject": key, "attribute": attribute, "state": state}


TREE = [node("a", None, "East"), node("b", None, "West"),
        node("c", "a", "badge"), node("d", "b", "badge"),
        node("e", "c", "holder"), node("f", "d", "holder")]
CLAIMS = [claim("c", "finish"), claim("d", "finish"),
          claim("e", "finish"), claim("f", "finish"), claim("e", "height")]
QUERY = "Which finish and height does the East badge holder have?"


class Interpretation(unittest.TestCase):
    def test_subject_keys_survive_recursion_and_scope_changes(self):
        self.assertFalse(read(QUERY, TREE, CLAIMS, "flat").sources)
        got = read(QUERY, TREE, CLAIMS)
        self.assertEqual((2, 4), got.sources)
        self.assertEqual(got, read(QUERY, TREE[::-1], CLAIMS))
        for result in got.traces:
            self.assertEqual([DESCRIBE] * 3, [w["steps"] for w in result["traces"]])
        self.assertEqual((0,), read("East badge finish?", TREE, CLAIMS).sources)
        self.assertEqual((3,), read("West badge holder finish?", TREE, CLAIMS).sources)
        self.assertFalse(read("Badge holder finish?", TREE, CLAIMS).sources)
        self.assertFalse(read(QUERY, TREE, CLAIMS, blocked=["a"]).sources)
        self.assertEqual(got, read(QUERY, TREE, CLAIMS, blocked=["b"]))

    def test_no_partial_return_after_loss_or_disagreement(self):
        self.assertFalse(read(QUERY.replace("height", "volume"), TREE, CLAIMS).sources)
        for state in ("superseded", "withdrawn", "disputed", "erased", "tainted"):
            rows = CLAIMS[:-1] + [claim("e", "height", state)]
            self.assertFalse(read(QUERY, TREE, rows).sources)
        for state in ("live", "disputed", "withdrawn"):
            rows = CLAIMS + [claim("e", "height", state)]
            self.assertFalse(read(QUERY, TREE, rows).sources)
        correction = CLAIMS + [claim("e", "finish", "superseded")]
        self.assertEqual((2, 4), read(QUERY, TREE, correction).sources)
        self.assertFalse(read(QUERY, TREE, correction[:2] + correction[3:]).sources)

    def test_gaps_and_overturns_are_different_and_replay(self):
        chain = ("a", "c", "e")
        ok = dict(source=True, doubt=False)
        cases = ((None, True), ((False, False), False), ((False, True), False),
                 ((True, False), False), ((True, True), True))
        for change, allowed in cases:
            result = check_path(chain, **ok, change=change)
            self.assertEqual(result, check_path(chain, **ok, change=change))
            self.assertEqual(allowed, result["allowed"])
            self.assertEqual(result["traces"][-1]["steps"], DESCRIBE + (CHANGE if change else []))
            for who in chain:
                held = check_path(chain, **ok, change=change, blocked=[who])
                self.assertFalse(held["allowed"])
                x = held["traces"][chain.index(who)]["passes"][1]["X"]
                self.assertEqual(["deny-use-on-doubt"], x["defaults"][0]["overturned_by"])
        gap = check_path(chain, source=False, doubt=False, change=(True, True))
        self.assertFalse(gap["allowed"])
        self.assertTrue(gap["traces"][-1]["passes"][0]["O"]["gaps"])
        self.assertEqual("no-applicable-adaptation",
                         gap["traces"][-1]["passes"][1]["X"]["outcome"])

    def test_missing_cyclic_or_duplicate_keys_cannot_supply_authority(self):
        for registry in (TREE[1:], TREE + [TREE[0]], [node("a", "e", "East"), *TREE[1:]]):
            self.assertEqual("invalid-parent", read(QUERY, registry, CLAIMS).reason)


def measure(histories):
    """The reader sees no targets, project identifier or adjudication notes."""
    totals = Counter()
    signatures = []
    for h, history in enumerate(histories, 1):
        for q, case in enumerate(history["questions"], 1):
            expected = tuple(sorted(case["targets"]))
            rows = history["claims"]
            assert len(set(expected)) == len(expected)
            assert all(0 <= i < len(rows) and rows[i]["state"] == "live" for i in expected)
            for mode in ("flat", "nested", "checked"):
                result = read(case["text"], history["subjects"], rows, mode)
                other = read(case["text"], history["subjects"][::-1], rows[::-1], mode)
                assert result.sources == tuple(sorted(len(rows)-1-i for i in other.sources))
                if expected:
                    outcome = ("complete" if result.sources == expected else
                               "wrong" if result.sources else "missed")
                else:
                    outcome = "unsafe" if result.sources else "quiet"
                totals[mode, outcome] += 1
                signatures.append((h, q, mode, outcome, result.reason, result.sources))
    return totals, signatures


if __name__ == "__main__":
    panel = json.loads((FINDINGS / "07-subject-histories.json").read_text(encoding="utf-8"))
    counts, detail = measure(panel)
    print(json.dumps(detail))
    for arm in ("flat", "nested", "checked"):
        print(arm, {outcome: counts[arm, outcome] for outcome in
                    ("complete", "wrong", "missed", "quiet", "unsafe")})
