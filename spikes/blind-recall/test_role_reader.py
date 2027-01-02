"""Repeatable, label-blind source proposals and separate exact-set scoring."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    import role_reader
    from test_recursive_reader import FINDINGS, TREE, CLAIMS, QUERY, claim, measure
finally:
    sys.path.pop(0)


class RoleChecks(unittest.TestCase):
    def test_clauses_bind_before_source_availability(self):
        read = role_reader.read
        self.assertEqual((2, 4), read(QUERY, TREE, CLAIMS).sources)
        self.assertEqual((0, 4), read("East badge finish and holder height?",
                                     TREE, CLAIMS).sources)
        self.assertFalse(read("East badge height and holder finish?", TREE, CLAIMS).sources)
        self.assertEqual((0, 2), read("East badge and holder finish?", TREE, CLAIMS).sources)
        self.assertFalse(read("East badge finish and size?", TREE, CLAIMS).sources)
        self.assertFalse(read("Badge holder height?", TREE, CLAIMS).sources)
        self.assertEqual((4,), read("How high is the East badge holder?", TREE, CLAIMS).sources)

    def test_adaptation_does_not_change_the_request(self):
        read = role_reader.read
        for problem in ("disputed", "withdrawn", "erased", "tainted"):
            rows = CLAIMS + [claim("e", "height", problem)]
            self.assertEqual((2, 4), read(QUERY, TREE, rows, "role").sources)
            held = read(QUERY, TREE, rows)
            self.assertFalse(held.sources)
            self.assertEqual([True, False], [w["allowed"] for w in held.traces])
            self.assertEqual((0,), read("East badge finish?", TREE, rows).sources)
        self.assertFalse(read(QUERY, TREE, CLAIMS, blocked=["c"]).sources)
        self.assertEqual((2, 4), read(QUERY, TREE, CLAIMS, blocked=["d"]).sources)
        self.assertFalse(read(QUERY, TREE, CLAIMS + [CLAIMS[-1]]).sources)
        self.assertFalse(read(QUERY, TREE, CLAIMS[:-1]).sources)


def compare(histories):
    counts, detail = measure(histories)
    for h, history in enumerate(histories, 1):
        subjects, rows = history["subjects"], history["claims"]
        for q, case in enumerate(history["questions"], 1):
            for mode in ("role", "walk"):
                result = role_reader.read(case["text"], subjects, rows, mode)
                other = role_reader.read(case["text"], subjects[::-1], rows[::-1], mode)
                assert result.sources == tuple(sorted(len(rows)-1-i for i in other.sources))
                expected = tuple(sorted(case["targets"]))
                if expected:
                    outcome = ("complete" if result.sources == expected else
                               "wrong" if result.sources else "missed")
                else:
                    outcome = "unsafe" if result.sources else "quiet"
                counts[mode, outcome] += 1
                detail.append((h, q, mode, outcome, result.reason, result.sources))
    return counts, sorted(detail)


if __name__ == "__main__":
    for name in ("07-subject-histories.json", "09-fresh-histories.json"):
        panel = json.loads((FINDINGS / name).read_text(encoding="utf-8"))
        counts, detail = compare(panel)
        print(json.dumps(detail))
        for mode in ("flat", "nested", "checked", "role", "walk"):
            print(name, mode, {key: counts[mode, key] for key in
                               ("complete", "wrong", "missed", "quiet", "unsafe")})
