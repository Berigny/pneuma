"""docs/contracts/ci.md, section 5: the hand-mutant runner, on throwaway
repositories with a stand-in for Cargo, and on this repository's own list
and pneuma-walks with Cargo itself. Each test's name begins with the case id
it covers."""

import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

import hand_mutants as hm

ROOT = Path(__file__).resolve().parents[2]
SAMPLE = "an inward hop needs no full round"

# Stands in for Cargo in a throwaway repository. It logs each call, and
# reads src/lib.rs in the copy: BREAKS fails the build and SLOWBUILD
# outlasts the timeout building; FAILS fails the test, DIES ends the test
# process before its summary, ABORTS fails before any test runs, SLEEPS
# outlasts the timeout, NO_TEST selects no test, and anything else passes.
FAKE = """#!{python}
import os, sys, time
from pathlib import Path
args = sys.argv[1:]
with open(os.environ["FAKE_CARGO_LOG"], "a") as log:
    log.write(" ".join(args) + " | " + os.environ.get("CARGO_TARGET_DIR", "") + " | " + os.getcwd() + "\\n")
text = Path("src/lib.rs").read_text()
if "--no-run" in args:
    if "SLOWBUILD" in text:
        time.sleep(20)
    sys.exit(101 if "BREAKS" in text else 0)
if "ABORTS" in text:
    print("error: the test binary could not start")
    sys.exit(101)
if "SLEEPS" in text:
    time.sleep(20)
name = args[args.index("--exact") + 1]
if "NO_TEST" in text:
    print("running 0 tests")
    print("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s")
    sys.exit(0)
print("running 1 test")
if "DIES" in text:
    sys.exit(101)
if "FAILS" in text:
    print("test " + name + " ... FAILED")
    print("test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s")
    sys.exit(101)
print("test " + name + " ... ok")
print("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s")
"""

LIB = "alpha beta gamma delta epsilon zeta eta iota\n"


def entry(name, old, new, target="rules", test="t1_a_rule", file="src/lib.rs", after=None):
    return (
        "[[mutant]]\n"
        f"name = {name!r}\n"
        f"file = {file!r}\n"
        + (f"after = {after!r}\n" if after is not None else "")
        + f"old = {old!r}\n"
        f"new = {new!r}\n"
        f'test = {{ package = "demo", target = "{target}", name = "{test}" }}\n\n'
    ).replace("'", '"')


class Fixture(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.repo = self.tmp / "repo"
        (self.repo / "src").mkdir(parents=True)
        (self.repo / "src" / "lib.rs").write_text(LIB)
        (self.repo / ".gitignore").write_text("/target\nignored.txt\n")
        (self.repo / "ignored.txt").write_text("not copied\n")
        (self.repo / "new.txt").write_text("copied, though Git does not track it\n")
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        subprocess.run(["git", "-C", str(self.repo), "add", "src", ".gitignore"], check=True)
        self.log = self.tmp / "cargo.log"
        self.cargo = self.tmp / "cargo"
        self.cargo.write_text(FAKE.format(python=sys.executable))
        self.cargo.chmod(0o755)
        self.list = self.tmp / "list.toml"

    def run_list(self, text, *args):
        self.list.write_text(text)
        out = io.StringIO()
        with unittest.mock.patch.dict(os.environ, FAKE_CARGO_LOG=str(self.log)):
            code = hm.main(["--list", str(self.list), *args], out=out, root=self.repo, program=str(self.cargo))
        return code, out.getvalue()

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []


class Outcomes(Fixture):
    def test_j22_each_outcome_is_reported_and_only_killed_passes(self):
        text = (
            entry("killed", "alpha", "FAILS")
            + entry("survived", "beta", "still passes")
            + entry("unviable", "gamma", "BREAKS")
            + entry("dies", "delta", "DIES")
            + entry("times out", "epsilon", "SLEEPS")
            + entry("builds too long", "zeta", "SLOWBUILD")
            + entry("aborts", "iota", "ABORTS")
        )
        code, out = self.run_list(text, "--timeout", "2")
        self.assertEqual(code, 1)
        self.assertIn("killed   killed\n", out)
        self.assertIn("SURVIVED survived\n", out)
        self.assertIn("UNVIABLE unviable: the mutant does not build\n", out)
        self.assertIn("killed   dies\n", out)
        self.assertIn("TIMEOUT  times out: the mutant timed out\n", out)
        self.assertIn("TIMEOUT  builds too long: the mutant timed out building\n", out)
        self.assertIn("UNCLEAR  aborts: the mutant failed without the test failing\n", out)
        self.assertIn("    error: the test binary could not start", out)
        self.assertIn("2 of 7 hand mutants killed", out)

    def test_j22_a_run_of_killed_mutants_passes(self):
        code, out = self.run_list(entry("one", "alpha", "FAILS") + entry("two", "epsilon", "FAILS"))
        self.assertEqual(code, 0, out)
        self.assertIn("2 of 2 hand mutants killed", out)

    def test_j22_a_test_that_fails_or_names_nothing_unchanged_is_bad(self):
        (self.repo / "src" / "lib.rs").write_text(LIB + "FAILS\n")
        code, out = self.run_list(entry("bad", "alpha", "x"))
        self.assertEqual(code, 1)
        self.assertIn("BAD      bad: the test does not pass unchanged", out)
        (self.repo / "src" / "lib.rs").write_text(LIB + "NO_TEST\n")
        code, out = self.run_list(entry("none", "alpha", "FAILS"))
        self.assertEqual(code, 1)
        self.assertIn("BAD      none: the test name selects no test, or more than one", out)

    def test_j22_cargo_is_called_for_the_named_test_in_the_copy(self):
        self.run_list(entry("lib", "alpha", "FAILS", target="lib", test="tests::t2_inner"))
        target = self.repo / "target" / "hand-mutants" / "target"
        copy = self.repo / "target" / "hand-mutants" / "src"
        self.assertEqual(
            self.calls(),
            [
                f"test --locked -p demo --lib -- --exact tests::t2_inner | {target} | {copy}",
                f"test --locked -p demo --lib --no-run | {target} | {copy}",
                f"test --locked -p demo --lib -- --exact tests::t2_inner | {target} | {copy}",
            ],
        )


class Copy(Fixture):
    def test_j24_the_checkout_never_changes_and_the_copy_is_restored(self):
        code, out = self.run_list(entry("first", "alpha", "FAILS") + entry("second", "alpha beta", "FAILS"))
        # The second entry's baseline would fail on the first's mutant.
        self.assertEqual(code, 0, out)
        copy = self.repo / "target" / "hand-mutants" / "src"
        self.assertEqual((self.repo / "src" / "lib.rs").read_text(), LIB)
        self.assertEqual((copy / "src" / "lib.rs").read_text(), LIB)
        self.assertTrue((copy / "new.txt").exists())
        self.assertFalse((copy / "ignored.txt").exists())
        self.assertFalse((copy / ".git").exists())

    def test_j24_after_places_the_change_at_the_first_text_after_it(self):
        # "et" is in beta, zeta and eta: after "gamma" it is zeta's.
        self.assertEqual(
            hm.mutate(LIB, {"after": "gamma", "old": "et", "new": "FAILS"}),
            "alpha beta gamma delta epsilon zFAILSa eta iota\n",
        )
        self.assertEqual(
            hm.mutate(LIB, {"after": "zeta", "old": "et", "new": "FAILS"}),
            "alpha beta gamma delta epsilon zeta FAILSa iota\n",
        )
        self.assertEqual(hm.mutate(LIB, {"old": "gamma", "new": "FAILS"}), LIB.replace("gamma", "FAILS"))
        # Only text after the anchor's end counts: "et" right after "b" is
        # beta's own, and "alpha" lies before "beta".
        self.assertEqual(
            hm.mutate(LIB, {"after": "b", "old": "et", "new": "X"}),
            "alpha bXa gamma delta epsilon zeta eta iota\n",
        )
        code, out = self.run_list(entry("anchored", "et", "FAILS", after="gamma"))
        self.assertEqual(code, 0, out)
        self.assertIn("killed   anchored\n", out)
        copy = self.repo / "target" / "hand-mutants" / "src"
        self.assertEqual((copy / "src" / "lib.rs").read_text(), LIB)
        self.assertEqual((self.repo / "src" / "lib.rs").read_text(), LIB)

    def test_j24_a_stale_copy_is_replaced(self):
        stale = self.repo / "target" / "hand-mutants" / "src" / "stale.txt"
        stale.parent.mkdir(parents=True)
        stale.write_text("from an earlier run\n")
        self.run_list(entry("one", "alpha", "FAILS"))
        self.assertFalse(stale.exists())


class Lists(Fixture):
    def test_j23_every_problem_in_a_list_is_reported_and_nothing_runs(self):
        bad = (
            entry("dup", "alpha", "FAILS")
            + entry("dup", "beta", "FAILS")
            + entry("same", "gamma", "gamma")
            + entry("twice", "et", "FAILS")
            + entry("absent", "omega", "FAILS")
            + entry("outside", "x", "y", file="../outside.rs")
            + entry("missing", "x", "y", file="src/missing.rs")
            + entry("test name", "zeta", "FAILS", test="not a name")
            + entry("target", "zeta", "FAILS", target="a/b")
            + '[[mutant]]\nname = "fields"\nfile = "src/lib.rs"\nold = ""\nextra = "x"\n'
            + 'test = { package = "demo", target = "rules" }\n\n'
            + '[[mutant]]\nname = "table"\nfile = "src/lib.rs"\nold = "zeta"\nnew = "x"\ntest = "demo"\n\n'
            + entry("anchor twice", "alpha", "FAILS", after="et")
            + entry("anchor absent", "alpha", "FAILS", after="omega")
            + entry("nothing after", "alpha", "FAILS", after="iota")
            + entry("anchor blank", "alpha", "FAILS", after=" ")
            + entry("anchored", "et", "FAILS", after="gamma")
        )
        code, out = self.run_list(bad)
        self.assertEqual(code, 2)
        for piece in (
            "entry 2 (dup): name given twice",
            "entry 3 (same): new is the same as old",
            "entry 4 (twice): old occurs 3 times in src/lib.rs, not once",
            "entry 5 (absent): old occurs 0 times in src/lib.rs, not once",
            "entry 6 (outside): file is not a plain path inside the repository",
            "entry 7 (missing): file src/missing.rs cannot be read",
            "entry 8 (test name): test name 'not a name' is not a Cargo name",
            "entry 9 (target): test target 'a/b' is not a Cargo target",
            "entry 10 (fields): unknown field extra",
            "entry 10 (fields): no new",
            "entry 10 (fields): old is not a text",
            "entry 11 (table): test is not a table of package, target and name",
            "entry 12 (anchor twice): after occurs 3 times in src/lib.rs, not once",
            "entry 13 (anchor absent): after occurs 0 times in src/lib.rs, not once",
            "entry 14 (nothing after): old does not occur after the text after names in src/lib.rs",
            "entry 15 (anchor blank): after is not a text",
        ):
            self.assertIn(piece, out)
        # An anchored text that repeats is no problem.
        self.assertNotIn("entry 16", out)
        self.assertEqual(self.calls(), [])

    def test_j23_a_list_that_is_not_a_list_of_entries_is_refused(self):
        for text in ("not toml [", "", 'other = "x"\n', "mutant = 3\n"):
            code, out = self.run_list(text)
            self.assertEqual(code, 2, text)
        code, out = self.run_list(entry("one", "alpha", "FAILS").replace('target = "rules", ', 'target = "rules", extra = "x", '))
        self.assertEqual(code, 2)
        self.assertIn("unknown test field extra", out)
        self.assertEqual(self.calls(), [])

    def test_j25_names_select_entries_and_check_runs_nothing(self):
        text = entry("first rule", "alpha", "FAILS") + entry("second rule", "beta", "FAILS")
        code, out = self.run_list(text, "second")
        self.assertEqual(code, 0, out)
        self.assertNotIn("first rule", out)
        self.assertIn("1 of 1 hand mutants killed", out)
        code, out = self.run_list(text, "third")
        self.assertEqual(code, 2)
        self.assertIn("no entry's name holds third", out)
        self.log.unlink()
        code, out = self.run_list(text, "--check")
        self.assertEqual((code, out), (0, "2 hand mutants read; each names one place in its file\n"))
        self.assertEqual(self.calls(), [])
        # A timeout that is not a positive whole number, a missing value and
        # an unknown option are usage errors, on a list that reads, before
        # anything runs.
        code, out = self.run_list(text, "--timeout", "1", "--check")
        self.assertEqual(code, 0, out)
        for argv in (["--timeout", "0"], ["--timeout", "-1"], ["--timeout", "1.5"], ["--timeout"], ["--other"]):
            with unittest.mock.patch("sys.stderr", io.StringIO()) as err:
                code, out = self.run_list(text, *argv)
            self.assertEqual((code, out, err.getvalue()), (2, "", hm.USAGE + "\n"), argv)
        self.assertEqual(self.calls(), [])


class Repository(unittest.TestCase):
    """Cargo itself, on this repository: the sample entry and a survivor."""

    def run_real(self, *argv):
        out = io.StringIO()
        code = hm.main(list(argv), out=out)
        return code, out.getvalue()

    def test_j20_the_list_reads_and_the_sample_mutant_is_killed(self):
        code, out = self.run_real("--check")
        self.assertEqual(code, 0, out)
        names = [e["name"] for e in hm.load(hm.LIST, ROOT)]
        self.assertIn(SAMPLE, names)
        sample = next(e for e in hm.load(hm.LIST, ROOT) if e["name"] == SAMPLE)
        self.assertEqual(sample["test"]["package"], "pneuma-walks")
        code, out = self.run_real(SAMPLE)
        self.assertEqual(code, 0, out)
        self.assertIn(f"killed   {SAMPLE}\n", out)
        self.assertIn("1 of 1 hand mutants killed", out)

    def test_j21_a_listed_test_that_survives_fails_the_run(self):
        # The walks suite catches this mutant elsewhere, but the test named
        # here never asks whether a verdict is refused.
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "list.toml")
            path.write_text(
                "[[mutant]]\n"
                'name = "a refused verdict reads as not refused"\n'
                'file = "crates/pneuma-walks/src/check.rs"\n'
                'old = "matches!(self, Verdict::Refused { .. })"\n'
                'new = "!matches!(self, Verdict::Refused { .. })"\n'
                'test = { package = "pneuma-walks", target = "walks", name = "t9_every_vector_gives_its_verdict" }\n'
            )
            code, out = self.run_real("--list", str(path))
        self.assertEqual(code, 1, out)
        self.assertIn("SURVIVED a refused verdict reads as not refused\n", out)
        self.assertIn("0 of 1 hand mutants killed", out)
        before = (ROOT / "crates" / "pneuma-walks" / "src" / "check.rs").read_text()
        self.assertEqual(before.count("!matches!(self, Verdict::Refused"), 0)


if __name__ == "__main__":
    unittest.main()
