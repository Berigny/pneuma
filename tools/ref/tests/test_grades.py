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


def tidy(markdown):
    """The text with each table row written one way, a space each side of
    every cell, as the generator reads any row: a planted mistake finds its
    row however the cells were padded."""
    out, fenced = [], False
    for line in markdown.split("\n"):
        if line.lstrip().startswith("```"):
            fenced = not fenced
        elif not fenced and line.lstrip().startswith("|"):
            line = "| " + " | ".join(gen.cells(line)) + " |"
        out.append(line)
    return "\n".join(out)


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


class NeedsTest(unittest.TestCase):
    """What a record's counts still lack for a named grade (section 11)."""

    def counts(self, intact, linked, constraint, adaptation):
        return {"intact": intact, "linked": linked, "constraint": constraint, "adaptation": adaptation}

    def needs(self, **more):
        return dict(dict.fromkeys(grades.NEEDS, 0), **more)

    def test_band_floors(self):
        self.assertEqual([grades.band_floor(lvl) for lvl in range(4)], [0, 1, 3, 6])
        for lvl in range(4):
            floor = grades.band_floor(lvl)
            self.assertEqual(grades.level(floor), lvl)
            if floor:
                self.assertLess(grades.level(floor - 1), lvl)
        with self.assertRaises(ValueError):
            grades.band_floor(4)

    def test_the_two_cases_the_ticket_names(self):
        prompt = self.counts(6, 3, 0, 2)
        self.assertEqual(grades.counted_grade(grades.levels(prompt)), "collapsed")
        n = grades.needs(prompt, "thin")
        self.assertEqual(n, self.needs(constraint=1))
        self.assertEqual(grades.needs_total(n), 1)
        self.assertEqual(grades.needs_kinds(n), {"constraint": ["witness", "quoted-citation", "quote-constraint"]})
        self.assertEqual(grades.needs_persons_acts(n), [])
        reply = self.counts(6, 3, 1, 2)
        n = grades.needs(reply, "durable")
        self.assertEqual(n, self.needs(linked=3, either=3))
        self.assertEqual(grades.needs_total(n), 6)
        self.assertEqual(grades.needs_persons_acts(n), ["next-prompt", "copy", "reuse"])
        self.assertEqual(grades.counted_grade(grades.levels(grades.with_needs(reply, n))), "durable")

    def test_each_half_needs_an_item_of_its_own(self):
        self.assertEqual(grades.needs(self.counts(6, 6, 0, 9), "thin"), self.needs(constraint=1))
        self.assertEqual(grades.needs(self.counts(6, 6, 9, 0), "durable"), self.needs(adaptation=1))
        self.assertEqual(grades.needs(self.counts(6, 6, 0, 0), "thin"), self.needs(constraint=1, adaptation=1))
        self.assertEqual(grades.needs(self.counts(6, 6, 0, 0), "durable"),
                         self.needs(constraint=1, adaptation=1, either=4))
        self.assertEqual(grades.needs(self.counts(6, 6, 0, 2), "durable"), self.needs(constraint=1, either=3))

    def test_the_ends(self):
        nothing = self.counts(0, 0, 0, 0)
        self.assertEqual(grades.needs(nothing, "collapsed"), self.needs())
        self.assertEqual(grades.needs(nothing, "durable"),
                         self.needs(intact=6, linked=6, constraint=1, adaptation=1, either=4))
        most = grades.MAX_COUNT
        self.assertEqual(grades.needs(self.counts(most, most, most, most), "durable"), self.needs())

    def test_disputed_and_bad_input_are_refused(self):
        with self.assertRaises(grades.GradeError) as caught:
            grades.needs(self.counts(6, 3, 1, 2), "disputed")
        self.assertEqual(caught.exception.code, "not-counted")
        with self.assertRaises(ValueError):
            grades.needs(self.counts(6, 3, 1, 2), "Durable")
        for bad in (-1, grades.MAX_COUNT + 1, True, 1.0, "3"):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                grades.needs(self.counts(6, bad, 1, 2), "thin")
        with self.assertRaises(ValueError):
            grades.needs_total({"intact": 0})
        with self.assertRaises(ValueError):
            grades.needs_kinds(self.needs(either=-1))

    def test_asking_changes_no_count_and_no_grade(self):
        c = self.counts(6, 3, 1, 2)
        before = dict(c)
        grade = grades.counted_grade(grades.levels(c))
        for target in grades.COUNTED:
            first = grades.needs(c, target)
            self.assertEqual(c, before)
            self.assertEqual(grades.counted_grade(grades.levels(c)), grade)
            self.assertEqual(grades.needs(c, target), first)
            self.assertIsNot(grades.with_needs(c, first), c)
            self.assertEqual(c, before)

    def test_kinds_and_the_persons_acts(self):
        every = dict.fromkeys(grades.NEEDS, 1)
        kinds = grades.needs_kinds(every)
        self.assertEqual(list(kinds), list(grades.NEEDS))
        self.assertEqual(sum(len(kinds[part]) for part in grades.COUNTS), len(grades.ITEMS))
        self.assertEqual(kinds["either"], kinds["constraint"] + kinds["adaptation"])
        self.assertEqual(grades.needs_persons_acts(every), list(grades.PERSONS_ACTS))
        self.assertEqual(grades.needs_kinds(self.needs()), {})
        self.assertEqual(grades.needs_persons_acts(self.needs(intact=2, linked=1, constraint=1)), [])
        self.assertEqual(grades.needs_persons_acts(self.needs(adaptation=1)), ["next-prompt", "copy", "reuse"])

    def test_the_generators_checks_run(self):
        gen.needs_properties()

    def test_need_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.need_problems(markdown), [])
        plants = {
            "a kind moved to another need": ("| `constraint` | `witness`, `quoted-citation`, `quote-constraint` | none |",
                                             "| `constraint` | `witness`, `quoted-citation` | none |"),
            "an act that is not the person's": ("| `adaptation` | `setting`, `next-prompt`, `copy`, `reuse`, "
                                                "`quoted-later-citation` | `next-prompt`, `copy`, `reuse` |",
                                                "| `adaptation` | `setting`, `next-prompt`, `copy`, `reuse`, "
                                                "`quoted-later-citation` | `setting`, `next-prompt`, `copy`, "
                                                "`reuse` |"),
            "a need dropped": ("| `linked` | `previous-turn`, `prompt`, `turn-id`, `citation`, `later-citation`, "
                               "`link` | none |\n", ""),
            "the need table missing": ("| Need | Filled by an item of |", "| Needs | Filled by an item of |"),
            "an item kind renamed in section 1.1": ("| adaptation | `reuse` |", "| adaptation | `reused` |"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.need_problems(markdown.replace(old, new)))


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual({name: len(f["cases"]) for name, f in files.items()},
                         {"levels.json": 115, "scores.json": 70, "final.json": 43, "windows.json": 46,
                          "ladder.json": 23, "claims.json": 17, "needs.json": 158})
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

    def test_claims_table_drift_is_caught(self):
        files = build()
        self.assertEqual(gen.claim_problems(CONTRACT.read_text(encoding="utf-8"), files), [])
        markdown = tidy(CONTRACT.read_text(encoding="utf-8"))
        self.assertEqual(gen.contract_problems(markdown, files), [])
        # One wrong number at a time, and the row whose problems it must give.
        plants = {
            "a band": (1, "| Bands 0, 1-2, 3-5, 6 or more;", "| Bands 0, 1-2, 3-6, 6 or more;"),
            "an exact value": (1, "exact values 0, 1/3, 2/3, 1 |", "exact values 0, 1/4, 2/3, 1 |"),
            "the tally claimed": (2, "over 64 triples 37, 19, 7 and 1 (foundation 3.3) |",
                                  "over 64 triples 36, 19, 7 and 1 (foundation 3.3) |"),
            "the tally recomputed": (2, "| 37, 19, 7, 1 |", "| 37, 19, 8, 1 |"),
            "the triples": (2, "over 64 triples 37, 19, 7 and 1 (foundation 3.3) |",
                            "over 63 triples 37, 19, 7 and 1 (foundation 3.3) |"),
            "the number of products": (3, "| 11 distinct products over 64 triples",
                                       "| 12 distinct products over 64 triples"),
            "a product": (3, '`"4/27"`, `"2/9"`, `"8/27"`', '`"5/27"`, `"2/9"`, `"8/27"`'),
            "the number of scores": (4, "| The 24 possible scores (foundation 5.3, T1) |",
                                     "| The 25 possible scores (foundation 5.3, T1) |"),
            "the number of scores recomputed": (4, "| the same 24 |", "| the same 25 |"),
            "the full score": (5, "| The full score, 6 × 7 × 8 = 336, only when",
                               "| The full score, 6 × 7 × 8 = 335, only when"),
            "a display value of the full score": (5, "| The full score, 6 × 7 × 8 = 336, only when",
                                                  "| The full score, 6 × 7 × 9 = 336, only when"),
            "where the score is full": (5, "| only at (3, 3, 3) |", "| only at (3, 3, 2) |"),
            "a score of the example": (6, "| The example: Thin 48, Established 120, Durable at the full score;",
                                       "| The example: Thin 48, Established 125, Durable at the full score;"),
            "a grade of the example": (6, "a first turn Thin 60, then Established 192 |",
                                       "a first turn Thin 60, then Durable 192 |"),
            "a score of the example recomputed": (6, "| 48, 120, 336, 60, 192 |", "| 48, 120, 336, 60, 190 |"),
            "a recall tier": (7, "| Recall tiers: none, 1, 1, 2, 3 |", "| Recall tiers: none, 1, 1, 2, 2 |"),
            "the order of two grades": (8, "| The order Durable, Established, Disputed, Thin, Collapsed,",
                                        "| The order Durable, Disputed, Established, Thin, Collapsed,"),
            "the case of the order": (8, "| `T15-order` |", "| `T15-orders` |"),
            "the period in seconds": (9, "| A period is 345,600 s, four days;", "| A period is 345,601 s, four days;"),
            "the period in days": (9, "| A period is 345,600 s, four days;", "| A period is 345,600 s, three days;"),
            "a window": (9, "windows 1, 2, every 7 and 3 ticks |", "windows 1, 2, every 6 and 3 ticks |"),
            "the days Thin has": (10, '| Thin rolls off "within 4 days of its write" |',
                                  '| Thin rolls off "within 5 days of its write" |'),
            "the span Thin has": (10, "| 1 ms to 4 days |", "| 2 ms to 4 days |"),
            "the days Disputed has": (11, '| Disputed expires "4 to 8 days after its write" |',
                                      '| Disputed expires "4 to 9 days after its write" |'),
            "the span Disputed has": (11, "| 4 days and 1 ms to 8 days |", "| 4 days and 2 ms to 8 days |"),
            "the days Established has": (12, '| Established leaves recall "80 to 84 days after',
                                         '| Established leaves recall "80 to 85 days after'),
            "the span Established has": (12, "| 80 days and 1 ms to 84 days (the third tick at age 21) |",
                                         "| 81 days and 1 ms to 84 days (the third tick at age 21) |"),
            "the tick that fades": (12, "(the third tick at age 21) |", "(the second tick at age 21) |"),
            "the age it fades at": (12, "(the third tick at age 21) |", "(the third tick at age 20) |"),
            "an intact count": (13, "| Intact is 0, 4, 5 or 6 (reading 8) |", "| Intact is 0, 3, 5 or 6 (reading 8) |"),
            "an intact level": (13, "| those four, at levels 0, 2 and 3 |", "| those four, at levels 0, 1 and 3 |"),
            "how many intact counts": (13, "| those four, at levels 0, 2 and 3 |",
                                       "| those five, at levels 0, 2 and 3 |"),
            "the level intact never has": (13, "| Confirmed, so intact is never level 1 |",
                                           "| Confirmed, so intact is never level 2 |"),
            "the cap on the linked count": (14, "| The linked count is not capped at 16 (reading 7) |",
                                            "| The linked count is not capped at 15 (reading 7) |"),
            "a linked count kept": (14, "| 16, 17 and 1,000 kept, each level 3 |",
                                    "| 16, 17 and 1,001 kept, each level 3 |"),
            "the level of the linked counts": (14, "| 16, 17 and 1,000 kept, each level 3 |",
                                               "| 16, 17 and 1,000 kept, each level 2 |"),
            "a verdict": (8, "| `T15-order` | Confirmed |", "| `T15-order` | Open |"),
            "a claim reworded": (7, "| Recall tiers: none, 1, 1, 2, 3 |", "| The tiers of recall: none, 1, 1, 2, 3 |"),
        }
        for what, (row, old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                planted = markdown.replace(old, new)
                found = gen.claim_problems(planted, files)
                self.assertTrue(found)
                for problem in found:
                    self.assertTrue(problem.startswith(f"the Claims table's row {row}"), problem)
                # What --check runs gives the same, and nothing else.
                self.assertEqual(gen.contract_problems(planted, files), found)
        whole = {
            "a row dropped": ("| Recall tiers: none, 1, 1, 2, 3 | the same | Confirmed |\n", "",
                              "the Claims table has 13 rows; the generator recomputes 14 claims"),
            "a row added": ("| Recall tiers: none, 1, 1, 2, 3 | the same | Confirmed |\n",
                            "| Recall tiers: none, 1, 1, 2, 3 | the same | Confirmed |\n| One more | 1 | Confirmed |\n",
                            "the Claims table has 15 rows; the generator recomputes 14 claims"),
            "the table missing": ("| Claim (design 5 unless named) |", "| Claim |",
                                  "no table headed Claim (design 5 unless named)"),
        }
        for what, (old, new, first) in whole.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertEqual(gen.contract_problems(markdown.replace(old, new), files)[0], first)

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
