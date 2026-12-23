"""Saturation counts at each level of a place (E56-T03; design section 8).

Runs with the package's other tests, and alone:

    python3 -I -m unittest discover -s tools/ref/tests -p 'test_saturation.py' -v

Every seed here is fixed and written out: the runs' in `saturation.RUNS`,
and 5633 for the drawn places.
"""

import ast
import fractions
import pathlib
import sys
import unittest

_TOOLS = pathlib.Path(__file__).resolve().parents[2]
if str(_TOOLS) not in sys.path:
    sys.path.insert(0, str(_TOOLS))

from ref import saturation as sat  # noqa: E402

F = fractions.Fraction


def filled(*parts):
    """Level counts from (place, gained, adding nothing) parts."""
    counts = sat.LevelCounts()
    for place, gained, nothing in parts:
        for n in range(gained):
            counts.add(place, n < nothing)
    return counts


class SourceTest(unittest.TestCase):
    """Whole numbers and exact fractions only: read from the source."""

    def setUp(self):
        self.tree = ast.parse(pathlib.Path(sat.__file__).read_text(encoding="utf-8"))

    def test_no_float_no_division_no_root(self):
        for node in ast.walk(self.tree):
            with self.subTest(line=getattr(node, "lineno", 0)):
                self.assertFalse(isinstance(node, ast.Constant) and isinstance(node.value, (float, complex)))
                self.assertNotIsInstance(node, ast.Div)
                self.assertFalse(isinstance(node, ast.Name) and node.id in ("float", "round", "pow"))
                self.assertFalse(isinstance(node, ast.Attribute) and node.attr in ("sqrt", "isqrt", "random"))

    def test_it_imports_fractions_alone(self):
        names = set()
        for node in ast.walk(self.tree):
            self.assertNotIsInstance(node, ast.ImportFrom)
            if isinstance(node, ast.Import):
                names.update(alias.name for alias in node.names)
        self.assertEqual(names, {"fractions"})

    def test_the_counts_take_no_seed(self):
        for node in ast.walk(self.tree):
            if isinstance(node, ast.ClassDef) and node.name == "LevelCounts":
                names = {n.id for n in ast.walk(node) if isinstance(n, ast.Name)}
                self.assertFalse(names & {"seed", "draws", "Draws"})


class AddTest(unittest.TestCase):
    def test_a_record_counts_at_its_place_and_each_place_above(self):
        counts = sat.LevelCounts()
        self.assertEqual(counts.add(("c", "k", "j"), True), 3)
        self.assertEqual(counts.at(("c",)), (1, 1))
        self.assertEqual(counts.at(("c", "k")), (1, 1))
        self.assertEqual(counts.at(("c", "k", "j")), (1, 1))
        self.assertEqual(counts.add(("c", "k"), False), 2)
        self.assertEqual(counts.at(("c",)), (2, 1))
        self.assertEqual(counts.at(("c", "k")), (2, 1))
        self.assertEqual(counts.at(("c", "k", "j")), (1, 1))
        self.assertEqual(counts.add(("c",), False), 1)
        self.assertEqual(counts.at(("c",)), (3, 1))
        self.assertEqual(counts.here(("c",)), (1, 0))
        self.assertEqual(counts.here(("c", "k")), (1, 0))
        self.assertEqual(counts.here(("c", "k", "j")), (1, 1))
        self.assertEqual((counts.records, counts.additions), (3, 6))

    def test_nothing_else_is_touched(self):
        counts = sat.LevelCounts()
        counts.add(("c", "k"), True)
        counts.add(("d", "k"), False)
        self.assertEqual(counts.at(("c", "k")), (1, 1))
        self.assertEqual(counts.at(("d", "k")), (1, 0))
        self.assertEqual(counts.at(("c", "j")), (0, 0))
        self.assertEqual(counts.at(("e",)), (0, 0))
        self.assertEqual(counts.places(), [("c",), ("c", "k"), ("d",), ("d", "k")])
        self.assertEqual(counts.children(("c",)), [("c", "k")])
        self.assertEqual(counts.children(("c", "k")), [])

    def test_at_most_three_additions_a_record(self):
        counts = sat.LevelCounts()
        with self.assertRaises(sat.CountError):
            counts.add(("c", "k", "j", "i"), True)
        with self.assertRaises(sat.CountError):
            counts.add((), True)
        for bad in (("c", ""), ("c", 3), ("c", sat.HERE)):
            with self.assertRaises(sat.CountError):
                counts.add(bad, True)
        with self.assertRaises(sat.CountError):
            counts.add(("c",), 1)
        self.assertEqual((counts.records, counts.additions, counts.places()), (0, 0, []))
        self.assertEqual(sat.DEPTH, 3)

    def test_the_order_of_the_records_does_not_matter(self):
        records = sat.gained_records("one-kind")
        one, other = sat.LevelCounts(), sat.LevelCounts()
        for place, nothing in records:
            one.add(place, nothing)
        for place, nothing in reversed(records):
            other.add(place, nothing)
        self.assertEqual([(p, one.at(p), one.here(p)) for p in one.places()],
                         [(p, other.at(p), other.here(p)) for p in other.places()])


class SharesTest(unittest.TestCase):
    def test_the_ticket_s_vector(self):
        # Three children with 1 of 5, 2 of 5 and 9 of 10 adding nothing
        # give their parent 12 of 20.
        counts = filled((("p", "a"), 5, 1), (("p", "b"), 5, 2), (("p", "c"), 10, 9))
        self.assertEqual(counts.at(("p",)), (20, 12))
        self.assertEqual((counts.records, counts.additions), (20, 40))
        self.assertEqual(counts.shares(("p",)), [
            ("a", 5, 1, F(1, 4), F(1, 12)),
            ("b", 5, 2, F(1, 4), F(1, 6)),
            ("c", 10, 9, F(1, 2), F(3, 4)),
            (sat.HERE, 0, 0, F(0), F(0)),
        ])
        self.assertEqual(F(1, 12) + F(1, 6) + F(3, 4), 1)
        self.assertTrue(counts.adds_back(("p",)))
        # 12 of 20 is 3 in 5: between a third and two thirds, so the
        # parent's own mark does not turn, while the third child's does.
        self.assertEqual(sat.share(12, 20), F(3, 5))
        self.assertEqual(sat.mark(20, 12, before="clear"), "clear")
        self.assertEqual(sat.mark(20, 12, before="saturated"), "saturated")
        self.assertEqual(sat.mark(10, 9, floor=10, before="clear"), "saturated")
        self.assertEqual(sat.mark(5, 1, floor=5, before="saturated"), "clear")

    def test_the_records_at_the_place_itself_are_a_part(self):
        counts = filled((("p", "a"), 4, 1), (("p",), 6, 5))
        self.assertEqual(counts.at(("p",)), (10, 6))
        self.assertEqual(counts.shares(("p",)), [("a", 4, 1, F(2, 5), F(1, 6)), (sat.HERE, 6, 5, F(3, 5), F(5, 6))])
        self.assertTrue(counts.adds_back(("p",)))
        # Found by taking the children from the place's own counts.
        gained, nothing = counts.at(("p",))
        below = [counts.at(child) for child in counts.children(("p",))]
        self.assertEqual((gained - sum(g for g, _ in below), nothing - sum(a for _, a in below)),
                         counts.here(("p",)))

    def test_a_place_with_nothing(self):
        counts = sat.LevelCounts()
        self.assertEqual(counts.shares(("p",)), [(sat.HERE, 0, 0, F(0), F(0))])
        self.assertTrue(counts.adds_back(("p",)))
        counts = filled((("p", "a"), 3, 0))
        self.assertEqual(counts.shares(("p",)), [("a", 3, 0, F(1), F(0)), (sat.HERE, 0, 0, F(0), F(0))])
        self.assertTrue(counts.adds_back(("p",)))
        self.assertEqual(sat.share(0, 0), 0)
        with self.assertRaises(sat.CountError):
            sat.share(3, 2)

    def test_every_place_adds_back_on_drawn_records(self):
        draws = sat.Draws(5633)
        slots = ("a", "b", "c", "d")
        counts = sat.LevelCounts()
        plain = {}
        additions = 0
        for _ in range(3000):
            place = tuple(slots[draws.below(4)] for _ in range(1 + draws.below(3)))
            nothing = draws.below(3) == 0
            additions += counts.add(place, nothing)
            for cut in range(1, len(place) + 1):
                g, a = plain.get(place[:cut], (0, 0))
                plain[place[:cut]] = (g + 1, a + (1 if nothing else 0))
        self.assertEqual({p: counts.at(p) for p in counts.places()}, plain)
        self.assertEqual(len(plain), 4 + 16 + 64)
        self.assertEqual((counts.records, counts.additions), (3000, additions))
        self.assertLessEqual(additions, 3 * 3000)
        for place in counts.places():
            with self.subTest(place=place):
                self.assertTrue(counts.adds_back(place))
                rows = counts.shares(place)
                self.assertEqual(sum(r[1] for r in rows), counts.at(place)[0])
                self.assertEqual(sum(r[2] for r in rows), counts.at(place)[1])
                self.assertEqual(sum(r[3] for r in rows), 1)
                self.assertEqual(sum(r[4] for r in rows), 1 if counts.at(place)[1] else 0)
                for row in rows:
                    self.assertIsInstance(row[3], F)
                    self.assertIsInstance(row[4], F)
        self.assertEqual(sum(counts.at((slot,))[0] for slot in slots), 3000)


class MarkTest(unittest.TestCase):
    def test_the_thresholds_in_whole_counts(self):
        self.assertEqual(sat.mark(60, 40), "saturated")
        self.assertIsNone(sat.mark(60, 39))
        self.assertEqual(sat.mark(60, 39, before="clear"), "clear")
        self.assertEqual(sat.mark(60, 21, before="saturated"), "saturated")
        self.assertEqual(sat.mark(60, 20, before="saturated"), "clear")
        self.assertEqual(sat.mark(19, 19, before="clear"), "clear")
        self.assertEqual(sat.mark(20, 20, before="clear"), "saturated")
        self.assertIsNone(sat.mark(0, 0, floor=0))
        with self.assertRaises(sat.CountError):
            sat.mark(3, 4)

    def test_it_is_the_record_tree_s_mark(self):
        from ref import record_tree
        self.assertEqual(sat.FLOOR, record_tree.FLOOR)
        self.assertEqual(sat.MARKS, record_tree.MARKS)
        for gained in range(0, 45):
            for nothing in range(0, gained + 1):
                for before in (None, "clear", "saturated"):
                    for floor in (0, 20):
                        self.assertEqual(sat.mark(gained, nothing, floor, before),
                                         record_tree.mark(gained, nothing, floor, before))


class RunTest(unittest.TestCase):
    def rows(self, name):
        return {row[0]: row[1:] for row in sat.table(sat.run(name), ("c",))}

    def test_a_run_is_the_same_each_time(self):
        for name in sat.RUNS:
            self.assertEqual(sat.gained_records(name), sat.gained_records(name))
            self.assertEqual(sat.table(sat.run(name), ("c",)), sat.table(sat.run(name), ("c",)))

    def test_one_kind_at_nine_in_ten(self):
        counts = sat.run("one-kind")
        rows = self.rows("one-kind")
        self.assertEqual((counts.records, counts.additions), (900, 1880))
        # The kind is at 9 in 10 and is marked by its own counts.
        self.assertEqual(rows["c/k1"], (200, 180, F(2, 9), F(60, 139), "saturated"))
        self.assertEqual(sat.share(180, 200), F(9, 10))
        # Its siblings are near 3 in 10, and the category's own mark,
        # between a third and two thirds, does not turn.
        self.assertEqual(rows["c/k2"], (200, 67, F(2, 9), F(67, 417), "clear"))
        self.assertEqual(rows["c/k3"], (200, 67, F(2, 9), F(67, 417), "clear"))
        self.assertEqual(rows["c/k4"], (200, 74, F(2, 9), F(74, 417), "clear"))
        self.assertEqual(rows["c/(here)"], (100, 29, F(1, 9), F(29, 417), "clear"))
        self.assertEqual(rows["c"], (900, 417, None, None, "clear"))
        self.assertLess(900, 3 * 417)
        self.assertLess(3 * 417, 2 * 900)
        self.assertIsNone(sat.mark(900, 417))
        # The kind holds 2 in 9 of the category's gained records and 60 in
        # 139 of those that add nothing.
        self.assertEqual(rows["c/k1"][3] * 417, 180)
        # One level down, the same again.
        self.assertEqual(rows["c/k1/k1a"], (120, 117, F(3, 5), F(13, 20), "saturated"))
        self.assertEqual(rows["c/k1/k1b"], (60, 48, F(3, 10), F(4, 15), "saturated"))
        self.assertEqual(rows["c/k1/(here)"], (20, 15, F(1, 10), F(1, 12), "saturated"))
        for place in counts.places():
            self.assertTrue(counts.adds_back(place))

    def test_no_kind_but_the_records_that_fit_none(self):
        counts = sat.run("no-kind")
        rows = self.rows("no-kind")
        self.assertEqual((counts.records, counts.additions), (1000, 1980))
        self.assertEqual(rows["c"], (1000, 426, None, None, "clear"))
        # No kind is saturated, and neither is the category.
        for name in ("c/k1", "c/k2", "c/k3", "c/k4", "c/k1/k1a", "c/k1/k1b"):
            self.assertEqual(rows[name][-1], "clear", name)
        # The records placed at the category itself are at 9 in 10. No
        # category has a mark for them alone: they show only by taking the
        # kinds' counts from the category's.
        self.assertEqual(rows["c/(here)"], (200, 180, F(1, 5), F(30, 71), "saturated"))
        self.assertEqual(counts.here(("c",)), (200, 180))
        below = [counts.at(child) for child in counts.children(("c",))]
        self.assertEqual((1000 - sum(g for g, _ in below), 426 - sum(a for _, a in below)), (200, 180))
        for place in counts.places():
            self.assertTrue(counts.adds_back(place))

    def test_the_table_has_a_row_for_each_part(self):
        rows = sat.table(sat.run("one-kind"), ("c",))
        self.assertEqual([row[0] for row in rows], [
            "c", "c/k1", "c/k1/k1a", "c/k1/k1b", "c/k1/(here)", "c/k2", "c/k3", "c/k4", "c/(here)"])
        lines = []
        sat.report(lines.append)
        self.assertEqual(sum(1 for line in lines if line.startswith("| c")), 18)


if __name__ == "__main__":
    unittest.main()
