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

    def test_excluded_subject_and_clause_leakage(self):
        read = role_reader.read
        rows = [*CLAIMS, claim("e", "material")]
        excluded = "What is the East badge made of, apart from its holder?"
        self.assertEqual((5,), read(excluded, TREE, rows, "walk").sources)
        self.assertFalse(read(excluded, TREE, rows, "bound").sources)
        query = ("Looking for a badge and a holder. What finish does the East badge "
                 "have, and how high is its holder?")
        self.assertEqual((0, 4), read(query, TREE, rows, "bound").sources)
        self.assertFalse(read(query.replace("high", "heavy"), TREE, rows, "bound").sources)

    def test_replay_against_explicit_constraints_and_changed_history(self):
        for name in ("07-subject-histories.json", "09-fresh-histories.json"):
            panel = json.loads((FINDINGS / name).read_text(encoding="utf-8"))
            for h in panel:
                subjects, rows = h["subjects"], h["claims"]
                labels, chains = role_reader.registry(subjects)
                for case in h["questions"]:
                    text = case["text"]
                    result = role_reader.read(text, subjects, rows, "bound")
                    # Plain check on the same proposals and closed facts.
                    # No independent semantic gain is assumed for the walk.
                    slots = {}
                    for i, row in enumerate(rows):
                        field = frozenset(role_reader.words(row["attribute"]))
                        slots.setdefault((row["subject"], field), []).append(i)
                    requested, _ = role_reader.bind(text, labels, chains, slots)
                    direct = []
                    for slot in requested:
                        states = [rows[i]["state"] for i in slots[slot]]
                        if states.count("live") == 1 and set(states) <= {"live", "superseded"}:
                            direct.append(slots[slot][states.index("live")])
                    if len(direct) != len(requested):
                        direct.clear()
                    self.assertEqual(tuple(sorted(direct)), result.sources)
                    for i in result.sources:
                        # Drop the entire set on loss of one required part.
                        for state in ("tainted", "withdrawn", "erased", "superseded"):
                            changed = rows.copy()
                            changed[i] = dict(rows[i], state=state)
                            self.assertFalse(role_reader.read(text, subjects, changed, "bound").sources)
                        rival = rows + [dict(rows[i], state="disputed")]
                        self.assertFalse(role_reader.read(text, subjects, rival, "bound").sources)
                        for parent in chains[rows[i]["subject"]]:
                            held = role_reader.read(text, subjects, rows, "bound", blocked=[parent])
                            self.assertFalse(held.sources)
                        self.assertEqual(result, role_reader.read(text, subjects, rows, "bound"))


def compare(histories):
    counts, detail = measure(histories)
    for h, history in enumerate(histories, 1):
        subjects, rows = history["subjects"], history["claims"]
        for q, case in enumerate(history["questions"], 1):
            for mode in ("role", "walk", "bound"):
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
        for mode in ("flat", "nested", "checked", "role", "walk", "bound"):
            print(name, mode, {key: counts[mode, key] for key in
                               ("complete", "wrong", "missed", "quiet", "unsafe")})
