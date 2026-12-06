"""The rule engine's reference and generator (docs/contracts/reason.md)."""

import contextlib
import io
import itertools
import shutil
import tempfile
import unittest
from dataclasses import replace
from pathlib import Path
from unittest import mock

import make_reason_vectors as gen
from ref import ROOT, cases, reason, run

CONTRACT = ROOT / "docs" / "contracts" / "reason.md"
BUILT = {}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def load(lines):
    return reason.parse_toml(gen.text(lines))


def rows(text, letter):
    """{case id: cells} for the case table rows of one letter."""
    out = {}
    for line in text.splitlines():
        cells = cases.cells(line) if line.startswith("|") else []
        if cells and cells[0][:1] == letter and cells[0][1:].isdigit():
            out[cells[0]] = cells
    return out


class Contract(unittest.TestCase):
    def setUp(self):
        self.text = CONTRACT.read_text(encoding="utf-8")
        self.ids = cases.case_ids(self.text)

    def test_the_tables_name_x1_to_x22_and_a_case_per_lint(self):
        for n in range(1, 23):
            self.assertIn(f"X{n}", self.ids)
        for n in range(1, len(reason.LINTS) + 1):
            self.assertIn(f"L{n}", self.ids)

    def test_each_lint_row_names_its_lint_in_all_order(self):
        found = rows(self.text, "L")
        for n, lint in enumerate(reason.LINTS, 1):
            with self.subTest(lint):
                self.assertEqual(found[f"L{n}"][-1], f"`{lint}`")

    def test_each_load_and_fact_code_has_its_row(self):
        found = rows(self.text, "P")
        for n, code in enumerate(reason.LOAD_ERRORS, 1):
            self.assertEqual(found[f"P{n}"][-1], f"`{code}`")
        first = len(reason.LOAD_ERRORS) + 3
        for n, code in enumerate(reason.FACT_ERRORS, first):
            self.assertEqual(found[f"P{n}"][-1], f"`{code}`")

    def test_every_id_has_a_vector_case(self):
        names = [c["name"] for f in build().values() for c in f["cases"]]
        self.assertEqual(cases.uncovered(self.ids, names), [])


class Coverage(unittest.TestCase):
    """--check against the real contract, in a throwaway tree."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "docs" / "contracts").mkdir(parents=True)
        self.contract = self.root / "docs" / "contracts" / "reason.md"
        shutil.copyfile(CONTRACT, self.contract)

    def tearDown(self):
        self.tmp.cleanup()

    def main(self, argv, files=None):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = run.main(argv, "reason", lambda: files or build(), root=self.root, errors=())
        return status, err.getvalue()

    def without(self, case_id):
        """The build less every case that covers one id."""
        out = {}
        for rel, value in build().items():
            kept = [c for c in value["cases"] if not cases.covers(case_id, c["name"])]
            out[rel] = {**value, "cases": kept}
        return out

    def test_write_then_check_passes(self):
        self.assertEqual(self.main([])[0], 0)
        self.assertEqual(self.main(["--check"]), (0, "reason: 2 vector files match a fresh run\n"))

    def test_an_x_case_with_no_vector_fails_check(self):
        self.main([])
        for case_id in ("X3", "X12", "X22"):
            with self.subTest(case_id):
                status, err = self.main(["--check"], self.without(case_id))
                self.assertEqual(status, 1)
                self.assertIn(f"docs/contracts/reason.md: case {case_id} has no vector case", err)

    def test_a_lint_with_no_vector_fails_check(self):
        self.main([])
        for case_id in ("L1", "L5", "L12"):
            with self.subTest(case_id):
                status, err = self.main(["--check"], self.without(case_id))
                self.assertEqual(status, 1)
                self.assertIn(f"docs/contracts/reason.md: case {case_id} has no vector case", err)

    def test_a_case_added_to_the_contract_fails_check(self):
        self.main([])
        text = CONTRACT.read_text(encoding="utf-8")
        for row, case_id in (("| X24 | ", "X99"), ("| L13 | ", "L99")):
            with self.subTest(case_id):
                line = next(line for line in text.splitlines() if line.startswith(row))
                self.contract.write_text(text.replace(line, line + f"\n| {case_id} | more | more |"),
                                         encoding="utf-8")
                status, err = self.main(["--check"])
                self.assertEqual(status, 1)
                self.assertIn(f"case {case_id} has no vector case", err)

    def test_the_committed_vectors_match_a_fresh_run(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = run.main(["--check"], "reason", build, errors=())
        self.assertEqual(status, 0, err.getvalue())


class Generator(unittest.TestCase):
    """The build asserts the cases before it writes anything."""

    def assertFails(self, message, **patches):
        patches.setdefault("SHUFFLES", 1)
        with contextlib.ExitStack() as stack:
            for name, value in patches.items():
                stack.enter_context(mock.patch.object(gen, name, value))
            with self.assertRaises(SystemExit) as caught:
                gen.build()
        self.assertIn(message, str(caught.exception.code))

    def case(self, name):
        return next(c for c in gen.CASES if c[0] == name)

    def replaced(self, name, claims):
        return [c[:5] + (claims,) if c[0] == name else c for c in gen.CASES]

    def test_a_wrong_held_claim_fails(self):
        claims = {**self.case("X3")[5], "held": {("y", "t1")}}
        self.assertFails("X3: held", CASES=self.replaced("X3", claims))

    def test_a_wrong_why_not_claim_fails(self):
        claims = {**self.case("X8")[5], "why_not": [{"reason": "missing", "missing": [["b", "t1"]]}]}
        self.assertFails("X8: why not", CASES=self.replaced("X8", claims))

    def test_a_wrong_lint_claim_fails(self):
        claims = gen.refused(("loop", "predicate:p"))
        self.assertFails("X15: lints", CASES=self.replaced("X15", claims))

    def test_a_lost_lint_fixture_fails(self):
        cases_ = [c for c in gen.LINT_CASES if not c[0].startswith("L5")]
        self.assertFails("no fixture for ['unknown-rule']", LINT_CASES=cases_)

    def test_a_fixture_with_a_second_lint_fails(self):
        name, lines, want = next(c for c in gen.LINT_CASES if c[0] == "L12")
        extra = gen.edit(lines, "  " + gen.rule("rq", ["q", "?t"], ["a", "?t"]) + ",",
                         ["  " + gen.rule("rq", ["q", "?t"], ["a", "?t"]) + ",",
                          "  " + gen.rule("ru", ["p", "?u"], ["a", "?t"]) + ","])
        cases_ = [(n, extra if n == "L12" else ls, w) for n, ls, w in gen.LINT_CASES]
        self.assertFails("L12", LINT_CASES=cases_)

    def test_a_part_that_changes_nothing_fails(self):
        name, lines, facts, why, why_not, claims = self.case("X10")
        lines = gen.edit(lines, "  " + gen.rule("rh", ["h", "?t"], ["m", "?t"]) + ",",
                         ["  " + gen.rule("rh", ["h", "?t"], ["m", "?t"]) + ",",
                          "  " + gen.rule("rh2", ["h", "?t"], ["m", "?t"]) + ","])
        cases_ = [(n, lines, f, w, wn, c) if n == "X10" else (n, ls, f, w, wn, c)
                  for n, ls, f, w, wn, c in gen.CASES]
        self.assertFails("X12: removing rule:rh", CASES=cases_)

    def test_a_hand_mutant_that_survives_fails(self):
        mutants = [("a no-op", "X1", 'engine = "pneuma-reason/0"', 'engine = "pneuma-reason/0"')]
        self.assertFails("X1: survives a no-op", HAND_MUTANTS=mutants)


class Loading(unittest.TestCase):
    def test_the_inline_and_table_forms_load_to_one_set(self):
        a, b = load(gen.X19_A), load(gen.X19_B)
        self.assertEqual(reason.normalise(a), reason.normalise(b))
        self.assertEqual(reason.digest(a), reason.digest(b))
        self.assertNotEqual(reason.digest(a), reason.digest(load(gen.X19_C)))

    def test_an_integer_and_a_decimal_parameter_hash_apart(self):
        a = load(gen.GOOD)
        b = load(gen.edit(gen.GOOD, "params = { min_n = 2 }", 'params = { min_n = "2" }'))
        self.assertNotEqual(reason.digest(a), reason.digest(b))

    def test_every_code_found_is_listed_in_all_order(self):
        lines = gen.edit(gen.GOOD, 'engine = "pneuma-reason/0"', 'engine = "pneuma-reason/1"')
        lines = gen.edit(lines, 'id = "pneuma-rules-p/0"', 'id = "pneuma-rules-P/0"')
        with self.assertRaises(reason.LoadError) as caught:
            load(lines + ['oops = 1'])
        self.assertEqual(caught.exception.codes, ["unknown-member", "bad-id", "wrong-engine"])

    def test_parameters_take_three_forms_and_nothing_else(self):
        for value, ok in (("2", True), ('"12"', True), ("-9007199254740991", True), ("9007199254740992", False),
                          ('"012"', False), ("2.0", False), ("true", False), ("[1]", False),
                          ('{ enum = "thing", values = ["t2", "t1"] }', True),
                          ('{ enum = "thing", values = ["t9"] }', False), ('{ enum = "none", values = [] }', False)):
            with self.subTest(value):
                lines = gen.edit(gen.GOOD, "params = { min_n = 2 }", f"params = {{ min_n = {value} }}")
                if ok:
                    load(lines)
                else:
                    self.assertRaises(reason.LoadError, load, lines)

    def test_an_enum_list_is_a_set(self):
        a = gen.edit(gen.GOOD, "params = { min_n = 2 }",
                     'params = { min_n = 2, some = { enum = "thing", values = ["t2", "t1"] } }')
        b = gen.edit(gen.GOOD, "params = { min_n = 2 }",
                     'params = { some = { values = ["t1", "t2"], enum = "thing" }, min_n = 2 }')
        self.assertEqual(reason.digest(load(a)), reason.digest(load(b)))


class Engine(unittest.TestCase):
    def test_completion_is_transitive(self):
        self.assertEqual(reason.completion([("a", "b"), ("b", "c"), ("c", "d")]),
                         {("a", "b"), ("b", "c"), ("c", "d"), ("a", "c"), ("b", "d"), ("a", "d")})

    def test_removing_a_rule_takes_its_pairs_and_targets(self):
        rs = load(gen.ruleset("t", gen.given("a", "b") + gen.derived("p", "q"),
                              [gen.rule("r1", ["p", "?t"], ["a", "?t"]), gen.rule("r2", ["q", "?t"], ["a", "?t"])],
                              [gen.overturn("o1", ["r1"], ["b", "?t"]), gen.overturn("o2", ["r1", "r2"], ["b", "?t"])],
                              outranks=gen.ranks(("r1", "r2"))))
        self.assertEqual(reason.parts(rs), ["outranks:r1>r2", "overturn:o1", "overturn:o2", "rule:r1", "rule:r2"])
        less = reason.without(rs, "rule:r1")
        self.assertEqual(reason.parts(less), ["overturn:o2", "rule:r2"])
        self.assertEqual(less.overturns[0].targets, ("r2",))
        self.assertEqual(reason.check(less), [])

    def test_x3_under_every_order_of_rules_conflicts_and_pairs(self):
        rs = load(gen.X3)
        facts = [["fx", "t1"], ["fy", "t1"], ["fz", "t1"]]
        want = reason.run(reason.compile_set(rs), facts).to_json()
        for rules, conflicts, pairs, order in itertools.product(
                itertools.permutations(rs.rules), itertools.permutations(rs.conflicts),
                itertools.permutations(rs.outranks), itertools.permutations(facts)):
            other = replace(rs, rules=rules, conflicts=conflicts, outranks=pairs)
            self.assertEqual(reason.run(reason.compile_set(other), list(order)).to_json(), want)

    def test_a_refused_set_does_not_compile(self):
        with self.assertRaises(reason.CheckFailed) as caught:
            reason.compile_set(load(gen.X9))
        self.assertEqual(caught.exception.findings, [{"lint": "overturn-on-fixed", "part": "overturn:o1"}])

    def test_a_failed_run_concludes_nothing(self):
        cs = reason.compile_set(load(gen.X21))
        with self.assertRaises(reason.RunError) as caught:
            reason.run(cs, [["a", "t1"]])
        self.assertEqual(caught.exception.detail, {"code": "fixed-conflict", "stage": 2, "rules": ["f1", "f2"]})

    def test_limits_count_totals_and_fail_only_past_them(self):
        lines = gen.X11
        for limit, ok in ((4, False), (5, True)):
            with self.subTest(limit):
                rs = load(lines)
                rs = replace(rs, limits=(("max_facts", 100), ("max_candidates", limit), ("max_held", 100)))
                cs = reason.compile_set(rs)
                if ok:
                    self.assertEqual(len(reason.run(cs, [["a", "t1"]]).held()), 5)
                else:
                    self.assertRaises(reason.RunError, reason.run, cs, [["a", "t1"]])

    def test_a_fact_is_refused_before_the_run(self):
        cs = reason.compile_set(load(gen.GOOD))
        for fact, code in (([], "bad-atom"), (["a", 1], "bad-atom"), (["n", "t1", "01"], "bad-value"),
                           (["n", "t1", "1" * 129], "bad-value"), (["n", "t1", "1" * 128], None)):
            with self.subTest(fact):
                self.assertEqual(reason.fact_error(cs, fact), code)

    def test_comparisons_are_exact_past_two_to_the_53(self):
        cs = reason.compile_set(load(gen.X23))
        held = reason.run(cs, [["n", "t1", gen.BIG], ["n", "t2", "9007199254740992"]]).held()
        self.assertIn(("small", "t2"), held)
        self.assertNotIn(("small", "t1"), held)

    def test_why_not_reads_the_trace(self):
        cs = reason.compile_set(load(gen.X8))
        r = reason.run(cs, [["a", "t1"], ["b", "t1"]])
        self.assertEqual(reason.why_not(r, "rd", ["y", "t1"])["candidates"][0]["fate"], "blocked")
        r.trace[0]["candidates"][0]["fate"] = "held"  # rd's candidate, first by rule id
        self.assertEqual(reason.why_not(r, "rd", ["y", "t1"]), {"reason": "held"})

    def test_why_not_does_not_depend_on_body_order(self):
        rs = load(gen.X18)
        cs = reason.compile_set(rs)
        flipped = reason.compile_set(replace(rs, rules=tuple(replace(r, body=r.body[::-1]) for r in rs.rules)))
        facts = [["link", "t1", "t2"], ["h", "t1"]]
        for head in (["j", "t1"], ["j", "t3"], ["j", "t2"]):
            self.assertEqual(reason.why_not(reason.run(cs, facts), "j", head),
                             reason.why_not(reason.run(flipped, facts), "j", head))

    def test_check_without_leaves_out_one_lint(self):
        rs = load(gen.L13)
        for lint in ("unknown-predicate", "derived-and-given", "head-var-unbound"):
            with self.subTest(lint):
                rest = reason.check(rs, without=lint)
                self.assertNotIn(lint, [f["lint"] for f in rest])
                self.assertEqual(len(rest), 2)


if __name__ == "__main__":
    unittest.main()
