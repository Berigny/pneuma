#!/usr/bin/env python3
"""Generate spikes/vectors/grades/ from docs/contracts/grades.md.

The contract is the source; tools/ref/grades.py is its reference in Python,
standard library only, with no floating point. Before anything is written
this script asserts the design's numbers: 37, 19, 7 and 1 grades over the 64
level triples, 11 products and the 24 scores the plan lists, the full score
only at levels (3, 3, 3), design 5's worked example (48, 120, 336; 60 and
192), the windows of rules/decay.toml, and the durations design 5 quotes. It
asserts the plan's three properties over small inputs, that removing any
final step or window rule changes some case, and that every error code is
some case's. For what a record still needs (section 11) it asserts, over
every count from 0 to 7 of the four and every target, that the items it
gives are enough, that one fewer never is, and that nothing it reads is
changed.

A final grade applies what the standing set concludes (rules/standing.toml,
run here through the reference engine, tools/ref/reason.py), so each case of
final.json carries the facts of its scenario and the standing they give. The
one fact that question 5's sixth reading decides, `thin`, comes from one
function, thin_fact, and the contract's table of the cases that a stricter
reading would change is checked against a run under each.

The contract's "Claims" table is read too: every number a row states is
compared with the cases built here, so the table cannot say what the files
do not hold (claim_problems).

    python3 tools/make_grades_vectors.py           write the files
    python3 tools/make_grades_vectors.py --check   fail if a fresh run differs

Every record id here is made up: a hash of a label.
"""

import hashlib
import itertools
import re
import sys
from fractions import Fraction

from ref import ROOT, grades, profile, reason, run
from ref.cases import cells

ABOUT = "docs/contracts/grades.md"
# Member names this contract adds to the envelope's decimal members.
DECIMALS = ("age", "ticks", "millis")
SCORES = (0, 8, 16, 20, 24, 28, 32, 40, 48, 56, 60, 64, 70, 80, 84, 96, 112, 120, 128, 140, 192, 210, 224, 336)
PERIOD_MS = profile.PERIOD_SECS * 1000
DAY_MS = profile.DAY_SECS * 1000

# Question 5's sixth reading, and the two stricter readings of design 5 that
# the contract names beside it (section 4.4).
READINGS = ("default", "lowest-level", "cap-wins")


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def envelope(where, cases):
    about = ABOUT if where is None else f"{ABOUT} {where}"
    return {"about": about, "contract": "grades", "version": "1", "cases": cases}


def h(label):
    """A made-up record id."""
    return "sha256:" + hashlib.sha256(("pneuma-synthetic-grades:" + label).encode()).hexdigest()


def load_set(name):
    rs = reason.parse_toml((ROOT / "rules" / f"{name}.toml").read_text(encoding="utf-8"))
    return rs, reason.compile_set(rs)


STANDING_RS, STANDING = load_set("standing")
DECAY_RS, DECAY = load_set("decay")


def windows_json(w):
    return {name: w[name] for name in grades.WINDOW_NAMES}


def triples():
    return list(itertools.product(range(4), repeat=3))


def key(triple):
    return "-".join(str(x) for x in triple)


def counts_json(c):
    return {name: str(c[name]) for name in ("intact", "linked", "constraint", "adaptation")}


# ---------------------------------------------------------------------------
# levels.json: counts to levels, levels to the counted grade and product


def build_levels():
    cases = []
    for t in triples():
        cases.append({"name": f"T1-levels-{key(t)}", "input": {"levels": list(t)},
                      "expect": {"lowest": min(t), "grade": grades.counted_grade(t), "product": grades.product(t)}})
    for n in (0, 1, 2, 3, 4, 5, 6, 7, 10, 16, 17, 100, grades.MAX_COUNT, 2 * grades.MAX_COUNT):
        cases.append({"name": f"T2-count-{n}", "input": {"count": str(n)}, "expect": {"level": grades.level(n)}})
    for name, c in (("T3-counts-2-4-7", {"intact": 2, "linked": 4, "constraint": 3, "adaptation": 4}),
                    ("T3-counts-6-6-7", {"intact": 6, "linked": 6, "constraint": 6, "adaptation": 1}),
                    ("T3-counts-0-100-100", {"intact": 0, "linked": 100, "constraint": 50, "adaptation": 50})):
        ls = grades.levels(c)
        cases.append({"name": name, "input": {"counts": counts_json(c)},
                      "expect": {"constraint_and_adaptation_count": str(grades.constraint_and_adaptation(c["constraint"], c["adaptation"])),
                                 "levels": list(ls), "grade": grades.counted_grade(ls),
                                 "product": grades.product(ls)}})
    for t in ((1, 1, 1), (3, 3, 3), (0, 3, 3), (3, 3, 0), (1, 1, 2), (1, 2, 3), (2, 2, 2)):
        cases.append({"name": f"T3-product-{key(t)}", "input": {"levels": list(t)},
                      "expect": {"lowest": min(t), "grade": grades.counted_grade(t), "product": grades.product(t)}})
    for t in ((0, 3, 3), (3, 0, 3), (3, 3, 0), (0, 0, 0), (1, 2, 0),
              (1, 1, 1), (1, 2, 3), (3, 1, 2), (1, 3, 3), (3, 1, 3), (3, 3, 1),
              (2, 2, 2), (2, 3, 2), (3, 2, 3), (2, 3, 3), (3, 3, 2), (3, 3, 3)):
        cases.append({"name": f"T4-lowest-{key(t)}", "input": {"levels": list(t)},
                      "expect": {"lowest": min(t), "grade": grades.counted_grade(t), "product": grades.product(t)}})
    for constraint, adaptation in ((0, 5), (5, 0), (0, 0), (1, 1), (1, 2), (2, 1), (3, 3), (4, 5), (1, grades.MAX_COUNT),
                        (grades.MAX_COUNT, grades.MAX_COUNT)):
        n = grades.constraint_and_adaptation(constraint, adaptation)
        cases.append({"name": f"T6-constraint-{constraint}-adaptation-{adaptation}",
                      "input": {"counts": counts_json({"intact": 6, "linked": 6, "constraint": constraint, "adaptation": adaptation})},
                      "expect": {"constraint_and_adaptation_count": str(n), "levels": list(grades.levels(
                          {"intact": 6, "linked": 6, "constraint": constraint, "adaptation": adaptation}))}})
    require(grades.constraint_and_adaptation(0, 5) == 0 and grades.level(grades.constraint_and_adaptation(1, 1)) == 1
            and grades.level(grades.constraint_and_adaptation(4, 5)) == 3, "T6: (0, 5) gives 0, (1, 1) level 1, (4, 5) level 3")
    require([grades.level(n) for n in (0, 1, 2, 3, 5, 6, 7, 10, 100)] == [0, 1, 1, 2, 2, 3, 3, 3, 3],
            "T2: the bands at 0, 1, 2, 3, 5, 6, 7, 10 and 100")
    require(grades.product((1, 1, 1)) == "1/27" and grades.product((3, 3, 3)) == "1/1"
            and grades.product((0, 3, 3)) == "0/1" and grades.product((1, 1, 2)) == "2/27"
            and grades.product(grades.levels({"intact": 2, "linked": 4, "constraint": 3, "adaptation": 4})) == "2/9",
            "T3: the products the plan quotes")
    for t in triples():
        for i in range(3):
            if t[i] == min(t):
                require(grades.counted_grade(t) == grades.COUNTED[t[i]], f"T4: the lowest level sets {t}")
    return envelope("sections 1 to 3", cases)


# ---------------------------------------------------------------------------
# scores.json: display values and the score, shown only

INTACT_ITEMS = ["object", "hash", "decrypts", "provenance", "capture-path", "schema"]


def example_moments():
    """Design 5's worked example as items, moment by moment."""
    later = 3
    written = {"intact": INTACT_ITEMS, "linked": ["previous-turn", "prompt", "turn-id"], "constraint": ["witness"],
               "adaptation": ["setting"]}
    prompted = dict(written, adaptation=["setting", "next-prompt"])
    quoted = {"intact": INTACT_ITEMS, "linked": prompted["linked"] + ["later-citation"] * later,
              "constraint": ["witness"] + ["quote-constraint"] * later,
              "adaptation": prompted["adaptation"] + ["quoted-later-citation"] * later}
    first = {"intact": INTACT_ITEMS, "linked": ["prompt", "turn-id"], "constraint": ["witness"],
             "adaptation": ["setting", "next-prompt"]}
    first_quoted = {"intact": INTACT_ITEMS, "linked": first["linked"] + ["later-citation"] * later,
                    "constraint": ["witness"] + ["quote-constraint"] * later,
                    "adaptation": first["adaptation"] + ["quoted-later-citation"] * later}
    return (("T7-written", written, "thin", 48), ("T7-next-prompt", prompted, "established", 120),
            ("T7-three-quoting-turns", quoted, "durable", 336), ("T7-first-turn-next-prompt", first, "thin", 60),
            ("T7-first-turn-three-quoting-turns", first_quoted, "established", 192))


def build_scores():
    cases = []
    for t in triples():
        cases.append({"name": f"T1-scores-{key(t)}", "input": {"levels": list(t)},
                      "expect": {"display": list(grades.display(t)), "score": grades.score(t),
                                 "full": grades.score(t) == 336}})
    for name, items, grade, want in example_moments():
        c = {f: len(items[f]) for f in ("intact", "linked", "constraint", "adaptation")}
        ls = grades.levels(c)
        got = (grades.counted_grade(ls), grades.score(ls))
        require(got == (grade, want), f"{name}: design 5 gives {grade} {want}, the reference {got}")
        cases.append({"name": name, "input": {"items": items},
                      "expect": {"counts": counts_json(c), "levels": list(ls), "display": list(grades.display(ls)),
                                 "grade": grade, "score": want, "product": grades.product(ls)}})
    pair = [(1, 3, 3), (2, 2, 2)]
    out = [{"grade": grades.counted_grade(t), "score": grades.score(t), "tier": grades.tier(grades.counted_grade(t))}
           for t in pair]
    first = max(range(len(pair)), key=lambda i: out[i]["tier"])
    require(out[0]["score"] == 112 and out[1]["score"] == 80 and first == 1,
            "T8: Thin (1, 3, 3) scores 112, Established (2, 2, 2) 80, and recall puts the second first")
    cases.append({"name": "T8-score-never-orders", "input": {"records": [{"levels": list(t)} for t in pair]},
                  "expect": {"records": out, "first": first}})
    return envelope("section 2", cases)


# ---------------------------------------------------------------------------
# final.json: the cap, the standing set's conclusions and the final grade

def thin_fact(counted, capped, cap, reading):
    """Whether plain code writes thin(t) for a record a contradiction names:
    the one switch of question 5's sixth reading (contract section 4.4).
    default: the grade counted and capped is Thin, so a capped record can be
    marked. lowest-level: its lowest level is 1, read before the cap.
    cap-wins: as in DSS, the cap wins, so a record still capped is never
    marked."""
    if reading == "default":
        return capped == "thin"
    if reading == "lowest-level":
        return counted == "thin"
    if reading == "cap-wins":
        return counted == "thin" and not cap
    raise ValueError(reading)


class Scenario:
    """Records with their levels and cap, and the supersessions and
    contradictions made of them: (maker, target) with optional flags
    "thin-maker" (the maker's own count is below Established), "tainted"
    and "retracted"."""

    def __init__(self, records, supersedes=(), contradicts=()):
        self.records = {name: (tuple(levels), cap) for name, (levels, cap) in records.items()}
        self.supersedes = [tuple(x) for x in supersedes]
        self.contradicts = [tuple(x) for x in contradicts]

    def graded(self, name):
        levels, cap = self.records[name]
        counted = grades.counted_grade(levels)
        capped = grades.final_grade(counted, {"cap": cap, "demoted": False, "disputed": False})["capped"]
        return counted, capped, cap

    def facts(self, reading):
        out = set()
        for pred, pairs in (("supersedes", self.supersedes), ("contradicts", self.contradicts)):
            for maker, target, *flags in pairs:
                out.add((pred, h(maker), h(target)))
                if "thin-maker" not in flags:
                    out.add(("maker_established", h(maker)))
                if "tainted" in flags:
                    out.add(("tainted", h(maker)))
                if "retracted" in flags:
                    out.add(("retracted", h(maker), h(target)))
        for _, target, *_ in self.contradicts:
            if target in self.records and thin_fact(*self.graded(target), reading):
                out.add(("thin", h(target)))
        return sorted(out)

    def standing(self, name, reading="default"):
        facts = self.facts(reading)
        done = reason.run(STANDING, facts)
        require(not done.undecided(), f"the standing set leaves {done.undecided()} undecided")
        held = set(done.held())
        _, cap = self.records[name]
        return facts, {"cap": cap, "demoted": ("demoted", h(name)) in held,
                       "disputed": ("disputed", h(name)) in held}


def final_expect(counted, standing, without=None):
    try:
        out = grades.final_grade(counted, standing, without)
    except grades.GradeError as err:
        return {"error": err.code}
    return {"expect": dict(out, tier=grades.tier(out["grade"]))}


SCENARIOS = {}
REFUSED = {}


def scenario_case(name, sc, target):
    SCENARIOS[name] = (sc, target)
    facts, standing = sc.standing(target)
    levels, _ = sc.records[target]
    case = {"name": name, "input": {"levels": list(levels), "standing": standing, "target": h(target),
                                    "facts": [list(f) for f in facts]}}
    case.update(final_expect(grades.counted_grade(levels), standing))
    return case


def refused_case(name, levels, standing, counted=None):
    REFUSED[name] = (counted, standing)
    case = {"name": name, "input": {"levels": list(levels), "standing": standing}}
    if counted is not None:
        case["input"]["counted"] = counted
    case.update(final_expect(counted or grades.counted_grade(levels), standing))
    return case


def one(levels, cap=False):
    return {"t": (levels, cap)}


def build_final():
    cases = []
    add = cases.append
    for t in ((1, 1, 1), (1, 2, 3), (2, 2, 2), (3, 3, 3), (0, 3, 3)):
        add(scenario_case(f"T5-capped-{key(t)}", Scenario(one(t, cap=True)), "t"))
    for t in ((2, 2, 2), (3, 3, 3), (1, 2, 3)):
        add(scenario_case(f"T5-lifted-{key(t)}", Scenario(one(t)), "t"))
    for t, grade in (((3, 3, 3), "durable"), ((2, 3, 2), "established"), ((1, 3, 3), "thin"), ((0, 2, 2), "collapsed")):
        add(scenario_case(f"T15-demoted-{grade}", Scenario(one(t), supersedes=[("s", "t")]), "t"))
    add(scenario_case("T15-demoted-capped-durable", Scenario(one((3, 3, 3), cap=True), supersedes=[("s", "t")]), "t"))
    two = [("s", "t"), ("s2", "t")]
    add(scenario_case("T16-two-supersessions", Scenario(one((3, 3, 3)), supersedes=two), "t"))
    add(scenario_case("T16-one-retracted", Scenario(one((3, 3, 3)), supersedes=[("s", "t", "retracted"), ("s2", "t")]),
                      "t"))
    add(scenario_case("T16-both-retracted", Scenario(
        one((3, 3, 3)), supersedes=[("s", "t", "retracted"), ("s2", "t", "retracted")]), "t"))
    add(scenario_case("T16-thin-maker", Scenario(one((3, 3, 3)), supersedes=[("s", "t", "thin-maker")]), "t"))
    add(scenario_case("T16-tainted-maker", Scenario(one((3, 3, 3)), supersedes=[("s", "t", "tainted")]), "t"))
    chain = {"a": ((3, 3, 3), False), "b": ((3, 3, 3), False), "c": ((2, 2, 2), False)}
    for when, flags in (("before", ()), ("after", ("retracted",))):
        sc = Scenario(chain, supersedes=[("b", "c"), ("a", "b", *flags)])
        add(scenario_case(f"T17-{when}-retracting-a-b", sc, "b"))
        add(scenario_case(f"T17-{when}-retracting-a-c", sc, "c"))
    add(scenario_case("T18-before-the-item", Scenario(one((2, 2, 2)), supersedes=[("s", "t")]), "t"))
    add(scenario_case("T18-after-the-item", Scenario(one((3, 3, 3)), supersedes=[("s", "t")]), "t"))
    add(scenario_case("T18-thin-to-established", Scenario(one((2, 3, 3)), supersedes=[("s", "t")]), "t"))
    con = [("n", "t")]
    add(scenario_case("T19-thin-marked", Scenario(one((1, 1, 1)), contradicts=con), "t"))
    add(scenario_case("T19-thin-both", Scenario(one((1, 1, 1)), supersedes=[("s", "t")], contradicts=con), "t"))
    add(scenario_case("T19-established-both", Scenario(one((2, 2, 2)), supersedes=[("s", "t")], contradicts=con),
                      "t"))
    add(scenario_case("T19-established-contradicted", Scenario(one((2, 2, 2)), contradicts=con), "t"))
    add(scenario_case("T19-durable-contradicted", Scenario(one((3, 3, 3)), contradicts=con), "t"))
    add(scenario_case("T19-collapsed-contradicted", Scenario(one((0, 1, 1)), contradicts=con), "t"))
    add(scenario_case("T19-thin-maker", Scenario(one((1, 1, 1)), contradicts=[("n", "t", "thin-maker")]), "t"))
    add(scenario_case("T22-marked-at-write", Scenario(one((1, 2, 3)), contradicts=con), "t"))
    add(scenario_case("T22-contradiction-retracted", Scenario(one((1, 2, 3)), contradicts=[("n", "t", "retracted")]),
                      "t"))
    add(scenario_case("T22-capped-established-marked", Scenario(one((2, 2, 2), cap=True), contradicts=con), "t"))
    add(scenario_case("T22-capped-durable-marked", Scenario(one((3, 3, 3), cap=True), contradicts=con), "t"))
    add(scenario_case("T22-capped-thin-marked", Scenario(one((1, 1, 1), cap=True), contradicts=con), "t"))
    add(scenario_case("T22-capped-collapsed", Scenario(one((0, 3, 3), cap=True), contradicts=con), "t"))
    add(scenario_case("T22-capped-both", Scenario(one((2, 2, 2), cap=True), supersedes=[("s", "t")],
                                                  contradicts=con), "t"))
    add(refused_case("T15-refused-disputed-counted", (1, 1, 1),
                     {"cap": False, "demoted": True, "disputed": False}, counted="disputed"))
    add(refused_case("T19-refused-both", (1, 1, 1), {"cap": False, "demoted": True, "disputed": True}))
    add(refused_case("T19-refused-established-disputed", (2, 2, 2), {"cap": False, "demoted": False, "disputed": True}))
    add(refused_case("T19-refused-collapsed-disputed", (0, 1, 1), {"cap": True, "demoted": False, "disputed": True}))
    final_claims(cases)
    return envelope("section 4", cases)


def by_name(cases):
    return {c["name"]: c for c in cases}


def final_claims(cases):
    named = by_name(cases)

    def grade(name):
        return named[name]["expect"]["grade"]

    require([grade(f"T5-capped-{k}") for k in ("1-1-1", "1-2-3", "2-2-2", "3-3-3", "0-3-3")]
            == ["thin"] * 4 + ["collapsed"], "T5: the cap gives Thin and keeps Collapsed")
    require([grade(f"T15-demoted-{g}") for g in ("durable", "established", "thin", "collapsed")]
            == ["established", "disputed", "collapsed", "collapsed"], "T15: one step down DSS's order")
    require([grade(n) for n in ("T16-two-supersessions", "T16-one-retracted", "T16-both-retracted")]
            == ["established", "established", "durable"], "T16: one step in all, and restored")
    require([grade(f"T17-{w}-retracting-a-{r}") for w in ("before", "after") for r in ("b", "c")]
            == ["established", "disputed", "durable", "disputed"], "T17: retracting A restores B alone")
    require(grade("T18-before-the-item") == "disputed" and grade("T18-after-the-item") == "established",
            "T18: the step applies below the count")
    require([grade(n) for n in ("T19-thin-marked", "T19-thin-both", "T19-established-both",
                                "T19-established-contradicted")]
            == ["disputed", "collapsed", "disputed", "established"], "T19: the mark, and the step over it")
    require(grade("T22-capped-established-marked") == "disputed", "T22: a capped Thin record is marked (reading 6)")
    for c in cases:
        if "expect" in c:
            require(c["expect"]["counted"] in grades.COUNTED, f"{c['name']}: a counted grade is never Disputed")


# ---------------------------------------------------------------------------
# windows.json: periods, ages and the recall state


def state_case(name, grade, age, ticks=0, w=None):
    w = grades.windows(w)
    case = {"name": name, "input": {"grade": grade, "age": str(age), "ticks": str(ticks), "windows": windows_json(w)}}
    try:
        state = grades.recall_state(grade, age, ticks, w)
    except grades.GradeError as err:
        case["error"] = err.code
    else:
        case["expect"] = {"state": state, "tier": grades.tier(grade)}
    return case


def time_case(name, written, now, grade, ticks=0):
    wp = profile.period_of(profile.parse_at(written))
    np_ = profile.period_of(profile.parse_at(now))
    w = grades.windows()
    case = {"name": name, "input": {"written": written, "now": now, "grade": grade, "ticks": str(ticks),
                                    "windows": windows_json(w)}}
    case["expect"] = {"write_period": str(wp), "now_period": str(np_), "age": str(np_ - wp),
                      "state": grades.recall_state(grade, np_ - wp, ticks, w)}
    return case


def at_millis(ms):
    secs, rem = divmod(ms, 1000)
    return profile.format_millis((secs, rem * 1_000_000))


def build_windows():
    cases = []
    add = cases.append
    boundary = PERIOD_MS
    add(time_case("T9-written-before-the-boundary", at_millis(boundary - 1), at_millis(boundary), "thin"))
    add(time_case("T9-same-instant", at_millis(boundary - 1), at_millis(boundary - 1), "thin"))
    add(time_case("T9-period-zero-ends", "1970-01-01T00:00:00.000Z", at_millis(boundary - 1), "thin"))
    # The period boundary on or after 2026-12-07T00:00:00Z.
    day = profile.days_from_civil(2026, 12, 7) * DAY_MS
    edge = -(-day // PERIOD_MS) * PERIOD_MS
    add(time_case("T9-2026-written-before-the-boundary", at_millis(edge - 1), at_millis(edge), "thin"))
    add(time_case("T9-2026-written-at-the-boundary", at_millis(edge), at_millis(edge + PERIOD_MS - 1), "thin"))
    add(time_case("T9-2026-four-days-on", at_millis(edge), at_millis(edge + PERIOD_MS), "thin"))
    add(time_case("T9-2026-disputed-one-period-on", at_millis(edge - 1), at_millis(edge + PERIOD_MS - 1), "disputed"))
    add(time_case("T9-2026-disputed-two-periods-on", at_millis(edge - 1), at_millis(edge + PERIOD_MS), "disputed"))
    for age in (0, 1, 2):
        add(state_case(f"T10-thin-age-{age}", "thin", age))
    for age in (0, 1, 2, 3):
        add(state_case(f"T10-disputed-age-{age}", "disputed", age))
    for ticks in (0, 2, 3, 4):
        add(state_case(f"T10-established-ticks-{ticks}", "established", 30, ticks))
    add(state_case("T10-established-young", "established", 0))
    add(state_case("T10-durable-ticks-5", "durable", 40, 5))
    add(state_case("T10-durable-old", "durable", 1000))
    for age in (0, 1, 100):
        add(state_case(f"T10-collapsed-age-{age}", "collapsed", age))
    slow = {"thin_rolloff": 2, "disputed_expiry": 3, "fade_every": 5, "fade_out": 2}
    for grade, age, ticks in (("thin", 1, 0), ("thin", 2, 0), ("disputed", 2, 0), ("disputed", 3, 0),
                              ("established", 9, 1), ("established", 10, 2)):
        add(state_case(f"T10-other-windows-{grade}-{age}", grade, age, ticks, slow))
    zero = {"thin_rolloff": 0, "disputed_expiry": 0, "fade_every": 7, "fade_out": 0}
    for grade in ("thin", "disputed", "established", "durable"):
        add(state_case(f"T10-zero-windows-{grade}", grade, 0, 0, zero))
    add(state_case("T5-lifted-out-of-collapsed-at-age-1", "thin", 1))
    add(state_case("T20-negative-age", "thin", -1))
    for grade in ("collapsed", "durable"):
        add(state_case(f"T20-negative-age-{grade}", grade, -1))
    add(state_case("T20-negative-age-far", "established", -grades.SAFE_INT, 0))
    add(state_case("T20-demoted-at-age-5", "disputed", 5))
    add(state_case("T20-thin-from-age-3", "thin", 3))
    add(state_case("T22-disputed-at-write", "disputed", 0))
    add(state_case("T22-disputed-at-age-1", "disputed", 1))
    add(state_case("T22-disputed-at-age-2", "disputed", 2))
    add(state_case("T22-restored-thin-at-age-1", "thin", 1))
    named = by_name(cases)
    require(named["T10-thin-age-0"]["expect"]["state"] == "in"
            and named["T10-thin-age-1"]["expect"]["state"] == "rolled-off"
            and named["T10-disputed-age-1"]["expect"]["state"] == "in"
            and named["T10-disputed-age-2"]["expect"]["state"] == "expired",
            "T10: Thin in at 0 and out at 1; Disputed in at 1 and out at 2")
    require(named["T9-written-before-the-boundary"]["expect"]["state"] == "rolled-off",
            "T9: a Thin record written 1 ms before a boundary rolls off 1 ms after it")
    require(named["T20-negative-age"].get("error") == "negative-age", "T20: a negative age is an error")
    return envelope("section 5", cases)


# ---------------------------------------------------------------------------
# ladder.json: grade histories, fade ticks and the state over time


def ladder_case(name, write, spans, runs, series_to, w=None):
    w = grades.windows(w)
    case = {"name": name, "input": {
        "write_period": str(write), "spans": [{"age": str(a), "grade": g} for a, g in spans],
        "runs": [{"period": str(p), "grade": g} for p, g in runs], "series_to_age": str(series_to),
        "windows": windows_json(w)}}
    try:
        hist = grades.History(write, list(spans))
        out_runs = []
        before = 0
        last = None
        for p, g in runs:
            require(last is None or p >= last, f"{name}: runs in period order")
            last = p
            age = p - write
            if age >= 0:
                require(g in (hist.at_start(age), hist.at_start(age + 1)),
                        f"{name}: a run's grade is the history's at its period, or at the next")
            n = grades.ticks(hist, p, w)
            out_runs.append({"age": str(age), "ticks": str(n), "new_ticks": str(n - before),
                             "state": grades.recall_state(g, age, n, w)})
            before = n
        series = []
        for a in range(series_to + 1):
            g = hist.at_start(a)
            n = grades.ticks(hist, write + a, w)
            series.append({"age": str(a), "grade": g, "ticks": str(n), "state": grades.recall_state(g, a, n, w)})
    except grades.GradeError as err:
        case["error"] = err.code
    else:
        case["expect"] = {"runs": out_runs, "series": series}
    return case


W0 = 2_000  # a write period


def at(*ages, grade="established"):
    return [(W0 + a, grade) for a in ages]


def build_ladder():
    cases = []
    add = cases.append
    est = [(0, "established")]
    add(ladder_case("T11-established-from-write", W0, est, at(6, 7, 8, 13, 14, 15, 20, 21), 22))
    add(ladder_case("T11-established-during-age-7", W0, [(0, "thin"), (8, "established")],
                    [(W0 + 7, "established")] + at(14, 21, 27, 28), 28))
    add(ladder_case("T11-other-windows", W0, est, at(4, 5, 9, 10), 11,
                    {"thin_rolloff": 1, "disputed_expiry": 2, "fade_every": 5, "fade_out": 2}))
    add(ladder_case("T11-no-fade-window", W0, est, at(21, 70), 21,
                    {"thin_rolloff": 1, "disputed_expiry": 2, "fade_every": 0, "fade_out": 3}))
    add(ladder_case("T11-before-1970", -3, est, [(4, "established"), (11, "established"), (18, "established")], 21))
    add(ladder_case("T11-far-future", 0, est, [(grades.SAFE_INT, "established")], 0))
    add(ladder_case("T11-bad-history-empty", W0, [], at(7), 0))
    add(ladder_case("T11-bad-history-first-age", W0, [(1, "established")], at(7), 0))
    add(ladder_case("T11-bad-history-order", W0, [(0, "thin"), (5, "established"), (5, "durable")], at(7), 0))
    add(ladder_case("T12-durable-from-5-demoted-during-15", W0,
                    [(0, "established"), (5, "durable"), (16, "established")],
                    at(7, 14, grade="durable") + at(21, 28, 34, 35), 35))
    add(ladder_case("T12-demoted-during-age-13", W0,
                    [(0, "established"), (5, "durable"), (14, "established")], at(14, 21, 27, 28), 28))
    add(ladder_case("T12-faded-then-durable-then-demoted", W0,
                    [(0, "established"), (22, "durable"), (31, "established")],
                    at(21) + [(W0 + 21, "durable"), (W0 + 22, "durable"), (W0 + 30, "established")] + at(31, 35), 35))
    add(ladder_case("T13-no-run-at-age-7", W0, est, at(6, 8), 8))
    add(ladder_case("T13-no-run-for-100-periods", W0, est, at(0, 100), 0))
    add(ladder_case("T14-two-runs-one-period", W0, est, at(8, 8), 8))
    add(ladder_case("T14-thin-two-runs-one-period", W0, [(0, "thin")], at(1, 1, grade="thin"), 1))
    add(ladder_case("T10-thin-ladder", W0, [(0, "thin")], at(0, 1, 2, grade="thin"), 2))
    add(ladder_case("T10-collapsed-ladder", W0, [(0, "collapsed")], at(0, 7, 14, grade="collapsed"), 14))
    add(ladder_case("T10-durable-ladder", W0, [(0, "durable")], at(0, 7, 21, 70, grade="durable"), 21))
    add(ladder_case("T5-lifted-out-of-collapsed-during-age-1", W0, [(0, "collapsed"), (2, "thin")],
                    [(W0, "collapsed"), (W0 + 1, "thin")], 2))
    add(ladder_case("T22-disputed-ladder", W0, [(0, "disputed")], at(0, 1, 2, grade="disputed"), 2))
    add(ladder_case("T22-contradiction-retracted-during-age-1", W0, [(0, "disputed"), (2, "thin")],
                    [(W0, "disputed"), (W0 + 1, "thin")], 2))
    add(ladder_case("T20-run-before-the-write", W0, est, [(W0 - 1, "established")], 0))
    named = by_name(cases)

    def series(name):
        return {int(s["age"]): s for s in named[name]["expect"]["series"]}

    s = series("T11-established-from-write")
    tick_ages = [a for a in range(1, 23) if int(s[a]["ticks"]) > int(s[a - 1]["ticks"])]
    require(tick_ages == [7, 14, 21], "T11: ticks at 7, 14 and 21 and none at 6, 8, 13, 15 or 20")
    require(s[20]["state"] == "in" and s[21]["state"] == "faded", "T11: faded at 21, not 20")
    s = series("T12-durable-from-5-demoted-during-15")
    tick_ages = [a for a in range(1, 36) if int(s[a]["ticks"]) > int(s[a - 1]["ticks"])]
    require(tick_ages == [21, 28, 35] and s[34]["state"] == "in" and s[35]["state"] == "faded",
            "T12: Durable from 5 and demoted during 15 ticks at 21, 28 and 35, and fades at 35")
    runs = named["T13-no-run-at-age-7"]["expect"]["runs"]
    require([r["new_ticks"] for r in runs] == ["0", "1"], "T13: a period with no run still yields its tick")
    runs = named["T14-two-runs-one-period"]["expect"]["runs"]
    require([r["new_ticks"] for r in runs] == ["1", "0"] and runs[0]["state"] == runs[1]["state"],
            "T14: a second run in one period adds nothing")
    runs = named["T12-faded-then-durable-then-demoted"]["expect"]["runs"]
    require([r["state"] for r in runs] == ["faded", "in", "in", "faded", "faded", "faded"],
            "reading 3: a Durable record demoted with 3 ticks already is out at once")
    require(named["T20-run-before-the-write"].get("error") == "negative-age", "T20: a run before the write")
    require(named["T11-far-future"]["expect"]["runs"][0]["ticks"] == str(grades.SAFE_INT // 7),
            "the far run counts its ticks exactly")
    return envelope("section 6", cases)


# ---------------------------------------------------------------------------
# claims.json: the numbers the design quotes, and the readings' checks


def duration(age):
    """(earliest, latest) milliseconds from a write until the start of the
    period at that age: written in the last or the first millisecond of its
    period."""
    return age * PERIOD_MS - (PERIOD_MS - 1), age * PERIOD_MS


def build_claims():
    cases = []
    add = cases.append
    tally = {g: 0 for g in grades.COUNTED}
    for t in triples():
        tally[grades.counted_grade(t)] += 1
    require(tally == {"collapsed": 37, "thin": 19, "established": 7, "durable": 1}, f"grades over 64 triples: {tally}")
    add({"name": "claim-grades-over-64-triples", "input": {"triples": "all 64"},
         "expect": {"grade_counts": {g: str(n) for g, n in tally.items()}}})
    products = sorted({grades.product(t) for t in triples()}, key=lambda p: Fraction(*map(int, p.split("/"))))
    require(len(products) == 11, f"11 products, not {len(products)}")
    add({"name": "claim-11-products", "input": {"triples": "all 64"}, "expect": {"products": products}})
    scores = sorted({grades.score(t) for t in triples()})
    require(tuple(scores) == SCORES, f"the 24 scores, not {scores}")
    add({"name": "claim-24-scores", "input": {"triples": "all 64"}, "expect": {"scores": scores}})
    full = [list(t) for t in triples() if grades.score(t) == 336]
    require(full == [[3, 3, 3]] and 6 * 7 * 8 == 336 and max(scores) == 336, "the full score only at (3, 3, 3)")
    add({"name": "claim-full-score", "input": {"triples": "all 64"},
         "expect": {"score": 336, "display": [6, 7, 8], "only_at": full}})
    example = {name: want for name, _, _, want in example_moments()}
    add({"name": "claim-design-5-example", "input": {"cases": "scores.json T7"},
         "expect": {"scores": list(example.values())}})
    tiers = {g: grades.tier(g) for g in grades.GRADES}
    require(list(tiers.values()) == [None, 1, 1, 2, 3], "recall tiers none, 1, 1, 2, 3")
    add({"name": "claim-recall-tiers", "input": {"grades": list(grades.GRADES)}, "expect": {"tiers": tiers}})
    steps = {g: grades.step_down(g) for g in reversed(grades.GRADES)}
    require(list(steps.values()) == ["established", "disputed", "thin", "collapsed", "collapsed"],
            "the demotion order")
    add({"name": "T15-order", "input": {"grades": list(reversed(grades.GRADES))}, "expect": {"one_step_down": steps}})
    params = {name: DECAY.params[name][1] for name in grades.WINDOW_NAMES}
    require(params == grades.WINDOWS, f"rules/decay.toml's windows are {params}")
    require(DECAY.params["period_secs"][1] == profile.PERIOD_SECS == 4 * profile.DAY_SECS == 345_600,
            "a period is 345,600 seconds, four days, in the decay set and the profile")
    add({"name": "claim-windows", "input": {"set": DECAY.id},
         "expect": {"hash": DECAY.hash, "windows": windows_json(grades.WINDOWS), "period_millis": str(PERIOD_MS)}})
    add({"name": "claim-standing-set", "input": {"set": STANDING.id}, "expect": {"hash": STANDING.hash}})
    for name, age, earliest, latest in (("thin-rolls-off-within-4-days", 1, 1, 4 * DAY_MS),
                                        ("disputed-expires-4-to-8-days-after", 2, 4 * DAY_MS + 1, 8 * DAY_MS),
                                        ("faded-80-to-84-days-after", 21, 80 * DAY_MS + 1, 84 * DAY_MS)):
        require(duration(age) == (earliest, latest), f"{name}: {duration(age)}")
        add({"name": f"claim-{name}", "input": {"age": str(age)},
             "expect": {"earliest_millis": str(earliest), "latest_millis": str(latest)}})
    require(3 * grades.WINDOWS["fade_every"] == 21, "the third tick falls at age 21")
    values = sorted({grades.intact_count(list(c[:4]), c[4], c[5])
                     for c in itertools.product((True, False), repeat=6)})
    require(values == [0, 4, 5, 6], f"reading 8: the intact count is 0, 4, 5 or 6, not {values}")
    add({"name": "claim-reading-8-intact-values",
         "input": {"checks": "each of the four passed or failed", "labels": "provenance and capture path each "
                                                                             "present or missing"},
         "expect": {"intact_counts": [str(v) for v in values], "levels": sorted({grades.level(v) for v in values})}})
    for n in (16, 17, 1000):
        c = {"intact": 6, "linked": n, "constraint": 3, "adaptation": 3}
        add({"name": f"claim-reading-7-linked-{n}", "input": {"counts": counts_json(c)},
             "expect": {"linked_count": str(n), "levels": list(grades.levels(c))}})
    add({"name": "T21-no-floats", "input": {"source": "crates/pneuma-grade/src", "types": ["f32", "f64"]},
         "expect": {"found": []}})
    return envelope("Claims", cases)


# ---------------------------------------------------------------------------
# needs.json: what a record's counts still lack for a named grade


def needs_case(name, c, target):
    case = {"name": name, "input": {"counts": counts_json(c), "target": target}}
    try:
        n = grades.needs(c, target)
    except grades.GradeError as err:
        case["error"] = err.code
        return case
    case["expect"] = {"grade": grades.counted_grade(grades.levels(c)),
                      "more_counts": {part: str(n[part]) for part in grades.NEEDS},
                      "total_count": str(grades.needs_total(n)),
                      "persons_acts": grades.needs_persons_acts(n),
                      "reached": grades.counted_grade(grades.levels(grades.with_needs(c, n)))}
    return case


def counts_of(intact, linked, constraint, adaptation):
    return {"intact": intact, "linked": linked, "constraint": constraint, "adaptation": adaptation}


def least(reaches, most=6):
    """The fewest items, 0 to most, of which reaches is true, found by
    trying each number in turn: a search that shares no code with
    grades.needs."""
    for more in range(most + 1):
        if reaches(more):
            return more
    return None


def needs_properties():
    """What section 11.4 claims of grades.needs, over small counts.

    One count at a time, against a search that tries each number of items
    in turn; then every count from 0 to 7 of the four with every target:
    the items given are enough, one fewer of any part never is, a record
    already at the target needs nothing, and the counts read are left as
    they were."""
    order = grades.COUNTED.index
    for target in grades.COUNTED:
        t = order(target)
        for count in range(10):
            want = least(lambda more: grades.level(count + more) >= t)
            for name in ("intact", "linked"):
                c = counts_of(6, 6, 3, 3)
                c[name] = count
                require(grades.needs(c, target)[name] == want,
                        f"needs: {name} {count} to {target} takes {want} more")
        for constraint, adaptation in itertools.product(range(10), repeat=2):
            n = grades.needs(counts_of(6, 6, constraint, adaptation), target)
            enough = [(dc, da) for dc, da in itertools.product(range(8), repeat=2)
                      if grades.level(grades.constraint_and_adaptation(constraint + dc, adaptation + da)) >= t]
            fewest = min(dc + da for dc, da in enough)
            where = f"needs: constraint {constraint}, adaptation {adaptation} to {target}"
            require(n["constraint"] + n["adaptation"] + n["either"] == fewest, f"{where} takes {fewest} more")
            for dc, da in enough:
                if dc + da == fewest:
                    require(dc >= n["constraint"] and da >= n["adaptation"],
                            f"{where}: {dc} and {da} more are enough without the halves it names")
            for dc in range(n["either"] + 1):
                split = (n["constraint"] + dc, n["adaptation"] + n["either"] - dc)
                require(split in enough, f"{where}: {split} more are not enough")
    for values in itertools.product(range(8), repeat=4):
        c = counts_of(*values)
        before = dict(c)
        grade = grades.counted_grade(grades.levels(c))
        totals = []
        for target in grades.COUNTED:
            n = grades.needs(c, target)
            require(c == before and grades.counted_grade(grades.levels(c)) == grade,
                    f"needs changed the counts or the grade at {before}")
            total = grades.needs_total(n)
            totals.append(total)
            require((total == 0) == (order(grade) >= order(target)),
                    f"needs: {c} is {grade}, and {total} more for {target}")
            reached = grades.counted_grade(grades.levels(grades.with_needs(c, n)))
            require(order(reached) >= order(target), f"needs: {c} with {n} is {reached}, not {target}")
            for part in grades.NEEDS:
                if n[part]:
                    fewer = grades.with_needs(c, dict(n, **{part: n[part] - 1}))
                    got = grades.counted_grade(grades.levels(fewer))
                    require(order(got) < order(target), f"needs: {c} reaches {target} with one {part} item fewer")
        require(totals == sorted(totals), f"needs: a higher target takes fewer items at {c}")
    kinds = grades.needs_kinds(dict.fromkeys(grades.NEEDS, 1))
    require([k for part in grades.COUNTS for k in kinds[part]] == [k for k, _ in grades.ITEMS]
            and kinds["either"] == kinds["constraint"] + kinds["adaptation"],
            "needs: every kind fills its own count, and either half's kinds fill either")
    require(grades.needs_persons_acts(dict.fromkeys(grades.NEEDS, 1)) == list(grades.PERSONS_ACTS)
            and all(dict(grades.ITEMS)[k] == "adaptation" for k in grades.PERSONS_ACTS),
            "needs: the person's acts are adaptation kinds")


def build_needs():
    cases = []
    add = cases.append
    # N1: a prompt graded as a reply is (docs/decisions.md, 2026-12-23), with
    # its six checks, its three links and its setting and next prompt, and no
    # transcript copy; and a chat's first prompt, one link and no next prompt.
    prompt, first = counts_of(6, 3, 0, 2), counts_of(6, 2, 0, 1)
    for target in ("thin", "established", "durable"):
        add(needs_case(f"N1-prompt-no-transcript-copy-to-{target}", prompt, target))
    add(needs_case("N1-first-prompt-no-transcript-copy-to-thin", first, "thin"))
    n = grades.needs(prompt, "thin")
    require(grades.counted_grade(grades.levels(prompt)) == "collapsed" and grades.needs_total(n) == 1
            and n["constraint"] == 1, "N1: a prompt with no transcript copy needs one constraint item for Thin")
    require(grades.needs(first, "thin") == n, "N1: a first prompt with no transcript copy needs the same one")
    # N2: a reply with 3 linked items, 1 constraint item and 2 adaptation items.
    reply = counts_of(6, 3, 1, 2)
    for target in grades.COUNTED:
        add(needs_case(f"N2-reply-3-1-2-to-{target}", reply, target))
    n = grades.needs(reply, "durable")
    require(n == {"intact": 0, "linked": 3, "constraint": 0, "adaptation": 0, "either": 3},
            f"N2: the reply needs 3 linked items and 3 of either half for Durable, not {n}")
    # N3: design 5's example, each moment to the grade above it.
    moments = {name: {f: len(items[f]) for f in grades.COUNTS} for name, items, _, _ in example_moments()}
    for name, target in (("T7-written", "established"), ("T7-written", "durable"),
                         ("T7-next-prompt", "durable"), ("T7-three-quoting-turns", "durable"),
                         ("T7-first-turn-next-prompt", "established"),
                         ("T7-first-turn-three-quoting-turns", "durable")):
        add(needs_case(f"N3-{name[3:]}-to-{target}", moments[name], target))
    n = grades.needs(moments["T7-written"], "established")
    require(grades.needs_total(n) == n["either"] == 1 and "next-prompt" in grades.needs_persons_acts(n)
            and grades.with_needs(moments["T7-written"], n)["constraint"] + moments["T7-written"]["adaptation"]
            == moments["T7-next-prompt"]["constraint"] + moments["T7-next-prompt"]["adaptation"],
            "N3: the written turn needs one item of either half, which the next prompt is")
    require(grades.needs(moments["T7-first-turn-next-prompt"], "established")
            == {"intact": 0, "linked": 1, "constraint": 0, "adaptation": 0, "either": 0},
            "N3: a first turn after its next prompt needs one link")
    # N4: the two halves, with intact and linked full.
    edge = (0, 1, 2, 3, 5, 6)
    for target in ("thin", "established", "durable"):
        for constraint, adaptation in itertools.product(edge, repeat=2):
            add(needs_case(f"N4-{target}-constraint-{constraint}-adaptation-{adaptation}",
                           counts_of(6, 6, constraint, adaptation), target))
    # N5: one count short, the others full: intact at reading 8's values.
    for target in ("thin", "established", "durable"):
        for intact in (0, 4, 5, 6):
            add(needs_case(f"N5-{target}-intact-{intact}", counts_of(intact, 6, 3, 3), target))
        for linked in edge:
            add(needs_case(f"N5-{target}-linked-{linked}", counts_of(6, linked, 3, 3), target))
    # N6: the ends: nothing at all, a target of Collapsed, and the widest counts.
    nothing, most = counts_of(0, 0, 0, 0), grades.MAX_COUNT
    add(needs_case("N6-nothing-to-collapsed", nothing, "collapsed"))
    add(needs_case("N6-nothing-to-durable", nothing, "durable"))
    add(needs_case("N6-widest-to-durable", counts_of(most, most, most, most), "durable"))
    add(needs_case("N6-widest-no-constraint-to-durable", counts_of(most, most, 0, most), "durable"))
    require(grades.needs_total(grades.needs(nothing, "durable")) == 18
            and grades.needs_total(grades.needs(nothing, "collapsed")) == 0,
            "N6: nothing at all needs 18 items for Durable and none for Collapsed")
    # N7: Disputed is no count's grade, so no count is short of it.
    add(needs_case("N7-refused-disputed-target", reply, "disputed"))
    require(cases[-1].get("error") == "not-counted", "N7: a target of Disputed is refused")
    # N8: the kinds that fill each need, and those only the person's later acts give.
    every = dict.fromkeys(grades.NEEDS, 1)
    kinds = grades.needs_kinds(every)
    add({"name": "N8-kinds", "input": {"needs": list(grades.NEEDS)},
         "expect": {"kinds": kinds,
                    "persons_acts": {part: [k for k in kinds[part] if k in grades.PERSONS_ACTS]
                                     for part in grades.NEEDS}}})
    return envelope("section 11", cases)


# ---------------------------------------------------------------------------
# Properties, removal and errors, over everything built


def properties():
    """The plan's three properties (foundation 5.3), over small inputs."""
    order = grades.GRADES.index
    for c in itertools.product(range(8), repeat=4):
        base = dict(zip(("intact", "linked", "constraint", "adaptation"), c))
        g = order(grades.counted_grade(grades.levels(base)))
        for f in base:
            more = dict(base, **{f: base[f] + 1})
            require(order(grades.counted_grade(grades.levels(more))) >= g, f"an item lowered the grade at {base}")
    for t in triples():
        for cap, contradicted in itertools.product((False, True), repeat=2):
            con = [("n", "t")] if contradicted else []
            plain = Scenario(one(t, cap), contradicts=con)
            superseded = Scenario(one(t, cap), supersedes=[("s", "t")], contradicts=con)
            counted = grades.counted_grade(t)
            a = grades.final_grade(counted, plain.standing("t")[1])["grade"]
            b = grades.final_grade(counted, superseded.standing("t")[1])["grade"]
            require(order(b) <= order(a), f"a standing supersession raised {t} cap={cap} from {a} to {b}")
    w = grades.windows()
    for grade in grades.GRADES:
        hist = grades.History(0, [(0, grade)])
        out = False
        for age in range(60):
            state = grades.recall_state(grade, age, grades.ticks(hist, age, w), w)
            require(not (out and state == "in"), f"{grade}: back in recall at age {age}")
            out = out or state != "in"


def removal(final, windows, ladder):
    """Removing any one final step or window rule changes some case."""
    for step in grades.FINAL_STEPS:
        require(any(final_result(c, step) != final_result(c) for c in final["cases"]),
                f"removing final step {step} changes no case")
    for rule in grades.WINDOW_RULES:
        require(any(window_result(c, rule) != window_result(c) for c in windows["cases"] + ladder["cases"]),
                f"removing window rule {rule} changes no case")


def final_result(case, without=None):
    i = case["input"]
    counted = i.get("counted") or grades.counted_grade(i["levels"])
    return final_expect(counted, i["standing"], without)


def window_result(case, without=None):
    i = case["input"]
    w = grades.windows(i["windows"])
    try:
        if "spans" in i:
            hist = grades.History(int(i["write_period"]), [(int(s["age"]), s["grade"]) for s in i["spans"]])
            out = []
            for r in i["runs"]:
                n = grades.ticks(hist, int(r["period"]), w, without)
                out.append((n, grades.recall_state(r["grade"], int(r["period"]) - hist.write, n, w, without)))
            for a in range(int(i["series_to_age"]) + 1):
                n = grades.ticks(hist, hist.write + a, w, without)
                out.append((n, grades.recall_state(hist.at_start(a), a, n, w, without)))
            return out
        if "written" in i:
            age = int(case["expect"]["age"])
        else:
            age = int(i["age"])
        return grades.recall_state(i["grade"], age, int(i["ticks"]), w, without)
    except grades.GradeError as err:
        return err.code


def errors(files):
    seen = {c["error"] for f in files.values() for c in f["cases"] if "error" in c}
    require(seen == set(grades.ERRORS), f"error codes no case gives: {set(grades.ERRORS) - seen}")


# ---------------------------------------------------------------------------
# What the contract's tables say


def table_rows(markdown, first):
    """The rows of the first table whose header's first cell is first."""
    lines = markdown.splitlines()
    for i, line in enumerate(lines):
        if line.lstrip().startswith("|") and cells(line)[0] == first:
            rows = []
            for row in lines[i + 2:]:
                if not row.lstrip().startswith("|"):
                    break
                rows.append(cells(row))
            return rows
    return None


def code(cell):
    m = re.fullmatch(r"`([^`]+)`", cell)
    return m.group(1) if m else None


def reading_grades(name):
    """The final grade of a final.json case under each of READINGS."""
    sc, target = SCENARIOS[name]
    levels, _ = sc.records[target]
    out = []
    for r in READINGS:
        result = final_expect(grades.counted_grade(levels), sc.standing(target, r)[1])
        out.append(result["expect"]["grade"] if "expect" in result else result["error"])
    return out


# ---------------------------------------------------------------------------
# What the contract's "Claims" table says

CLAIMS = "Claim (design 5 unless named)"
WORDS = ("zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine")
NTH = ("", "first", "second", "third", "fourth", "fifth")
SAME = "the same"
DECAY_SOURCE = "`rules/decay.toml`'s parameters, and the profile's period"


class Unread(Exception):
    """A cell of the Claims table that does not read as its claim does."""


def holes(cell, template):
    """What a cell has where the template has {}."""
    m = re.fullmatch("(.+?)".join(re.escape(part) for part in template.split("{}")), cell)
    if m is None:
        raise Unread(f"expected `{template}`, each {{}} a value, not `{cell}`")
    return list(m.groups())


def number(text):
    """A whole number as the table writes one: 345,600 or 16."""
    if not re.fullmatch(r"\d+|\d{1,3}(,\d{3})+", text):
        raise Unread(f"expected a number, not `{text}`")
    return int(text.replace(",", ""))


def numbers(texts):
    return [number(t) for t in texts]


def worded(text, words=WORDS):
    """A number written as a word: four, or third."""
    if text not in words or not text:
        raise Unread(f"expected a number in words, not `{text}`")
    return words.index(text)


def claim_checks(files):
    """One reader for each row of the Claims table, in the table's order.
    Each takes the row's three cells and gives (what, the contract's value,
    the build's value) for everything the row states. The build's values are
    the fresh cases': claims.json's, T1 and T2 of levels.json for the bands
    and the exact values, T7 of scores.json for the example's grades."""
    claims = by_name(files["claims.json"]["cases"])
    levels = files["levels.json"]["cases"]
    scores = files["scores.json"]["cases"]
    full = claims["claim-full-score"]["expect"]
    windows = claims["claim-windows"]["expect"]
    period = int(windows["period_millis"])

    def confirmed(verdict):
        return [("the verdict", verdict, "Confirmed")]

    def bands(claim, recomputed, verdict):
        h = holes(claim, "Bands {}, {}, {}, {}; exact values {}, {}, {}, {}")
        counts = {int(c["input"]["count"]): c["expect"]["level"] for c in levels if c["name"].startswith("T2-")}
        starts = {}
        for count in sorted(counts):
            starts.setdefault(counts[count], count)
        built = []
        for level in sorted(starts):
            lo = starts[level]
            # A band's first count is fixed only when T2 has the count below it too.
            if lo and lo - 1 not in counts:
                built.append(f"no T2 case at {lo - 1}")
            elif level + 1 not in starts:
                built.append(f"{lo} or more")
            else:
                hi = starts[level + 1] - 1
                built.append(str(lo) if hi == lo else f"{lo}-{hi}")
        exact = {tuple(c["input"]["levels"]): c["expect"]["product"] for c in levels if c["name"].startswith("T1-")}
        top = max(starts)
        values = [str(Fraction(exact[(level, top, top)])) for level in sorted(starts)]
        named = re.findall(r"`([^`]+)`", recomputed)
        return [("the bands", h[:4], built), ("the exact values", h[4:], values),
                ("the reference's functions named", [n for n in named if callable(getattr(grades, n, None))],
                 ["level", "product"])] + confirmed(verdict)

    def tally(claim, recomputed, verdict):
        h = holes(claim, "The lowest level sets the grade; over {} triples {}, {}, {} and {} (foundation 3.3)")
        built = [int(n) for n in claims["claim-grades-over-64-triples"]["expect"]["grade_counts"].values()]
        return [("the triples", number(h[0]), sum(1 for c in levels if c["name"].startswith("T1-"))),
                ("the claim's tally", numbers(h[1:]), built),
                ("the tally recomputed", numbers(holes(recomputed, "{}, {}, {}, {}")), built)] + confirmed(verdict)

    def products(claim, recomputed, verdict):
        h = holes(claim, "{} distinct products over {} triples (foundation 3.3)")
        built = claims["claim-11-products"]["expect"]["products"]
        listed = re.findall(r'`"([^`"]+)"`', recomputed)
        if recomputed != ", ".join(f'`"{p}"`' for p in listed):
            raise Unread(f"expected the products, each as `\"n/d\"`, not `{recomputed}`")
        return [("the number of products", number(h[0]), len(built)),
                ("the triples", number(h[1]), sum(1 for c in levels if c["name"].startswith("T1-"))),
                ("the products", listed, built)] + confirmed(verdict)

    def score_values(claim, recomputed, verdict):
        built = len(claims["claim-24-scores"]["expect"]["scores"])
        return [("the number of scores", number(holes(claim, "The {} possible scores (foundation 5.3, T1)")[0]), built),
                ("the number recomputed", number(holes(recomputed, SAME + " {}")[0]), built)] + confirmed(verdict)

    def full_score(claim, recomputed, verdict):
        h = numbers(holes(claim, "The full score, {} × {} × {} = {}, only when all three levels are {}"))
        at = numbers(holes(recomputed, "only at ({}, {}, {})"))
        return [("the display values", h[:3], full["display"]), ("the full score", h[3], full["score"]),
                ("the triples at the full score", [[h[4]] * 3], full["only_at"]),
                ("the triples recomputed", [at], full["only_at"])] + confirmed(verdict)

    def example(claim, recomputed, verdict):
        h = holes(claim, "The example: {} {}, {} {}, {} at the full score; a first turn {} {}, then {} {}")
        moments = [c["expect"] for c in scores if c["name"].startswith("T7-")]
        written = [[h[0].lower(), number(h[1])], [h[2].lower(), number(h[3])], [h[4].lower(), full["score"]],
                   [h[5].lower(), number(h[6])], [h[7].lower(), number(h[8])]]
        return [("the example's grades and scores", written, [[m["grade"], m["score"]] for m in moments]),
                ("the scores recomputed", numbers(holes(recomputed, "{}, {}, {}, {}, {}")),
                 claims["claim-design-5-example"]["expect"]["scores"])] + confirmed(verdict)

    def tiers(claim, recomputed, verdict):
        h = holes(claim, "Recall tiers: {}, {}, {}, {}, {}")
        return [("the tiers", [None if t == "none" else number(t) for t in h],
                 list(claims["claim-recall-tiers"]["expect"]["tiers"].values())),
                ("the tiers recomputed", recomputed, SAME)] + confirmed(verdict)

    def order(claim, recomputed, verdict):
        h = [g.lower() for g in holes(claim, "The order {}, {}, {}, {}, {}, one step in all")]
        steps = claims.get(code(recomputed), {"expect": {}})["expect"].get("one_step_down", {})
        return [("the order", h, list(steps)),
                ("one step down from each", h[1:] + h[-1:], list(steps.values()))] + confirmed(verdict)

    def period_and_windows(claim, recomputed, verdict):
        h = holes(claim, "A period is {} s, {} days; windows {}, {}, every {} and {} ticks")
        return [("the period in seconds", number(h[0]) * 1000, period),
                ("the period in days", worded(h[1]) * DAY_MS, period),
                ("the windows", numbers(h[2:]), [windows["windows"][n] for n in grades.WINDOW_NAMES]),
                ("where the windows are read", recomputed, DECAY_SOURCE)] + confirmed(verdict)

    def span(name):
        e = claims[name]["expect"]
        return int(e["earliest_millis"]), int(e["latest_millis"])

    def thin(claim, recomputed, verdict):
        earliest, latest = span("claim-thin-rolls-off-within-4-days")
        ms, days = numbers(holes(recomputed, "{} ms to {} days"))
        within = number(holes(claim, 'Thin rolls off "within {} days of its write"')[0])
        return [("the days of the claim", within * DAY_MS, latest),
                ("the span recomputed", [ms, days * DAY_MS], [earliest, latest])] + confirmed(verdict)

    def disputed(claim, recomputed, verdict):
        earliest, latest = span("claim-disputed-expires-4-to-8-days-after")
        h = numbers(holes(claim, 'Disputed expires "{} to {} days after its write"'))
        days, ms, last = numbers(holes(recomputed, "{} days and {} ms to {} days"))
        return [("the days of the claim", h, [earliest // DAY_MS, latest // DAY_MS]),
                ("the span recomputed", [days * DAY_MS + ms, last * DAY_MS], [earliest, latest])] + confirmed(verdict)

    def faded(claim, recomputed, verdict):
        name = "claim-faded-80-to-84-days-after"
        earliest, latest = span(name)
        h = numbers(holes(claim, 'Established leaves recall "{} to {} days after its write if established from it"'))
        r = holes(recomputed, "{} days and {} ms to {} days (the {} tick at age {})")
        days, ms, last = numbers(r[:3])
        w = windows["windows"]
        return [("the days of the claim", h, [earliest // DAY_MS, latest // DAY_MS]),
                ("the span recomputed", [days * DAY_MS + ms, last * DAY_MS], [earliest, latest]),
                ("the tick that fades", worded(r[3], NTH), w["fade_out"]),
                ("its age", number(r[4]), w["fade_out"] * w["fade_every"]),
                ("the age of the claim's case", number(r[4]), int(claims[name]["input"]["age"]))] + confirmed(verdict)

    def intact(claim, recomputed, verdict):
        e = claims["claim-reading-8-intact-values"]["expect"]
        h = holes(claim, "Intact is {}, {}, {} or {} (reading 8)")
        r = holes(recomputed, "those {}, at levels {}, {} and {}")
        never = number(holes(verdict, "Confirmed, so intact is never level {}")[0])
        counts = [int(n) for n in e["intact_counts"]]
        reached = {grades.level(n) for n in range(max(counts) + 1)}
        return [("the intact counts", numbers(h), counts), ("how many", worded(r[0]), len(counts)),
                ("their levels", numbers(r[1:]), e["levels"]),
                ("the level intact never has", [never], sorted(reached - set(e["levels"])))]

    def linked(claim, recomputed, verdict):
        cap = number(holes(claim, "The linked count is not capped at {} (reading 7)")[0])
        r = numbers(holes(recomputed, "{}, {} and {} kept, each level {}"))
        kept = [c["expect"] for c in claims.values() if c["name"].startswith("claim-reading-7-linked-")]
        place = grades.FACTORS.index("linked")
        return [("the cap the claim names", cap, min(int(e["linked_count"]) for e in kept)),
                ("the counts kept", r[:3], [int(e["linked_count"]) for e in kept]),
                ("the level of each", [r[3]] * len(kept), [e["levels"][place] for e in kept])] + confirmed(verdict)

    return (bands, tally, products, score_values, full_score, example, tiers, order, period_and_windows, thin,
            disputed, faded, intact, linked)


def claim_problems(markdown, files):
    """What the Claims table states that the build does not give."""
    rows = table_rows(markdown, CLAIMS)
    if rows is None:
        return [f"no table headed {CLAIMS}"]
    checks = claim_checks(files)
    out = []
    if len(rows) != len(checks):
        out.append(f"the Claims table has {len(rows)} rows; the generator recomputes {len(checks)} claims")
    for n, (row, check) in enumerate(zip(rows, checks), 1):
        where = f"the Claims table's row {n}"
        if len(row) != 3:
            out.append(f"{where}: expected three cells")
            continue
        try:
            stated = check(*row)
        except Unread as err:
            out.append(f"{where}: {err}")
            continue
        for what, written, built in stated:
            if written != built:
                out.append(f"{where}, {what}: the contract says {written!r}; the build gives {built!r}")
    return out


def need_problems(markdown):
    """What section 1.1's and section 11.2's tables say that the reference
    does not: every item kind with its count, and each need with the kinds
    that fill it and those only the person's later acts give."""
    out = []
    rows = table_rows(markdown, "Factor")
    if rows is None:
        out.append("no table headed Factor (section 1.1)")
    else:
        listed = [(code(r[1]), r[0]) for r in rows if len(r) > 1]
        if listed != list(grades.ITEMS):
            out.append(f"section 1.1's table lists {listed}; the reference's ITEMS is {list(grades.ITEMS)}")
    rows = table_rows(markdown, "Need")
    if rows is None:
        return out + ["no table headed Need (section 11.2)"]
    kinds = grades.needs_kinds(dict.fromkeys(grades.NEEDS, 1))
    want = [[part, kinds[part], [k for k in kinds[part] if k in grades.PERSONS_ACTS]] for part in grades.NEEDS]
    listed = [[code(r[0])] + [re.findall(r"`([^`]+)`", cell) for cell in r[1:3]] for r in rows if len(r) > 2]
    if listed != want:
        out.append(f"section 11.2's table lists {listed}; the reference gives {want}")
    return out


def contract_problems(markdown, files):
    out = need_problems(markdown)
    rows = table_rows(markdown, "Vector case")
    if rows is None:
        out.append("no table headed Vector case (section 4.4)")
    else:
        want = []
        for name in SCENARIOS:
            got = reading_grades(name)
            if len(set(got)) > 1:
                want.append([name] + got)
        listed = [[code(c) for c in r[:4]] for r in rows]
        if listed != want:
            out.append(f"section 4.4's table lists {listed}; the readings change {want}")
    rows = table_rows(markdown, "Part")
    final = by_name(files["final.json"]["cases"])
    timed = by_name(files["windows.json"]["cases"] + files["ladder.json"]["cases"])
    if rows is None:
        out.append("no table headed Part")
    else:
        parts = [code(r[0]) for r in rows]
        if parts != list(grades.FINAL_STEPS + grades.WINDOW_RULES):
            out.append(f"the Part table lists {parts}; the reference's parts are "
                       f"{list(grades.FINAL_STEPS + grades.WINDOW_RULES)}")
        for r in rows:
            part, case = code(r[0]), code(r[3]) if len(r) > 3 else None
            if part in grades.FINAL_STEPS:
                c = final.get(case)
                if c is None or final_result(c, part) == final_result(c):
                    out.append(f"the Part table's {part}: removing it does not change {case}")
            elif part in grades.WINDOW_RULES:
                c = timed.get(case)
                if c is None or window_result(c, part) == window_result(c):
                    out.append(f"the Part table's {part}: removing it does not change {case}")
    rows = table_rows(markdown, "Code")
    every = {c["name"]: c for f in files.values() for c in f["cases"]}
    if rows is None:
        out.append("no table headed Code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(grades.ERRORS):
            out.append(f"the Code table lists {got}; the reference's ERRORS is {list(grades.ERRORS)}")
        for r in rows:
            name = code(r[2]) if len(r) > 2 else None
            if name not in every or every[name].get("error") != code(r[0]):
                out.append(f"the Code table's {r[0]}: case {name} does not give it")
    return out + claim_problems(markdown, files)


def build():
    try:
        files = {"levels.json": build_levels(), "scores.json": build_scores(), "final.json": build_final(),
                 "windows.json": build_windows(), "ladder.json": build_ladder(), "claims.json": build_claims(),
                 "needs.json": build_needs()}
        properties()
        needs_properties()
        removal(files["final.json"], files["windows.json"], files["ladder.json"])
        errors(files)
        return files
    except Failed as err:
        raise SystemExit(f"grades: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "grades", build, errors=grades.ERRORS, decimal_members=DECIMALS,
                      contract_checks=contract_problems))
