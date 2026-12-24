"""Recheck the two audit tables against repository fixtures and reference code."""

import json
import math
import unittest
from fractions import Fraction

import make_codes_walks_vectors as walks
from ref import ROOT, grades, reason, record_tree, saturation


EPICS = ROOT / "development/epics"
VECTORS = ROOT / "spikes/vectors"


def vector(name):
    return json.loads((VECTORS / name).read_text(encoding="utf-8"))


def dispositions(path):
    """One finding table per file. Keep duplicates for assertCountEqual."""
    lines = (EPICS / path).read_text(encoding="utf-8").splitlines()
    return [[cell.strip() for cell in line.strip("|").split("|")]
            for line in lines if line.startswith("| ") and not line.startswith("| Case |")]


def overlap(left, right):
    a, b = set(walks.modes_of(left[0])), set(walks.modes_of(right[0]))
    return walks.shared_depth(left, right), len(a & b), -len(a ^ b)


class FirstAudit(unittest.TestCase):
    def test_first_table_has_exactly_one_disposition_per_example(self):
        rows = dispositions("epic-44-replay-and-admission/findings/03-cases.md")
        expected = [f"W-T{i}" for i in range(1, 14)] + ["G-T1", "D-T1", "P-T1", "R-T1"]
        self.assertCountEqual([row[0] for row in rows], expected)
        for case, source, outcome, test in rows:
            self.assertTrue(source and outcome and test, case)
            self.assertTrue(hasattr(self, "test_" + test), case)

    def test_walks(self):
        vectors = {c["name"]: c for c in vector("walks.json")["cases"]}
        # The report starts W-T7 in the Text block, inserts an unknown
        # factor after arrival in W-T9 and stops after the restart in W-T11.
        exact = {
            7: ([41, 31, 37, 53, 883], walks.refused(4, "R9", "closed")),
            9: ([5, 1741], walks.refused(1, "R11", "not-in-dictionary")),
            11: (walks.CORE_ROUND + [5, 2, 3, 13], walks.LAWFUL),
        }
        names = {
            1: "table-5", 2: "table-5-2", 3: "table-one-citation",
            4: "table-two-citations", 5: "table-outward-hops", 6: "table-3-to-0-early",
            8: "self-loop-node", 10: "7-to-4-after-full-round",
            12: "inward-before-full-round", 13: "inward-after-full-round",
        }
        for i in range(1, 14):
            with self.subTest(case=f"W-T{i}"):
                if i in exact:
                    primes, expected = exact[i]
                else:
                    case = vectors[names[i]]
                    primes, expected = case["primes"], case["expect"]
                actual = walks.check_prime_walk(primes, ["b12"], i != 1, i != 2)
                self.assertEqual(actual, expected)
                if i <= 2:
                    self.assertEqual(str(math.prod(primes)), ("5", "10")[i - 1])
                    counts = dict(intact=6, linked=6, constraint=int(i != 1), adaptation=int(i != 2))
                    self.assertEqual(grades.counted_grade(grades.levels(counts)), "collapsed")

    def test_citation_limit_and_order(self):
        envelope = vector("round-trip.json")
        for n in (16, 17, 20):
            code = walks.lattice_code((26, 26), n)
            self.assertEqual(code.bit_length(), 194)
            self.assertEqual(str(code), envelope["code"])
            self.assertEqual(str(code), envelope["tagged"]["coordinate"])
        first = walks.CORE_ROUND + walks.TEXT_ROUND
        second = walks.TEXT_ROUND + walks.CORE_ROUND
        for sequence in (first, second):
            self.assertEqual(walks.check_prime_walk(sequence, ["b12"], True, True), walks.LAWFUL)
        self.assertNotEqual(walks.steps_from_primes(first), walks.steps_from_primes(second))
        self.assertEqual(math.prod(first), math.prod(second))

    def test_counting(self):
        counts = dict(intact=6, linked=6, constraint=4, adaptation=2)
        actual = grades.levels(counts)
        self.assertEqual(actual, (3, 3, 3))
        self.assertEqual((grades.counted_grade(actual), grades.product(actual)), ("durable", "1/1"))
        # The separate E44-T05 comparison caps outbound-only evidence.
        proposed = (actual[0], min(2, actual[1]), min(2, actual[2]))
        self.assertEqual((grades.counted_grade(proposed), grades.product(proposed)),
                         ("established", "4/9"))

    def test_experimental_overlap(self):
        text = (1, 0, 0)
        pairs = [(12, 0, 0), (3, 0, 0)]
        self.assertEqual([overlap(text, other) for other in pairs], [(0, 1, -1), (0, 0, -2)])

    def test_empty_votes(self):
        # P-T1. Both denominators are five. A 6:5 comparison accepts
        # double zero in all four sessions. E46 will test abstention.
        sessions = [(0, 5, 0, 5)] * 4
        votes = [5 * used * parent_reads >= 6 * parent_used * reads
                 for used, reads, parent_used, parent_reads in sessions]
        self.assertEqual(votes, [True] * 4)
        self.assertEqual(sum(used for used, _, _, _ in sessions), 0)

    def test_guarded_trust(self):
        cases = {c["name"]: c for c in vector("reason/conformance.json")["cases"]}
        for version in (0, 1):
            for policy in ("guarded", "default"):
                case = cases[f"X33-{policy}-{version}"]["input"]
                rules = reason.parse_toml("\n".join(case["rules"]))
                result = reason.run(reason.compile_set(rules), case["facts"])
                admitted = [item for name, item in result.held() if name == "admitted_use"]
                self.assertEqual(admitted, ["t3"] if policy == "guarded" else ["t1", "t2", "t3"])
                self.assertEqual(("check_unresolved", "t1") in result.held(), version == 1)


class LaterAudit(unittest.TestCase):
    def test_later_table_has_exactly_one_disposition_per_example(self):
        rows = dispositions("epic-58-memory-checks/findings/04-audit.md")
        expected = [f"{kind}-V{i}" for kind in ("MONNA", "BT") for i in range(1, 7)]
        expected += ["WAVE-V1", "ANASHIN-V1", "SIMH-V1", "ABDUCT-V1", "ABDUCT-V2"]
        self.assertCountEqual([row[0] for row in rows], expected)
        for case, source, outcome, test in rows:
            self.assertTrue(source and outcome and test, case)
            self.assertTrue(hasattr(self, "test_" + test), case)

    def test_ranges(self):
        rows = {tuple(c["path"]): c for c in vector("shared-depth.json")["path_number"]["cases"]}
        for path, z, start, end in [
            ((1, 0, 0), 1, 841, 1681), ((1, 3, 0), 88, 928, 956),
            ((1, 3, 7), 5975, 935, 935), ((12, 0, 0), 12, 10092, 10932),
            ((12, 5, 0), 157, 10237, 10265), ((26, 26, 26), 22646, 22646, 22646),
        ]:
            self.assertEqual(walks.z_of(path), z)
            self.assertEqual(walks.path_range(path), (start, end))
            self.assertEqual(rows[path]["number"], start)
            self.assertEqual(rows[path]["range"], [start, end])

    def test_steps(self):
        base = (1, 0, 0)
        child, leaf, other = (1, 3, 0), (1, 3, 7), (1, 5, 2)
        for left, right, steps, modes in [
            (base, child, 1, (1, 1, 0)), (base, leaf, 2, (1, 1, 0)),
            (child, other, 3, (1, 1, 0)), (leaf, other, 4, (1, 1, 0)),
            (base, (12, 0, 0), 2, (0, 1, -1)), (base, (3, 0, 0), 2, (0, 0, -2)),
        ]:
            self.assertEqual(walks.steps(left, right), steps)
            self.assertEqual(overlap(left, right), modes)

    def test_weighted_counts(self):
        counts = saturation.LevelCounts()
        for child, gained, empty in [("a", 5, 1), ("b", 5, 2), ("c", 10, 9)]:
            for i in range(gained):
                counts.add(("1", "2", child), i < empty)
        gained, empty = counts.at(("1", "2"))
        parent = Fraction(empty, gained)
        self.assertEqual(parent, Fraction(3, 5))
        deltas = []
        for child in counts.children(("1", "2")):
            gained, empty = counts.at(child)
            deltas.append(Fraction(empty, gained) - parent)
        self.assertCountEqual(deltas, [Fraction(-2, 5), Fraction(-1, 5), Fraction(3, 10)])

    def test_window(self):
        ids = tuple(bytes([i]) * 16 for i in range(3))
        self.assertEqual(record_tree.check_change(ids[:2], ids), (True, "extended"))
        self.assertEqual(record_tree.check_change(ids[:2], ids[::-1]), (False, "term-moved"))

    def test_distances_only(self):
        # The word sets are absent. Only the two printed distances can be checked.
        first = 0x62C3E059004CC980
        self.assertEqual((first ^ 0x66A76499084C8800).bit_count(), 12)
        self.assertEqual((first ^ 0xC0BF0003714F3828).bit_count(), 29)

    def test_needs(self):
        prompt = dict(intact=6, linked=3, constraint=0, adaptation=1)
        reply = dict(intact=6, linked=3, constraint=1, adaptation=2)
        self.assertEqual(grades.needs(prompt, "thin"),
                         dict(intact=0, linked=0, constraint=1, adaptation=0, either=0))
        self.assertEqual(grades.needs(reply, "durable"),
                         dict(intact=0, linked=3, constraint=0, adaptation=0, either=3))

    def test_pair_admission(self):
        fixture = ROOT / "crates/pneuma-rules/tests/fixtures/pair-admission.toml"
        source = fixture.read_text(encoding="utf-8")
        for engine in (reason.ENGINE, reason.ENGINE_STATUS):
            rules = reason.compile_set(reason.parse_toml(source.replace(reason.ENGINE, engine)))
            for items in [(), ("second",), ("first",), ("second", "first")]:
                result = reason.run(rules, [("requested", item) for item in items])
                expected = [("trusted", "first")]
                if "first" in items:
                    expected.insert(0, ("admitted", "first"))
                self.assertEqual(result.held(), expected)
                self.assertEqual(result.undecided(), [
                    {"conflict": "pair", "key": [], "heads": [["trusted", "second"]],
                     "rules": ["other", "tied"]},
                ])
