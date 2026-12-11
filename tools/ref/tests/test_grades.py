"""The grades reference and generator (docs/contracts/grades.md)."""

import unittest

import make_grades_vectors as gen
from ref import ROOT, grades

CONTRACT = ROOT / "docs" / "contracts" / "grades.md"
BUILT = {}

NONE = {"cap": False, "demoted": False, "disputed": False}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def standing(**flags):
    return dict(NONE, **flags)


class LevelsTest(unittest.TestCase):
    def test_band_edges(self):
        for count, want in ((0, 0), (1, 1), (2, 1), (3, 2), (5, 2), (6, 3), (2 * grades.MAX_COUNT, 3)):
            with self.subTest(count=count):
                self.assertEqual(grades.level(count), want)

    def test_counts_out_of_range_are_refused(self):
        for bad in (-1, 2 * grades.MAX_COUNT + 1, True, 1.0, "3"):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                grades.level(bad)
        with self.assertRaises(ValueError):
            grades.constraint_and_adaptation(grades.MAX_COUNT + 1, 1)

    def test_constraint_and_adaptation_needs_both(self):
        self.assertEqual(grades.constraint_and_adaptation(0, 9), 0)
        self.assertEqual(grades.constraint_and_adaptation(9, 0), 0)
        self.assertEqual(grades.constraint_and_adaptation(1, 1), 2)
        self.assertEqual(grades.constraint_and_adaptation(grades.MAX_COUNT, grades.MAX_COUNT), 2 * grades.MAX_COUNT)

    def test_intact_count(self):
        self.assertEqual(grades.intact_count([True] * 4, True, True), 6)
        self.assertEqual(grades.intact_count([True] * 4, False, False), 4)
        self.assertEqual(grades.intact_count([True, True, False, True], True, True), 0)
        with self.assertRaises(ValueError):
            grades.intact_count([True] * 3, True, True)


class ValuesTest(unittest.TestCase):
    def test_products_in_lowest_terms(self):
        self.assertEqual(grades.product((0, 1, 2)), "0/1")
        self.assertEqual(grades.product((1, 1, 1)), "1/27")
        self.assertEqual(grades.product((3, 3, 3)), "1/1")
        self.assertEqual(grades.product((1, 2, 3)), "2/9")

    def test_display_and_score(self):
        self.assertEqual(grades.display((3, 3, 3)), (6, 7, 8))
        self.assertEqual(grades.display((1, 2, 2)), (2, 4, 5))
        self.assertEqual(grades.score((1, 3, 3)), 112)
        self.assertEqual(grades.score((2, 2, 2)), 80)

    def test_levels_must_be_three_of_zero_to_three(self):
        for bad in ((1, 1), (1, 1, 4), (1, 1, True), [1, 1, -1]):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                grades.product(bad)


class FinalGradeTest(unittest.TestCase):
    def test_the_cap_keeps_collapsed_and_thin(self):
        for counted, capped in (("collapsed", "collapsed"), ("thin", "thin"), ("established", "thin"),
                                ("durable", "thin")):
            with self.subTest(counted=counted):
                out = grades.final_grade(counted, standing(cap=True))
                self.assertEqual((out["counted"], out["capped"], out["grade"]), (counted, capped, capped))

    def test_one_step_after_the_cap(self):
        self.assertEqual(grades.final_grade("durable", standing(cap=True, demoted=True))["grade"], "collapsed")
        self.assertEqual(grades.final_grade("durable", standing(demoted=True))["grade"], "established")
        self.assertEqual(grades.final_grade("established", standing(demoted=True))["grade"], "disputed")
        self.assertEqual(grades.final_grade("collapsed", standing(demoted=True))["grade"], "collapsed")

    def test_the_mark_reads_the_grade_after_the_cap(self):
        out = grades.final_grade("established", standing(cap=True, disputed=True))
        self.assertEqual(out, {"counted": "established", "capped": "thin", "grade": "disputed"})

    def test_refusals(self):
        for counted, flags, code in (("disputed", {}, "not-counted"),
                                     ("thin", {"demoted": True, "disputed": True}, "demoted-and-disputed"),
                                     ("established", {"disputed": True}, "disputed-not-thin"),
                                     ("collapsed", {"cap": True, "disputed": True}, "disputed-not-thin")):
            with self.subTest(code=code), self.assertRaises(grades.GradeError) as err:
                grades.final_grade(counted, standing(**flags))
            self.assertEqual(err.exception.code, code)

    def test_flags_must_be_booleans(self):
        with self.assertRaises(ValueError):
            grades.final_grade("thin", standing(cap=1))

    def test_each_step_can_be_removed(self):
        self.assertEqual(grades.final_grade("durable", standing(cap=True), "cap")["grade"], "durable")
        self.assertEqual(grades.final_grade("durable", standing(demoted=True), "demote")["grade"], "durable")
        self.assertEqual(grades.final_grade("thin", standing(disputed=True), "mark")["grade"], "thin")
        with self.assertRaises(ValueError):
            grades.final_grade("thin", NONE, "lift")

    def test_order_and_tiers(self):
        self.assertEqual([grades.step_down(g) for g in grades.GRADES],
                         ["collapsed", "collapsed", "thin", "disputed", "established"])
        self.assertEqual([grades.tier(g) for g in grades.GRADES], [None, 1, 1, 2, 3])


class WindowsTest(unittest.TestCase):
    w = grades.windows()

    def test_edges(self):
        self.assertEqual(grades.recall_state("thin", 0, 0, self.w), "in")
        self.assertEqual(grades.recall_state("thin", 1, 0, self.w), "rolled-off")
        self.assertEqual(grades.recall_state("disputed", 1, 0, self.w), "in")
        self.assertEqual(grades.recall_state("disputed", 2, 0, self.w), "expired")
        self.assertEqual(grades.recall_state("established", 99, 2, self.w), "in")
        self.assertEqual(grades.recall_state("established", 21, 3, self.w), "faded")
        self.assertEqual(grades.recall_state("durable", 10 ** 6, 99, self.w), "in")
        self.assertEqual(grades.recall_state("collapsed", 0, 0, self.w), "never")

    def test_a_negative_age_is_refused_never_clamped(self):
        for grade in grades.GRADES:
            with self.subTest(grade=grade), self.assertRaises(grades.GradeError) as err:
                grades.recall_state(grade, -1, 0, self.w)
            self.assertEqual(err.exception.code, "negative-age")

    def test_windows_are_checked(self):
        with self.assertRaises(ValueError):
            grades.windows({"thin_rolloff": 1})
        with self.assertRaises(ValueError):
            grades.windows(dict(grades.WINDOWS, fade_out=-1))
        reordered = dict(reversed(list(grades.WINDOWS.items())))
        with self.assertRaises(ValueError):
            grades.windows(reordered)


class TicksTest(unittest.TestCase):
    w = grades.windows()

    def test_ticks_at_multiples_while_established(self):
        h = grades.History(100, [(0, "established")])
        self.assertEqual([grades.ticks(h, 100 + a, self.w) for a in (0, 6, 7, 13, 14, 20, 21)],
                         [0, 0, 1, 1, 2, 2, 3])

    def test_only_spans_established_as_the_period_starts(self):
        h = grades.History(0, [(0, "established"), (5, "durable"), (16, "established")])
        self.assertEqual([grades.ticks(h, a, self.w) for a in (14, 20, 21, 35)], [0, 0, 1, 3])
        self.assertEqual(grades.ticks(h, 35, self.w, "established-at-start"), 5)
        self.assertEqual(grades.ticks(h, 35, self.w, "fade-tick"), 0)

    def test_far_ages_are_arithmetic(self):
        h = grades.History(0, [(0, "established")])
        self.assertEqual(grades.ticks(h, grades.SAFE_INT, self.w), grades.SAFE_INT // 7)

    def test_bad_histories(self):
        for spans in ([], [(1, "thin")], [(0, "thin"), (3, "thin"), (3, "durable")],
                      [(0, "thin"), (4, "thin"), (2, "durable")]):
            with self.subTest(spans=spans), self.assertRaises(grades.GradeError) as err:
                grades.History(0, spans)
            self.assertEqual(err.exception.code, "bad-history")

    def test_a_run_before_the_write(self):
        with self.assertRaises(grades.GradeError) as err:
            grades.ticks(grades.History(10, [(0, "established")]), 9, self.w)
        self.assertEqual(err.exception.code, "negative-age")


class ReadingSwitchTest(unittest.TestCase):
    def test_the_three_readings_of_thin(self):
        # (counted, capped, cap) -> default, lowest level, cap wins
        for args, want in ((("established", "thin", True), (True, False, False)),
                           (("thin", "thin", True), (True, True, False)),
                           (("thin", "thin", False), (True, True, True)),
                           (("collapsed", "collapsed", True), (False, False, False))):
            with self.subTest(args=args):
                self.assertEqual(tuple(gen.thin_fact(*args, r) for r in gen.READINGS), want)


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual({name: len(f["cases"]) for name, f in files.items()},
                         {"levels.json": 115, "scores.json": 70, "final.json": 43, "windows.json": 46,
                          "ladder.json": 23, "claims.json": 17})
        for f in files.values():
            self.assertEqual((f["contract"], f["version"]), ("grades", "1"))

    def test_the_standing_set_gives_each_final_case(self):
        named = {c["name"]: c for c in build()["final.json"]["cases"]}
        marked = named["T19-thin-marked"]["input"]
        self.assertIn(["thin", marked["target"]], marked["facts"])
        self.assertEqual(marked["standing"], standing(disputed=True))
        both = named["T19-thin-both"]["input"]["standing"]
        self.assertEqual(both, standing(demoted=True))

    def test_contract_tables_match(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.contract_problems(markdown, build()), [])

    def test_contract_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = build()
        # The reading table's first row, whichever case it lists.
        lines = markdown.splitlines()
        row = lines[next(i for i, line in enumerate(lines) if line.startswith("| Vector case |")) + 2]
        *first, last = row.rstrip(" |").split(" | ")
        other = "`durable`" if last != "`durable`" else "`thin`"
        plants = {
            "a reading row dropped": (row + "\n", ""),
            "a reading grade changed": (row, " | ".join(first + [other]) + " |"),
            "a part whose case does not change": ("| `mark` | `FinalStep::ALL` | `final_grade_without` | "
                                                  "`T19-thin-marked` |",
                                                  "| `mark` | `FinalStep::ALL` | `final_grade_without` | "
                                                  "`T19-thin-both` |"),
            "parts out of order": ("| `cap` |", "| `demote-x` |"),
            "a code whose case gives another": ("| `bad-history` | a history that is empty, does not start at "
                                                "age 0, or does not strictly ascend | `T11-bad-history-empty` |",
                                                "| `bad-history` | a history that is empty, does not start at "
                                                "age 0, or does not strictly ascend | `T20-negative-age` |"),
            "the reading table missing": ("| Vector case |", "| Case of vector |"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))

    def test_the_stricter_readings_change_only_the_listed_cases(self):
        build()
        changed = sorted(name for name in gen.SCENARIOS if len(set(gen.reading_grades(name))) > 1)
        self.assertEqual(changed, ["T22-capped-durable-marked", "T22-capped-established-marked",
                                   "T22-capped-thin-marked"])

    def test_no_float_in_any_file(self):
        def walk(value):
            if isinstance(value, float):
                self.fail(f"a float: {value}")
            if isinstance(value, dict):
                for v in value.values():
                    walk(v)
            if isinstance(value, list):
                for v in value:
                    walk(v)

        for f in build().values():
            walk(f)


if __name__ == "__main__":
    unittest.main()
