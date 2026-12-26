"""Tests of the test report each CI job writes (docs/contracts/ci.md,
section 12): J47 to J51.

    python3 -B -m unittest discover -s tools/tests -t tools -p test_test_report.py -v

Every output read here is synthetic: written for these tests in the shapes
libtest and unittest print.
"""

import contextlib
import hashlib
import io
import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import check_workflow  # noqa: E402
import test_report as tr  # noqa: E402

# cargo test's output, with cargo's lines coloured as CARGO_TERM_COLOR=always
# makes them, in the build layout of the pinned release.
CARGO = """\
\x1b[1m\x1b[92m   Compiling\x1b[0m pneuma-x v0.1.0
\x1b[1m\x1b[92m     Running\x1b[0m unittests src/lib.rs (target/debug/build/pneuma-x/0117fc59ac7b8091/out/pneuma_x-0117fc59ac7b8091)

running 2 tests
test walk::tests::a_hop_is_refused ... ok
test walk::tests::panics_on_a_bad_code - should panic ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/vectors.rs (target/debug/build/pneuma-x/32e9dbdbc63e915a/out/vectors-32e9dbdbc63e915a)

running 4 tests
test t1_every_vector_reads ... ok
test t2_every_case_holds ... FAILED
test t3_all_pairs ... ignored, slow in a debug build
test t4_interleaved ... noise from a child process
ok

failures:

---- t2_every_case_holds stdout ----
test t2_every_case_holds ... this line is the test's own output, not a result

test result: FAILED. 2 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.47s

     Running tests/vectors.rs (target/debug/build/pneuma-y/4036222f7d714983/out/vectors-4036222f7d714983)

running 1 test
test t1_every_vector_reads ... ok

   Doc-tests pneuma_x

running 1 test
test crates/pneuma-x/src/lib.rs - walk (line 12) ... ok
"""

# unittest's verbose output, from Python 3.13.
UNIT = """\
test_a (tests.test_x.Reads.test_a) ... ok
test_b (tests.test_x.Reads.test_b)
A docstring's first line ... ok
test_c (tests.test_x.Reads.test_c) ... FAIL
test_d (tests.test_x.Reads.test_d) ... ERROR
test_e (tests.test_x.Reads.test_e) ... skipped 'no namespace here'
test_f (tests.test_x.Reads.test_f) ... expected failure
test_g (tests.test_x.Reads.test_g) ... unexpected success
test_h (tests.test_x.Reads.test_h) ...
  test_h (tests.test_x.Reads.test_h) (why='a') ... FAIL
test_i (tests.test_x.Reads.test_i) ... a child's stray line
ok
test_j (tests.test_x.Reads.test_j) ...
======================================================================
FAIL: test_c (tests.test_x.Reads.test_c)
----------------------------------------------------------------------
Ran 10 tests in 0.010s

FAILED (failures=2, errors=1, skipped=1)
"""

JOBS = ("rust", "macos", "windows", "vectors", "purity", "no-network", "snapshot-recall", "adapter")


class Reading(unittest.TestCase):
    def test_j47_libtest_s_plain_output_gives_each_test_and_its_result(self):
        got = tr.libtest(CARGO, Path("/nowhere"))
        self.assertEqual(
            got,
            [
                ("pneuma-x::lib::walk::tests::a_hop_is_refused", "ok"),
                ("pneuma-x::lib::walk::tests::panics_on_a_bad_code", "ok"),
                ("pneuma-x::vectors::t1_every_vector_reads", "ok"),
                ("pneuma-x::vectors::t2_every_case_holds", "failed"),
                ("pneuma-x::vectors::t3_all_pairs", "ignored"),
                ("pneuma-x::vectors::t4_interleaved", "ok"),
                ("pneuma-y::vectors::t1_every_vector_reads", "ok"),
                ("pneuma-x::doc::crates/pneuma-x/src/lib.rs - walk (line 12)", "ok"),
            ],
        )

    def test_j47_a_binary_in_the_older_layout_is_placed_by_its_dep_info(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            crate = root / "crates" / "pneuma-z"
            (crate / "tests").mkdir(parents=True)
            (crate / "Cargo.toml").write_text('[package]\nname = "pneuma-z"\n')
            deps = root / "target" / "debug" / "deps"
            deps.mkdir(parents=True)
            (deps / "props-0a1b2c3d4e5f6a7b.d").write_text(
                f"{deps}/props-0a1b2c3d4e5f6a7b: {crate}/tests/props.rs {crate}/tests/common/mod.rs\n"
            )
            text = (
                "     Running tests/props.rs (target/debug/deps/props-0a1b2c3d4e5f6a7b)\n"
                "test p1 ... ok\n"
                "     Running tests/other.rs (target/debug/deps/other-0a1b2c3d4e5f6a7b)\n"
                "test o1 ... ok\n"
            )
            self.assertEqual(tr.libtest(text, root), [("pneuma-z::props::p1", "ok"), ("?::other::o1", "ok")])

    def test_j48_unittest_s_verbose_output_gives_each_test_and_its_result(self):
        self.assertEqual(
            tr.unittest_(UNIT),
            [
                ("tests.test_x.Reads.test_a", "ok"),
                ("tests.test_x.Reads.test_b", "ok"),
                ("tests.test_x.Reads.test_c", "failed"),
                ("tests.test_x.Reads.test_d", "error"),
                ("tests.test_x.Reads.test_e", "skipped"),
                ("tests.test_x.Reads.test_f", "expected-failure"),
                ("tests.test_x.Reads.test_g", "unexpected-success"),
                ("tests.test_x.Reads.test_h", "failed"),
                ("tests.test_x.Reads.test_i", "ok"),
                ("tests.test_x.Reads.test_j", "unknown"),
            ],
        )
        # Before Python 3.11 the name in brackets stops at the class.
        self.assertEqual(tr.unittest_("test_a (test_x.Reads) ... ok\n"), [("test_x.Reads.test_a", "ok")])

    def test_j48_a_real_unittest_run_reads_back(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "test_sample.py").write_text(
                "import unittest\n\n"
                "class Sample(unittest.TestCase):\n"
                "    def test_passes(self):\n        pass\n\n"
                "    def test_fails(self):\n        '''Says why.'''\n        self.fail('planted')\n\n"
                "    def test_subtests(self):\n"
                "        for n in (1, 2):\n            with self.subTest(n=n):\n                self.assertEqual(n, 1)\n\n"
                "    @unittest.skip('not here')\n    def test_skips(self):\n        pass\n"
            )
            out = io.BytesIO()
            code = tr.run([sys.executable, "-B", "-m", "unittest", "discover", "-s", tmp, "-v"], root, out)
            self.assertEqual(code, 1)
            got = dict(tr.unittest_(out.getvalue().decode()))
            self.assertEqual(
                got,
                {
                    "test_sample.Sample.test_fails": "failed",
                    "test_sample.Sample.test_passes": "ok",
                    "test_sample.Sample.test_skips": "skipped",
                    "test_sample.Sample.test_subtests": "failed",
                },
            )


class Running(unittest.TestCase):
    def run_in(self, root, *command):
        out = io.BytesIO()
        return tr.run(list(command), root, out), out.getvalue()

    def test_j49_run_passes_output_through_keeps_a_copy_and_exits_as_its_command(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            script = "import sys; print('out'); sys.stdout.flush(); print('err', file=sys.stderr); sys.exit({})"
            code, out = self.run_in(root, sys.executable, "-c", script.format(0))
            self.assertEqual((code, out), (0, b"out\nerr\n"))
            code, out = self.run_in(root, sys.executable, "-c", script.format(3))
            self.assertEqual(code, 3)
            code, _ = self.run_in(root, sys.executable, "-c", "import os, signal; os.kill(os.getpid(), signal.SIGTERM)")
            self.assertEqual(code, 128 + 15)
            code, out = self.run_in(root, str(root / "no-such-command"))
            self.assertEqual(code, 127)
            self.assertIn(b"did not start", out)
            logs = root / "target" / "test-report"
            kept = [json.loads(line) for line in (logs / "commands.jsonl").read_text().splitlines()]
            self.assertEqual([k["exit"] for k in kept], [0, 3, 143, 127])
            self.assertEqual([k["log"] for k in kept], [f"command-{n}.log" for n in range(4)])
            self.assertEqual((logs / "command-0.log").read_bytes(), b"out\nerr\n")

    def test_j49_main_runs_the_rest_of_its_arguments_and_refuses_bad_ones(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(tr.main([]), 2)
            self.assertEqual(tr.main(["run"]), 2)
            self.assertEqual(tr.main(["other"]), 2)
        self.assertEqual(err.getvalue().count("usage:"), 3)


class Writing(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.env = {"GITHUB_JOB": "rust", "GITHUB_RUN_ID": "7", "GITHUB_RUN_ATTEMPT": "1",
                    "GITHUB_SHA": "a" * 40, "GITHUB_EVENT_NAME": "push"}
        vectors = self.root / "spikes" / "vectors" / "decide"
        vectors.mkdir(parents=True)
        (vectors / "case.json").write_text('{"case": 1}\n')
        (self.root / "spikes" / "vectors" / "lattice.json").write_text("{}\n")
        logs = self.root / "target" / "test-report"
        logs.mkdir(parents=True)
        (logs / "command-0.log").write_text(CARGO)
        (logs / "command-1.log").write_text(UNIT)
        (logs / "commands.jsonl").write_text(
            json.dumps({"command": ["cargo", "test", "--workspace", "--locked"], "exit": 101, "log": "command-0.log"})
            + "\n"
            + json.dumps({"command": ["python3", "-B", "-m", "unittest", "discover", "-s", "tools/tests", "-p", "test_*.py"],
                          "exit": 1, "log": "command-1.log"})
            + "\n"
        )

    def tearDown(self):
        self.tmp.cleanup()

    def written(self, *args, env=None):
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            code = tr.write(list(args), self.root, self.env if env is None else env,
                            lambda: "rustc 1.100.1 (x 2026-11-25)")
        path = self.root / "target" / "test-report.json"
        return code, (json.loads(path.read_text()) if path.is_file() else None)

    def test_j50_write_gives_the_job_rustc_vectors_commands_and_tests(self):
        code, report = self.written("--vectors")
        self.assertEqual(code, 0)
        self.assertEqual(
            {k: report[k] for k in ("format", "job", "run", "attempt", "commit", "event", "rustc")},
            {"format": "pneuma-test-report/0", "job": "rust", "run": "7", "attempt": "1", "commit": "a" * 40,
             "event": "push", "rustc": "rustc 1.100.1 (x 2026-11-25)"},
        )
        case = self.root / "spikes" / "vectors" / "decide" / "case.json"
        self.assertEqual(
            report["vectors"],
            [{"path": "spikes/vectors/decide/case.json", "sha256": hashlib.sha256(case.read_bytes()).hexdigest()},
             {"path": "spikes/vectors/lattice.json", "sha256": hashlib.sha256(b"{}\n").hexdigest()}],
        )
        self.assertEqual(
            report["commands"],
            [{"command": "cargo test --workspace --locked", "exit": 101, "kind": "libtest", "tests": 8},
             {"command": "python3 -B -m unittest discover -s tools/tests -p 'test_*.py'", "exit": 1,
              "kind": "unittest", "tests": 10}],
        )
        self.assertIn({"id": "pneuma-x::vectors::t2_every_case_holds", "result": "failed", "command": 0},
                      report["tests"])
        self.assertIn({"id": "tests.test_x.Reads.test_b", "result": "ok", "command": 1}, report["tests"])
        self.assertEqual(len(report["tests"]), 18)

    def test_j50_the_job_key_vectors_and_arguments(self):
        code, report = self.written("--job", "macos")
        self.assertEqual((code, report["job"], report["vectors"]), (0, "macos", []))
        env = dict(self.env)
        del env["GITHUB_JOB"]
        self.assertEqual(self.written(env=env)[0], 2)
        for args in (["--job"], ["--other"], ["vectors"]):
            with self.subTest(args=args):
                self.assertEqual(self.written(*args)[0], 2)

    def test_j50_a_job_that_kept_no_command_writes_an_empty_report(self):
        for f in (self.root / "target" / "test-report").iterdir():
            f.unlink()
        code, report = self.written()
        self.assertEqual((code, report["commands"], report["tests"]), (0, [], []))


class Workflow(unittest.TestCase):
    """J51: the jobs that run tests keep them for the report and upload it."""

    def setUp(self):
        text = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        self.jobs = check_workflow.load(text)["jobs"]

    def runs(self, step):
        run = step.get("run")
        return run.strip().splitlines() if isinstance(run, str) else []

    def test_j51_each_job_that_runs_tests_writes_and_keeps_its_report(self):
        for name in JOBS:
            with self.subTest(job=name):
                steps = self.jobs[name]["steps"]
                tests = [line for s in steps for line in self.runs(s)
                         if re.search(r"\bcargo test\b|-m unittest\b", line)]
                self.assertTrue(tests)
                for line in tests:
                    self.assertTrue(line.startswith(tr.REPORTED), line)
                writes = [i for i, s in enumerate(steps) if any("tools/test_report.py write" in r for r in self.runs(s))]
                uploads = [i for i, s in enumerate(steps) if str(s.get("uses", "")).startswith("actions/upload-artifact@")]
                self.assertEqual(len(writes), 1)
                self.assertEqual(len(uploads), 1)
                last_test = max(i for i, s in enumerate(steps) if any(r.startswith(tr.REPORTED) for r in self.runs(s)))
                self.assertLess(last_test, writes[0])
                self.assertLess(writes[0], uploads[0])
                self.assertEqual(steps[writes[0]].get("if"), "always()")
                up = steps[uploads[0]]
                self.assertRegex(up["uses"], r"^actions/upload-artifact@[0-9a-f]{40}$")
                self.assertEqual(up.get("if"), "always()")
                self.assertEqual(
                    up["with"],
                    {"name": f"test-report-{name}", "path": "target/test-report.json", "if-no-files-found": "error",
                     "retention-days": "90", "overwrite": "true"},
                )

    def test_j51_no_other_job_uploads_a_report(self):
        for name, job in self.jobs.items():
            if name in JOBS:
                continue
            with self.subTest(job=name):
                # Another artifact, such as the scale job's timings, is not a report.
                uploads = [s for s in job["steps"] if str(s.get("uses", "")).startswith("actions/upload-artifact@")]
                self.assertFalse(
                    [s for s in uploads
                     if str(s.get("with", {}).get("name", "")).startswith("test-report")
                     or "test-report" in str(s.get("with", {}).get("path", ""))]
                )
        self.assertEqual(tr.REPORTING, JOBS)


if __name__ == "__main__":
    unittest.main()
