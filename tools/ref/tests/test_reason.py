"""The rule engine's reference and generator (docs/contracts/reason.md)."""

import contextlib
import io
import itertools
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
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
        for lint in reason.LINTS:
            self.assertIn(f"L{gen.lint_number(lint)}", self.ids)

    def test_each_lint_row_names_its_lint_in_all_order(self):
        found = rows(self.text, "L")
        for lint in reason.LINTS:
            with self.subTest(lint):
                self.assertEqual(found[f"L{gen.lint_number(lint)}"][-1], f"`{lint}`")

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
            status = run.main(argv, "reason", lambda: files or build(), root=self.root, errors=(),
                              contract_checks=gen.contract_problems)
        return status, err.getvalue()

    def without(self, case_id=None):
        """The build less every case that covers one id. random.json keeps
        one case at most, so each run stays quick; a coverage problem is
        found before any file is compared."""
        out = {}
        for rel, value in build().items():
            kept = [c for c in value["cases"] if case_id is None or not cases.covers(case_id, c["name"])]
            out[rel] = {**value, "cases": kept[:1] if rel == "random.json" else kept}
        return out

    def test_write_then_check_passes(self):
        self.assertEqual(self.main([])[0], 0)
        self.assertEqual(self.main(["--check"]), (0, "reason: 4 vector files match a fresh run\n"))

    def test_an_x_case_with_no_vector_fails_check(self):
        self.main([], self.without())
        for case_id in ("X3", "X12", "X22"):
            with self.subTest(case_id):
                status, err = self.main(["--check"], self.without(case_id))
                self.assertEqual(status, 1)
                self.assertIn(f"docs/contracts/reason.md: case {case_id} has no vector case", err)

    def test_a_lint_with_no_vector_fails_check(self):
        self.main([], self.without())
        for case_id in ("L1", "L5", "L12"):
            with self.subTest(case_id):
                status, err = self.main(["--check"], self.without(case_id))
                self.assertEqual(status, 1)
                self.assertIn(f"docs/contracts/reason.md: case {case_id} has no vector case", err)

    def test_a_random_or_hash_case_with_no_vector_fails_check(self):
        self.main([], self.without())
        for case_id in ("R1", "H1", "H7", "H10", "H14"):
            with self.subTest(case_id):
                status, err = self.main(["--check"], self.without(case_id))
                self.assertEqual(status, 1)
                self.assertIn(f"docs/contracts/reason.md: case {case_id} has no vector case", err)

    def test_a_case_added_to_the_contract_fails_check(self):
        self.main([], self.without())
        text = CONTRACT.read_text(encoding="utf-8")
        for row, case_id in (("| X24 | ", "X99"), ("| L13 | ", "L99")):
            with self.subTest(case_id):
                line = next(line for line in text.splitlines() if line.startswith(row))
                self.contract.write_text(text.replace(line, line + f"\n| {case_id} | more | more |"),
                                         encoding="utf-8")
                status, err = self.main(["--check"], self.without())
                self.assertEqual(status, 1)
                self.assertIn(f"case {case_id} has no vector case", err)

    def edited(self, old, new):
        """The contract with one line edited, its other lines as they are."""
        text = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(text.count(old), 1, old)
        self.contract.write_text(text.replace(old, new), encoding="utf-8")

    def test_a_lint_only_in_the_contract_fails_check(self):
        self.main([], self.without())
        last = "| `overturn-reads-status` |"
        line = next(line for line in CONTRACT.read_text(encoding="utf-8").splitlines() if line.startswith(last))
        self.edited(line, line + "\n| `orphan-lint` | something new | the rule |")
        status, err = self.main(["--check"], self.without())
        self.assertEqual(status, 1)
        self.assertIn("docs/contracts/reason.md: lint orphan-lint has no vector case", err)
        self.assertIn("section '2.2 The lints' lists", err)

    def test_a_lint_renamed_in_the_contract_fails_check(self):
        self.main([], self.without())
        self.edited("| `loop` | a predicate on a cycle", "| `cycle` | a predicate on a cycle")
        status, err = self.main(["--check"], self.without())
        self.assertEqual(status, 1)
        self.assertIn("lint cycle has no vector case", err)

    def test_an_enum_table_in_another_order_fails_check(self):
        self.main([], self.without())
        text = CONTRACT.read_text(encoding="utf-8")
        for first, second, section in (("| `no-such-rule` |", "| `head-mismatch` |", "5.2 Why not"),
                                       ("| `not-given` |", "| `bad-atom` |", "4.1 Facts"),
                                       ("| `bad-id` |", "| `wrong-engine` |", "1.5 Load errors")):
            with self.subTest(section):
                lines = text.splitlines(keepends=True)
                i = next(n for n, line in enumerate(lines) if line.startswith(first))
                j = next(n for n, line in enumerate(lines) if line.startswith(second))
                lines[i], lines[j] = lines[j], lines[i]
                self.contract.write_text("".join(lines), encoding="utf-8")
                status, err = self.main(["--check"], self.without())
                self.assertEqual(status, 1)
                self.assertIn(f"section '{section}' lists", err)

    def test_an_enum_table_lost_fails_check(self):
        self.main([], self.without())
        self.edited("| Reason | When | With |", "| Why | When | With |")
        status, err = self.main(["--check"], self.without())
        self.assertEqual(status, 1)
        self.assertIn("section '5.2 Why not' has no table headed 'Reason'", err)

    def test_the_reference_enums_are_the_contract_s_tables(self):
        text = CONTRACT.read_text(encoding="utf-8")
        for heading, first, name in gen.ENUM_TABLES:
            with self.subTest(name):
                self.assertEqual(gen.enum_table(text, heading, first), (list(getattr(reason, name)), None))
        self.assertEqual(gen.contract_problems(text, build()), [])

    def test_the_committed_vectors_match_a_fresh_run(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = run.main(["--check"], "reason", build, errors=(), contract_checks=gen.contract_problems)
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


class TwoProcesses(unittest.TestCase):
    """Two runs of the generator, in two processes with different string
    hashing, write the same bytes, which are the committed files."""

    def test_two_runs_write_the_same_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            trees, procs = [], []
            for seed in ("0", "1"):
                tree = Path(tmp) / f"run-{seed}"
                shutil.copytree(ROOT / "tools", tree / "tools", ignore=shutil.ignore_patterns("__pycache__"))
                (tree / "docs" / "contracts").mkdir(parents=True)
                shutil.copyfile(CONTRACT, tree / "docs" / "contracts" / "reason.md")
                env = {**os.environ, "PYTHONHASHSEED": seed}
                procs.append(subprocess.Popen([sys.executable, "-B", str(tree / "tools" / "make_reason_vectors.py")],
                                              env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE))
                trees.append(tree / "spikes" / "vectors" / "reason")
            for proc in procs:
                _, err = proc.communicate(timeout=900)
                self.assertEqual(proc.returncode, 0, err.decode())
            names = sorted(path.name for path in trees[0].iterdir())
            self.assertEqual(names, ["conformance.json", "hash.json", "lints.json", "random.json"])
            self.assertEqual(sorted(path.name for path in trees[1].iterdir()), names)
            committed = ROOT / "spikes" / "vectors" / "reason"
            for name in names:
                with self.subTest(name):
                    first = (trees[0] / name).read_bytes()
                    self.assertTrue(first == (trees[1] / name).read_bytes(), f"{name} differs between the runs")
                    self.assertTrue(first == (committed / name).read_bytes(), f"{name} differs from the committed file")


class RandomSets(unittest.TestCase):
    """random.json: 2,000 seeded small sets (contract, "Random sets")."""

    def setUp(self):
        self.cases = build()["random.json"]["cases"]

    def test_there_are_2000_cases_named_by_their_seed(self):
        self.assertEqual([c["name"] for c in self.cases], [f"R1-{i:04d}" for i in range(2000)])

    def test_every_set_is_small_accepted_and_ranked_without_a_cycle(self):
        for case in self.cases:
            rs = reason.parse_toml(gen.text(case["input"]["rules"]))
            self.assertLessEqual(len(rs.predicates), 6, case["name"])
            self.assertLessEqual(len(rs.rules), 8, case["name"])
            self.assertLessEqual(len(rs.overturns), 3, case["name"])
            self.assertLessEqual(len(case["input"]["facts"]), 10, case["name"])
            self.assertEqual(case["expect"]["lints"], [], case["name"])
            self.assertFalse(any(a == b for a, b in reason.completion(rs.outranks)), case["name"])
            self.assertEqual(sorted(value[0] for _, value in rs.params), ["decimal", "enum", "integer"])

    def test_a_case_has_held_atoms_undecided_and_trace_or_an_error(self):
        for case in self.cases:
            result = case["expect"]["run"]
            if "error" in result:
                self.assertEqual(list(result), ["error"])
                self.assertNotIn("why", case["input"])
            else:
                self.assertEqual(list(result), ["held", "undecided", "trace"])
                self.assertEqual(len(case["input"]["why"]), 1)
                self.assertEqual(len(case["input"]["why_not"]), 1)

    def test_the_contract_gives_the_tally(self):
        lines = CONTRACT.read_text(encoding="utf-8").splitlines()
        start = lines.index("| Outcome | Count |") + 2
        found = {}
        for line in itertools.takewhile(lambda x: x.startswith("|"), lines[start:]):
            what, count = cases.cells(line)
            found[what.replace("`", "")] = int(count.replace(",", ""))
        self.assertEqual(found, gen.RANDOM_TALLY)
        self.assertEqual(gen.random_tally(self.cases), gen.RANDOM_TALLY)

    def test_a_tally_that_differs_fails(self):
        with mock.patch.object(gen, "RANDOM_CASES", 5), self.assertRaises(gen.Failed) as caught:
            gen.build_random()
        self.assertIn("random: the tally is", str(caught.exception))

    def test_a_case_is_its_seed_alone(self):
        self.assertEqual(gen.random_case(17), next(c for c in self.cases if c["name"] == "R1-0017"))

    def test_a_set_the_checker_refuses_is_drawn_again(self):
        draws = []
        real = gen.draw_set

        def draw(rng, index):
            spec = real(rng, index)
            if not draws:
                spec["rule"].append(dict(spec["rule"][0]))  # a second rule with its id
            draws.append(spec)
            return spec

        with mock.patch.object(gen, "draw_set", draw):
            spec = gen.accepted_set(gen.random.Random("x"), 0)
        self.assertGreaterEqual(len(draws), 2)
        self.assertIs(spec, draws[-1])

    def test_an_unranked_conflict_is_marked_may_be_undecided(self):
        spec = {"id": "pneuma-rules-u/0", "engine": reason.ENGINE, "enums": [("thing", ["t1"])],
                "limits": [("max_facts", 9), ("max_candidates", 9), ("max_held", 9)],
                "predicate": [{"name": "a", "args": [gen.T], "origin": "checked"},
                              {"name": "p", "args": [gen.T], "origin": "derived"},
                              {"name": "q", "args": [gen.T], "origin": "derived"}],
                "rule": [{"id": "r1", "kind": "default", "head": ["p", "?t"], "body": [["a", "?t"]]},
                         {"id": "r2", "kind": "default", "head": ["q", "?t"], "body": [["a", "?t"]]}],
                "conflict": [{"id": "c1", "a": "p", "b": "q", "key_a": [0], "key_b": [0]}]}
        with mock.patch.object(gen, "draw_set", lambda rng, index: spec):
            got = gen.accepted_set(gen.random.Random("x"), 0)
        self.assertTrue(got["conflict"][0]["may_be_undecided"])


class HashCases(unittest.TestCase):
    """hash.json: one hash for H1's set in every text, another for every
    change (contract, "The hash")."""

    def setUp(self):
        self.cases = {c["name"]: c for c in build()["hash.json"]["cases"]}
        self.h1 = self.cases["H1"]["expect"]["hash"]

    def test_texts_of_h1_share_its_hash_and_changes_do_not(self):
        same = [n for n in self.cases if n.split("-")[0] in ("H2", "H3", "H4", "H5", "H6", "H7")]
        same += ["H8-plus", "H8-hex", "H8-octal", "H8-binary", "H8-underscore", "H9-literal", "H9-escape",
                 "H9-multi-line", "H9-multi-line-literal", "H10-order", "H10-keys", "H10-table", "H10-dotted"]
        self.assertEqual(len(same), 51)
        self.assertEqual(same, [n for n, _, _, alike in gen.hash_cases() if alike])
        for name, case in self.cases.items():
            with self.subTest(name):
                rs = reason.parse_toml(gen.text(case["input"]["rules"]))
                self.assertEqual(reason.digest(rs), case["expect"]["hash"])
                if name in same:
                    self.assertEqual(case["expect"]["hash"], self.h1)
                    self.assertNotIn("normalised", case["expect"])
                else:
                    self.assertEqual(case["expect"]["normalised"], reason.normalise(rs))
        others = [c["expect"]["hash"] for n, c in self.cases.items() if n not in same]
        self.assertEqual(len(others), len(set(others)))

    def test_each_parameter_form_is_written_and_changed(self):
        h1 = reason.parse_toml(gen.text(self.cases["H1"]["input"]["rules"]))
        self.assertEqual(dict(h1.params), {"min_n": ("integer", 2), "cap": ("decimal", gen.BIG),
                                           "kinds": ("enum", "choice", ("one", "three")),
                                           "spare": ("integer", -70), "floor": ("decimal", "12")})
        for prefix in ("H8", "H9", "H10"):
            names = [n for n in self.cases if n.startswith(prefix + "-")]
            hashes = {self.cases[n]["expect"]["hash"] for n in names}
            self.assertIn(self.h1, hashes, prefix)
            self.assertGreater(len(hashes), 2, prefix)

    def test_a_variant_with_another_hash_fails(self):
        def cases_():
            plain = gen.Writer().lines(gen.HASH_BASE)
            return [("H1", plain, gen.HASH_BASE, False),
                    ("H8-bad", gen.edit(plain, gen.params_line(), gen.params_line(min_n="3")), None, True)]

        with mock.patch.object(gen, "hash_cases", cases_), self.assertRaises(gen.Failed) as caught:
            gen.build_hash()
        self.assertIn("H8-bad: another hash", str(caught.exception))

    def test_a_variant_that_is_h1_text_fails(self):
        def cases_():
            plain = gen.Writer().lines(gen.HASH_BASE)
            return [("H1", plain, gen.HASH_BASE, False), ("H2-same", list(plain), None, True)]

        with mock.patch.object(gen, "hash_cases", cases_), self.assertRaises(gen.Failed) as caught:
            gen.build_hash()
        self.assertIn("H2-same: the text of H1", str(caught.exception))

    def test_a_change_that_keeps_the_hash_fails(self):
        def cases_():
            spec = gen.with_params(min_n=2)
            return [("H1", gen.Writer().lines(gen.HASH_BASE), gen.HASH_BASE, False),
                    ("H8-none", gen.Writer().lines(spec), spec, False)]

        with mock.patch.object(gen, "hash_cases", cases_), self.assertRaises(gen.Failed) as caught:
            gen.build_hash()
        self.assertIn("H8-none: the hash of H1", str(caught.exception))


class Writing(unittest.TestCase):
    """The writer of the random and hash sets' TOML text."""

    def test_each_aspect_alone_gives_another_text_of_one_set(self):
        plain = gen.Writer().lines(gen.HASH_BASE)
        want = reason.normalise(reason.parse_toml(gen.text(plain)))
        for aspect in gen.ASPECTS:
            for seed in range(8):
                with self.subTest(aspect=aspect, seed=seed):
                    lines = gen.Writer([aspect], seed=f"test-{seed}").lines(gen.HASH_BASE)
                    self.assertNotEqual(lines, plain)
                    self.assertEqual(reason.normalise(reason.parse_toml(gen.text(lines))), want)

    def test_every_line_is_printable_ascii(self):
        for seed in range(32):
            for line in gen.Writer(gen.ASPECTS, seed=f"test-{seed}").lines(gen.HASH_BASE):
                self.assertRegex(line, r"^[ -~]*$")

    def test_the_text_is_toml_1_0_and_reads_as_the_spec(self):
        data = tomllib.loads(gen.text(gen.Writer(gen.ASPECTS, seed="test").lines(gen.HASH_BASE)))
        self.assertEqual(data["params"]["kinds"]["values"].__class__, list)
        self.assertEqual(sorted(data["params"]), ["cap", "floor", "kinds", "min_n", "spare"])
        self.assertEqual(len(data["rule"]), len(gen.HASH_BASE["rule"]))

    def test_the_writer_refuses_what_it_cannot_write(self):
        self.assertRaises(ValueError, gen.Writer, ["colour"], seed="x")
        self.assertRaises(ValueError, gen.Writer, ["order"])
        for bad in ("a b", "a'b", 'a"b', "a\\b", ""):
            with self.subTest(bad):
                self.assertRaises(ValueError, gen.Writer().string, bad)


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
        lines = gen.edit(gen.GOOD, 'engine = "pneuma-reason/0"', 'engine = "pneuma-reason/2"')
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

    def test_only_text_every_reader_reads_alike_loads(self):
        # Reading 27: a value a 64-bit reader cannot hold, nesting past the
        # cap, and a byte-order mark are not-toml; a float it holds is read
        # and then refused as a parameter.
        def codes(lines):
            try:
                load(lines)
            except reason.LoadError as e:
                return e.codes
            return []
        for value, want in (("inf", "wrong-type"), ("nan", "wrong-type"), ("1e-400", "wrong-type"),
                            ("1e308", "wrong-type"), ("9223372036854775807", "bad-value"),
                            ("-9223372036854775808", "bad-value"), ("1e999", "not-toml"),
                            ("-1e999", "not-toml"), ("9223372036854775808", "not-toml"),
                            ("-9223372036854775809", "not-toml"), ("0x8000000000000000", "not-toml")):
            with self.subTest(value):
                lines = gen.edit(gen.GOOD, "params = { min_n = 2 }", f"params = {{ min_n = {value} }}")
                self.assertEqual(codes(lines), [want])
        for n, want in ((reason.MAX_DEPTH - 1, ["unknown-member"]), (reason.MAX_DEPTH, ["not-toml"])):
            with self.subTest(n):
                self.assertEqual(codes(gen.GOOD + ["a" + ".b" * n + " = 1"]), want)
                self.assertEqual(codes(gen.GOOD + ["a = " + "{ b = " * n + "1" + " }" * n]), want)
        self.assertEqual(codes(["﻿" + gen.GOOD[0]] + gen.GOOD[1:]), ["not-toml"])

    def test_a_key_position_is_from_0_to_2_53_minus_1(self):
        def conflict(k):
            return gen.GOOD + [f'conflict = [{{ id = "c1", predicate = "n", key = [{k}] }}]']
        load(conflict(0))
        for k in ("-1", "2", str(2 ** 53)):
            with self.subTest(k):
                with self.assertRaises(reason.LoadError) as caught:
                    load(conflict(k))
                self.assertEqual(caught.exception.codes, ["bad-key"])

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


# The shipped sets of rules/, each with the id and hash it had before
# pneuma-reason/1 (contract, reading 71); crates/pneuma-decide pins the same.
SHIPPED = {
    "place": "sha256:b107b6eb3bf06cbc427674033f9a68e689cc80e795fb24c40ca9f40f2e6a4aaa",
    "evidence": "sha256:51dc6e74f129b195088afdeeda8315c058b78b7b677586b1c252e19fd33f765f",
    "standing": "sha256:29d9c42b28546c3e1661afb5aabcaa53b2c991485b3cc08219fdf1f8295c5f66",
    "recall": "sha256:2a7ea304cfabf1d82f25df1130b83f05b7d6bdb30d6cae6f7e6b365792d9d6bf",
    "links": "sha256:f1c40ef9689221c2ab603a52316c4b69f7ed8404683719d6f380de6ed13717cf",
    "decay": "sha256:4921dd5f85f175c33f0d04f81edf7c9b1f92a0d861de7ccdcc01d3f38de6a958",
}


class StatusBuiltIns(unittest.TestCase):
    """pneuma-reason/1's requests and status built-ins (contract 1.4, 2.2
    and 4.4, readings 68 to 72)."""

    def test_each_shipped_set_keeps_its_engine_id_and_hash(self):
        found = sorted(path.stem for path in (ROOT / "rules").glob("*.toml"))
        self.assertEqual(found, sorted(SHIPPED))
        for name, digest in SHIPPED.items():
            with self.subTest(name):
                rs = reason.parse_toml((ROOT / "rules" / f"{name}.toml").read_text(encoding="utf-8"))
                self.assertEqual((rs.id, rs.engine), (f"pneuma-rules-{name}/0", reason.ENGINE))
                self.assertEqual(reason.digest(rs), digest)
                self.assertEqual(reason.check(rs), [])

    def test_each_engine_runs_the_set_that_names_it(self):
        old, new = load(gen.X32_LINES), load(gen.X32)
        self.assertEqual((old.engine, new.engine), (reason.ENGINE, reason.ENGINE_STATUS))
        self.assertNotEqual(reason.digest(old), reason.digest(new))
        facts = [["a", "t1"]]
        self.assertEqual(reason.run(reason.compile_set(old), facts).to_json(),
                         reason.run(reason.compile_set(new), facts).to_json())

    def test_only_the_second_engine_reads_a_status_or_a_request(self):
        body = gen.with_rule(["a", "?t"], ["unknown:p", "?t"])
        with self.assertRaises(reason.LoadError) as caught:
            load(body)
        self.assertEqual(caught.exception.codes, ["bad-atom"])
        rs = load(gen.on_status(body))
        self.assertEqual(rs.rules[0].body, (("a", "?t"), ("unknown:p", "?t")))
        request = gen.edit(gen.GOOD, gen.P_LINE, gen.P_LINE.replace('"derived"', '"request"'))
        self.assertRaises(reason.LoadError, load, request)
        self.assertEqual(load(gen.on_status(request)).predicates[3].origin, "request")

    def test_a_reported_fact_is_given_under_the_second_engine_alone(self):
        # Reading 73: a client's hook ids and model name are reported, given
        # as facts, and inferred for inferred-only-counted.
        line = '  { name = "a", args = ["enum:thing"], origin = "checked" },'
        reported = gen.edit(gen.GOOD, line, line.replace('"checked"', '"reported"'))
        with self.assertRaises(reason.LoadError) as caught:
            load(reported)
        self.assertEqual(caught.exception.codes, ["bad-value"])
        rs = load(gen.on_status(reported))
        self.assertEqual(rs.predicates[0].origin, "reported")
        self.assertTrue(rs.predicates[0].given)
        for name, _, findings in gen.LINT_CASES:
            if name.startswith("L9-reported"):
                with self.subTest(name):
                    self.assertEqual([f[0] for f in findings], ["inferred-only-counted"])

    def test_a_request_supports_neither_the_claim_nor_its_opposite(self):
        cs = reason.compile_set(load(gen.X30))
        r = reason.run(cs, [["asked", "t1", "one"]])
        self.assertEqual(r.held(), [("check", "t1", "one"), ("check", "t4", "two")])
        for claim in (["claim", "t1", "one"], ["claim", "t1", "two"], ["unknown:claim", "t1", "one"]):
            self.assertIsNone(reason.why(r, claim))
        self.assertEqual(cs.stage, {"claim": 1, "check": 2})

    def test_a_status_is_read_in_first_matching_order(self):
        cs = reason.compile_set(load(gen.X31))
        seen = reason.Seen([{
            "candidates": [{"head": ["q", "t1", "one"]}, {"head": ["p", "t1", "one"]}, {"head": ["q", "t2", "two"]}],
            "held": [["q", "t1", "one"]],
            "undecided": [{"conflict": "pq", "key": ["t1"]}, {"conflict": "pq", "key": ["t2"]}],
        }])
        for atom, want in (
                (("unresolved:q", "t1", "one"), False),  # held
                (("unknown:q", "t1", "one"), False),
                (("unresolved:p", "t1", "two"), False),  # a held opposite
                (("unknown:p", "t1", "two"), False),
                (("unresolved:q", "t1", "two"), True),  # its key undecided
                (("unresolved:q", "t2", "one"), True),
                (("unknown:q", "t2", "one"), False),
                (("unknown:q", "t3", "one"), True),  # nothing either way
                (("unresolved:q", "t3", "one"), False),
                (("unknown:q", "t2", "two"), False)):  # a candidate
            with self.subTest(atom):
                self.assertEqual(reason.status_holds(cs, atom, seen), want)

    def test_a_status_built_in_is_tested_once_its_variables_are_bound(self):
        cs = reason.compile_set(load(gen.X30))
        rule = cs.rules["rc"]
        self.assertEqual([a[0] for a in rule.body], ["asked", "unknown:claim"])
        r = reason.run(cs, [["asked", "t1", "one"], ["asked", "t2", "one"], ["fa", "t2"]])
        # rc forms one binding for each asked claim that is unknown, and rd
        # its start: 1 at stage 1 (ra), then 1 + 1 at stage 2.
        self.assertEqual(r.formed, 3)


if __name__ == "__main__":
    unittest.main()
