"""docs/contracts/ci.md, sections 1 to 3: the namespace script, the canary,
and the workflow test over .github/workflows/ci.yml, each on the
repository and on planted faults. Each test's name begins with the case id
it covers."""

import contextlib
import errno
import io
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

import canary
import check_workflow as cw

ROOT = Path(__file__).resolve().parents[2]
CI = ROOT / ".github" / "workflows" / "ci.yml"
OFFLINE = ROOT / "tools" / "offline.sh"
CANARY = ROOT / "tools" / "canary.py"
BASH = shutil.which("bash") or "/bin/bash"
RUST_TESTS = "crates/pneuma-scan/tests/workflows.rs"


def can_make_namespace():
    """Whether offline.sh can make a namespace here, one way or the other."""
    for cmd in (
        ["unshare", "--user", "--map-current-user", "--net", "true"],
        ["sudo", "-n", "unshare", "--net", "true"],
    ):
        try:
            if subprocess.run(cmd, capture_output=True).returncode == 0:
                return True
        except OSError:
            pass
    return False


NAMESPACES = can_make_namespace()


def offline(state, *args, path=None):
    env = dict(os.environ, PNEUMA_OFFLINE_DIR=str(state))
    if path is not None:
        env["PATH"] = path
    return subprocess.run([BASH, str(OFFLINE), *args], cwd=ROOT, env=env, capture_output=True, text=True)


# --- 1. The namespace ---------------------------------------------------------


class Namespace(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.state = self.tmp / "ns"
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.addCleanup(offline, self.state, "close")

    def script(self, text):
        path = self.tmp / f"step{len(list(self.tmp.iterdir()))}.sh"
        path.write_text(text)
        return path

    def test_j1_open_fails_without_unshare_or_nsenter(self):
        empty = self.tmp / "bin"
        empty.mkdir()
        done = offline(self.state, "open", path=str(empty))
        self.assertEqual(done.returncode, 1)
        self.assertIn("offline: unshare is missing", done.stderr)
        (empty / "unshare").symlink_to(shutil.which("unshare") or "/usr/bin/unshare")
        done = offline(self.state, "open", path=str(empty))
        self.assertEqual(done.returncode, 1)
        self.assertIn("offline: nsenter is missing", done.stderr)
        self.assertFalse(self.state.exists())

    def test_j1_enter_and_bad_arguments_fail_with_no_namespace(self):
        done = offline(self.state, "enter", str(self.script("true\n")))
        self.assertEqual(done.returncode, 1)
        self.assertIn("no namespace is open", done.stderr)
        self.assertEqual(offline(self.state, "frobnicate").returncode, 2)
        self.assertEqual(offline(self.state).returncode, 2)

    @unittest.skipUnless(NAMESPACES, "no network namespace can be made here")
    def test_j2_steps_run_in_one_namespace_with_no_network(self):
        done = offline(self.state, "open")
        self.assertEqual(done.returncode, 0, done.stderr)
        ours = os.readlink("/proc/self/ns/net")
        probe = self.script(
            "readlink /proc/self/ns/net\nid -u\ngrep CapEff /proc/self/status\n"
            f"python3 -B {CANARY}\n"
        )
        first = offline(self.state, "enter", str(probe))
        second = offline(self.state, "enter", str(probe))
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
        lines = first.stdout.splitlines()
        self.assertNotEqual(lines[0], ours)
        self.assertEqual(lines[1], str(os.getuid()))
        if os.getuid() != 0:
            self.assertEqual(lines[2].split(), ["CapEff:", "0000000000000000"])
        self.assertIn("canary: passed", first.stdout)
        # Every step enters the same namespace.
        self.assertEqual(second.stdout.splitlines()[0], lines[0])
        # A step fails as a bash step does: -e and pipefail.
        self.assertNotEqual(offline(self.state, "enter", str(self.script("false\necho on\n"))).returncode, 0)
        self.assertNotEqual(offline(self.state, "enter", str(self.script("false | true\n"))).returncode, 0)
        again = offline(self.state, "open")
        self.assertEqual(again.returncode, 1)
        self.assertIn("already open", again.stderr)
        self.assertEqual(offline(self.state, "close").returncode, 0)
        self.assertFalse(self.state.exists())
        done = offline(self.state, "enter", str(probe))
        self.assertEqual(done.returncode, 1)
        self.assertIn("no namespace is open", done.stderr)

    def test_j46_close_removes_only_a_record(self):
        # Nothing open: nothing to do.
        self.assertEqual(offline(self.state, "close").returncode, 0)
        # A stale record, whose holder is gone, is removed with its folder.
        self.state.mkdir()
        for name, text in (("pid", "999999999"), ("pid.new", "1"), ("mode", "user"), ("net", "net:[1]")):
            (self.state / name).write_text(text + "\n")
        done = offline(self.state, "close")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertFalse(self.state.exists())
        # An empty folder holds nothing to lose.
        self.state.mkdir()
        self.assertEqual(offline(self.state, "close").returncode, 0)
        self.assertFalse(self.state.exists())
        # A folder that holds anything else, beside a record or not, is kept
        # whole.
        for other in ("notes.txt", ".hidden", "..dots", "pid.old"):
            self.state.mkdir()
            (self.state / "mode").write_text("user\n")
            (self.state / other).write_text("kept\n")
            done = offline(self.state, "close")
            self.assertEqual(done.returncode, 1, other)
            self.assertIn("is not only a namespace's record; nothing removed", done.stderr)
            self.assertEqual((self.state / other).read_text(), "kept\n")
            self.assertTrue((self.state / "mode").exists())
            shutil.rmtree(self.state)
        # A record's name that is a folder, and a folder reached through a
        # link, are kept too.
        self.state.mkdir()
        (self.state / "net").mkdir()
        self.assertEqual(offline(self.state, "close").returncode, 1)
        self.assertTrue((self.state / "net").is_dir())
        shutil.rmtree(self.state)
        target = self.tmp / "target"
        target.mkdir()
        (target / "mode").write_text("user\n")
        self.state.symlink_to(target)
        self.assertEqual(offline(self.state, "close").returncode, 1)
        self.assertTrue((target / "mode").exists())
        self.state.unlink()

    @unittest.skipUnless(NAMESPACES, "no network namespace can be made here")
    def test_j3_enter_refuses_when_the_holder_is_gone(self):
        self.assertEqual(offline(self.state, "open").returncode, 0)
        pid = int((self.state / "pid").read_text())
        if (self.state / "mode").read_text().strip() == "sudo":
            subprocess.run(["sudo", "-n", "kill", str(pid)], check=True)
        else:
            os.kill(pid, 9)
        done = offline(self.state, "enter", str(self.script("true\n")))
        self.assertEqual(done.returncode, 1)
        self.assertIn("the namespace's holder is gone", done.stderr)


# --- 2. The canary --------------------------------------------------------------


def raising(err):
    def call(*args, **kwargs):
        raise err

    return call


class Connected:
    def close(self):
        pass


class Canary(unittest.TestCase):
    def test_j4_a_connect_passes_only_on_no_route(self):
        for code in (errno.ENETUNREACH, errno.ENETDOWN):
            passed, said = canary.try_connect(("192.0.2.1", 443), raising(OSError(code, os.strerror(code))))
            self.assertTrue(passed, said)
        fails = [
            OSError(errno.ECONNREFUSED, "refused"),
            OSError(errno.EHOSTUNREACH, "no route to host"),
            OSError(errno.EPERM, "not permitted"),
            TimeoutError("timed out"),
            OSError("no number"),
        ]
        for err in fails:
            passed, said = canary.try_connect(("192.0.2.1", 443), raising(err))
            self.assertFalse(passed)
            self.assertIn("not with a network error", said)
        passed, said = canary.try_connect(("192.0.2.1", 443), lambda *a, **k: Connected())
        self.assertEqual((passed, said), (False, "connected"))

    def test_j5_a_lookup_passes_only_when_no_name_server_answers(self):
        passed, said = canary.try_lookup("example.com", raising(socket.gaierror(socket.EAI_AGAIN, "again")))
        self.assertTrue(passed, said)
        for err in (
            socket.gaierror(socket.EAI_NONAME, "not known"),
            socket.gaierror(socket.EAI_FAIL, "failure"),
            OSError(errno.ENETUNREACH, "unreachable"),
        ):
            passed, said = canary.try_lookup("example.com", raising(err))
            self.assertFalse(passed)
            self.assertIn("not with a network error", said)
        passed, said = canary.try_lookup("example.com", lambda *a: [("addr",)])
        self.assertEqual((passed, said), (False, "found 1 address(es)"))

    def test_j6_the_canary_fails_where_it_can_connect(self):
        server = socket.socket()
        server.bind(("127.0.0.1", 0))
        server.listen(1)
        self.addCleanup(server.close)
        port = server.getsockname()[1]
        done = subprocess.run(
            [sys.executable, "-B", str(CANARY), "--connect", f"127.0.0.1:{port}", "--lookup", "localhost"],
            capture_output=True,
            text=True,
        )
        self.assertEqual(done.returncode, 1, done.stdout)
        self.assertIn(f"TCP connect to 127.0.0.1:{port} connected", done.stdout)
        self.assertIn("lookup of localhost found", done.stdout)
        self.assertIn("canary: FAILED", done.stdout)

    def test_j42_the_canary_fails_unless_both_attempts_pass(self):
        connect_ok = (True, "failed: network is unreachable")
        lookup_ok = (True, "failed: temporary failure in name resolution")
        for connect, lookup in (
            (connect_ok, (False, "found 1 address(es)")),
            ((False, "connected"), lookup_ok),
            ((False, "connected"), (False, "found 1 address(es)")),
        ):
            out = io.StringIO()
            with unittest.mock.patch.object(canary, "try_connect", return_value=connect), unittest.mock.patch.object(
                canary, "try_lookup", return_value=lookup
            ):
                self.assertEqual(canary.main([], out=out), 1, (connect, lookup))
            self.assertIn("canary: FAILED", out.getvalue())
            self.assertNotIn("canary: passed", out.getvalue())
        out = io.StringIO()
        with unittest.mock.patch.object(canary, "try_connect", return_value=connect_ok), unittest.mock.patch.object(
            canary, "try_lookup", return_value=lookup_ok
        ):
            self.assertEqual(canary.main([], out=out), 0)
        self.assertIn("canary: passed: nothing leaves this namespace", out.getvalue())

    def test_j7_bad_arguments_exit_2(self):
        for argv in (["--connect", "nohost"], ["--connect", "h:0"], ["--connect"], ["--other", "x"]):
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(canary.main(argv, out=io.StringIO()), 2, argv)

    def test_j7_the_defaults_are_a_public_address_and_name(self):
        self.assertEqual(canary.CONNECT, ("1.1.1.1", 443))
        self.assertEqual(canary.LOOKUP, "example.com")


# --- 3. The workflow test -------------------------------------------------------


def job_steps(text):
    """(lines, [(start, end)]) for the steps of the no-network job: each
    step from its dash to the next step's dash or the end of the list."""
    lines = text.splitlines(keepends=True)
    start = lines.index(f"  {cw.JOB}:\n")
    steps_at = next(i for i in range(start, len(lines)) if lines[i] == "    steps:\n")
    spans, i = [], steps_at + 1
    while i < len(lines):
        line = lines[i]
        if line.strip() and len(line) - len(line.lstrip(" ")) <= 4:
            break
        if line.startswith("      - "):
            spans.append([i, None])
        i += 1
    for k, span in enumerate(spans):
        span[1] = spans[k + 1][0] if k + 1 < len(spans) else i
    return lines, [tuple(s) for s in spans]


def find(text, needle):
    """The index of the job's one step whose text holds `needle`."""
    lines, spans = job_steps(text)
    found = [k for k, (a, b) in enumerate(spans) if needle in "".join(lines[a:b])]
    assert len(found) == 1, (needle, found)
    return found[0]


def remove(text, needle):
    lines, spans = job_steps(text)
    a, b = spans[find(text, needle)]
    return "".join(lines[:a] + lines[b:])


def move_after(text, needle, after):
    """The step holding `needle` moved to just after the one holding `after`."""
    lines, spans = job_steps(text)
    a, b = spans[find(text, needle)]
    step = lines[a:b]
    rest = lines[:a] + lines[b:]
    lines2, spans2 = job_steps("".join(rest))
    at = spans2[find("".join(rest), after)][1]
    return "".join(lines2[:at] + step + lines2[at:])


def edit(text, needle, old, new):
    lines, spans = job_steps(text)
    a, b = spans[find(text, needle)]
    step = "".join(lines[a:b])
    assert step.count(old) == 1, (old, step)
    return "".join(lines[:a]) + step.replace(old, new) + "".join(lines[b:])


def insert_after(text, after, step):
    lines, spans = job_steps(text)
    at = spans[find(text, after)][1]
    return "".join(lines[:at]) + step + "".join(lines[at:])


TEXT = CI.read_text(encoding="utf-8")
CANARY_STEP = "name: canary"
TESTS_STEP = cw.TESTS
OPEN_STEP = cw.OPEN
FETCH_STEP = cw.FETCH
SHELL_LINE = f"        shell: {cw.SHELL}\n"
GUARD_LINE = f"        run: {cw.GUARD}\n"

# Each planted fault, with the rule that alone must catch it (J17).
FAULTS = {
    "canary removed": (lambda t: remove(t, CANARY_STEP), "rule_canary"),
    "canary after the tests": (lambda t: move_after(t, CANARY_STEP, TESTS_STEP), "rule_canary"),
    "tests without --offline": (lambda t: edit(t, TESTS_STEP, " --offline", ""), "rule_tests"),
    "fetch removed": (lambda t: remove(t, FETCH_STEP), "rule_fetch"),
    "open removed": (lambda t: remove(t, OPEN_STEP), "rule_open"),
    "a step outside after the open": (
        lambda t: insert_after(t, CANARY_STEP, "      - name: a step outside\n        run: echo outside\n"),
        "rule_inside",
    ),
    "cargo builds before the open": (
        lambda t: insert_after(t, FETCH_STEP, "      - name: build\n        run: cargo build --release\n"),
        "rule_before",
    ),
    "the canary may fail softly": (
        lambda t: edit(t, CANARY_STEP, "name: canary\n", "name: canary\n        continue-on-error: true\n"),
        "rule_unconditional",
    ),
    "the job runs on macOS": (lambda t: t.replace("  no-network:\n    name: release tests with no network\n    runs-on: ubuntu-latest", "  no-network:\n    name: release tests with no network\n    runs-on: macos-latest"), "rule_job"),
    "no pull requests": (lambda t: t.replace("\n  pull_request:\n", "\n", 1), "rule_triggers"),
    "the rust job without the toolchain tests": (lambda t: t.replace(GUARD_LINE, ""), "rule_guard"),
}


class Workflow(unittest.TestCase):
    def assertFails(self, text, *pieces):
        problems = cw.check(text)
        self.assertTrue(problems, "the fault passed")
        for piece in pieces:
            self.assertTrue(any(piece in p for p in problems), (piece, problems))
        return problems

    def test_j8_the_repository_passes(self):
        self.assertEqual(cw.check(TEXT), [])
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(cw.main([]), 0)
        self.assertIn("runs canary, then the tests in it", out.getvalue())

    def test_j9_the_canary_step_removed_fails(self):
        self.assertFails(remove(TEXT, CANARY_STEP), "0 steps are named canary")

    def test_j10_the_canary_step_moved_after_the_tests_fails(self):
        moved = move_after(TEXT, CANARY_STEP, TESTS_STEP)
        self.assertLess(moved.index(TESTS_STEP), moved.index(CANARY_STEP))
        self.assertFails(moved, "(canary) comes after", "(Release tests with no network)")

    def test_j11_the_canary_out_of_place_out_of_the_namespace_or_changed_fails(self):
        self.assertFails(move_after(TEXT, CANARY_STEP, FETCH_STEP), "(canary) comes before the namespace opens")
        self.assertFails(edit(TEXT, CANARY_STEP, SHELL_LINE, ""), "(canary) is not in the namespace")
        self.assertFails(
            edit(TEXT, CANARY_STEP, "tools/canary.py\n", "tools/canary.py --connect 127.0.0.1:9\n"),
            "does not run python3 -B tools/canary.py",
        )
        self.assertFails(edit(TEXT, CANARY_STEP, "name: canary", "name: Canary"), "0 steps are named canary")
        twice = insert_after(TEXT, CANARY_STEP, f"      - name: canary\n{SHELL_LINE}        run: {cw.CANARY_RUN}\n")
        self.assertFails(twice, "2 steps are named canary")

    def test_j11_a_near_shell_or_a_test_step_before_the_canary_fails(self):
        # The shell is compared whole: a near miss enters no namespace.
        for shell in ("bash tools/offline.sh enter {0} ", "bash tools/offline.sh  enter {0}", "bash tools/offline.sh enter2 {0}"):
            near = edit(TEXT, CANARY_STEP, SHELL_LINE, f"        shell: '{shell}'\n")
            self.assertFails(near, "(canary) is not in the namespace")
        # Any step that runs cargo test counts, not only the release tests.
        early = insert_after(TEXT, OPEN_STEP, f"      - name: early tests\n{SHELL_LINE}        run: cargo test -p x\n")
        self.assertFails(early, "(canary) comes after step", "(early tests)")

    def test_j12_the_tests_without_their_flags_or_out_of_the_namespace_fail(self):
        for flag in (" --offline", " --release", " --locked", " --workspace"):
            self.assertFails(edit(TEXT, TESTS_STEP, flag, ""), f"no step runs {cw.TESTS}")
        self.assertFails(edit(TEXT, TESTS_STEP, SHELL_LINE, ""), "runs tests outside the namespace")
        soft = edit(TEXT, TESTS_STEP, f"run: {cw.TESTS}", f"run: {cw.TESTS} || true")
        self.assertFails(soft, f"no step runs {cw.TESTS}")

    def test_j13_the_fetch_missing_or_late_fails(self):
        self.assertFails(remove(TEXT, FETCH_STEP), f"no step runs {cw.FETCH} outside the namespace")
        self.assertFails(move_after(TEXT, FETCH_STEP, OPEN_STEP), "fetches after the namespace opens")

    def test_j14_no_open_two_opens_or_a_moved_record_fails(self):
        self.assertFails(remove(TEXT, OPEN_STEP), "0 steps run bash tools/offline.sh open, not one")
        twice = insert_after(TEXT, CANARY_STEP, f"      - run: {cw.OPEN}\n")
        self.assertFails(twice, "2 steps run bash tools/offline.sh open, not one")
        inside = edit(TEXT, OPEN_STEP, f"run: {cw.OPEN}", f"shell: {cw.SHELL}\n        run: {cw.OPEN}")
        self.assertFails(inside, "opens the namespace from inside one")
        moved = edit(TEXT, CANARY_STEP, "name: canary\n", "name: canary\n        env:\n          PNEUMA_OFFLINE_DIR: /tmp/other\n")
        self.assertFails(moved, "(canary) sets PNEUMA_OFFLINE_DIR")

    def test_j15_a_step_outside_after_the_open_or_cargo_before_it_fails(self):
        self.assertFails(FAULTS["a step outside after the open"][0](TEXT), "runs outside the namespace after it opens")
        self.assertFails(FAULTS["cargo builds before the open"][0](TEXT), "(build) runs Cargo before the namespace opens")

    def test_j15_the_step_right_after_the_open_and_cargo_after_another_command_count(self):
        right_after = insert_after(TEXT, OPEN_STEP, "      - name: right after\n        run: echo outside\n")
        self.assertFails(right_after, "(right after) runs outside the namespace after it opens")
        for run in ("echo; cargo build", "true && cargo check --locked", "(cargo build)"):
            later = insert_after(TEXT, FETCH_STEP, f"      - name: build\n        run: {run}\n")
            self.assertFails(later, "(build) runs Cargo before the namespace opens")
        # A longer word that holds cargo is not Cargo.
        named = insert_after(TEXT, FETCH_STEP, "      - name: list\n        run: echo cargos mycargo\n")
        self.assertEqual(cw.check(named), [])

    def test_j52_only_the_report_s_upload_runs_outside_after_the_tests(self):
        upload, write = "name: test-report-no-network", "tools/test_report.py write"
        # The repository's job: the report written in the namespace, then
        # kept by the upload action, the one step outside it.
        self.assertEqual(cw.check(TEXT), [])
        lines, spans = job_steps(TEXT)
        a, b = spans[find(TEXT, write)]
        self.assertIn(SHELL_LINE, "".join(lines[a:b]))
        self.assertFails(move_after(TEXT, upload, CANARY_STEP), "(Keep the test report) runs outside the namespace")
        self.assertFails(edit(TEXT, write, SHELL_LINE, ""), "(The test report) runs outside the namespace")
        self.assertFails(edit(TEXT, upload, "        with:\n", "        run: echo kept\n        with:\n"),
                         "(Keep the test report) runs outside the namespace")
        self.assertFails(edit(TEXT, upload, "actions/upload-artifact@", "actions/cache@"),
                         "(Keep the test report) runs outside the namespace")
        cmd = ("python3 -I tools/test_report.py run cargo test --manifest-path "
               "spikes/browser-capture/Cargo.toml --locked --offline --release --test framing")
        self.assertGreater(find(TEXT, cmd), find(TEXT, CANARY_STEP))
        self.assertFails(edit(TEXT, cmd, SHELL_LINE, ""), "runs tests outside the namespace")
        self.assertFails(remove(TEXT, TESTS_STEP), f"no step runs {cw.TESTS}")

        # With no step that runs either suite, nothing outside is let through.
        no_tests = remove(remove(TEXT, TESTS_STEP), cmd)
        self.assertFails(no_tests, "(Keep the test report) runs outside the namespace")

    def test_j16_a_step_or_job_that_may_be_skipped_or_soft_fails(self):
        for needle, name in ((CANARY_STEP, "canary"), (FETCH_STEP, None), (OPEN_STEP, None), (TESTS_STEP, None)):
            for key in ("if: false", "continue-on-error: true"):
                lines, spans = job_steps(TEXT)
                a, _ = spans[find(TEXT, needle)]
                planted = "".join(lines[: a + 1]) + f"        {key}\n" + "".join(lines[a + 1 :])
                self.assertFails(planted, f"has {key.split(':')[0]}")
        job = TEXT.replace("    name: release tests with no network\n", "    name: release tests with no network\n    if: false\n")
        self.assertFails(job, "job no-network has if")
        self.assertFails(FAULTS["the job runs on macOS"][0](TEXT), "does not run on an ubuntu runner")
        windows = TEXT.replace(
            "    name: release tests with no network\n    runs-on: ubuntu-latest",
            "    name: release tests with no network\n    runs-on: windows-latest",
        )
        self.assertFails(windows, "does not run on an ubuntu runner")
        self.assertFails(FAULTS["no pull requests"][0](TEXT), "does not run on pull_request")
        self.assertFails(TEXT.replace("  no-network:\n", "  no-network-later:\n"), "no job no-network")

    def test_j44_the_rust_job_runs_the_toolchain_tests(self):
        self.assertEqual(TEXT.count(GUARD_LINE), 1)
        guarded = TEXT.index(GUARD_LINE)
        # The step removed, given twice, changed, or soft; the job soft.
        self.assertFails(TEXT.replace(GUARD_LINE, ""), "0 steps of job rust run")
        self.assertFails(TEXT.replace(GUARD_LINE, GUARD_LINE.replace(" -v", "")), "0 steps of job rust run")
        twice = TEXT[:guarded] + GUARD_LINE + f"      - name: again\n{GUARD_LINE}" + TEXT[guarded + len(GUARD_LINE) :]
        self.assertFails(twice, "2 steps of job rust run")
        for key in ("if: false", "continue-on-error: true", "shell: bash -c 'true' {0}"):
            planted = TEXT[:guarded] + f"        {key}\n" + TEXT[guarded:]
            self.assertFails(planted, f"job rust: step", f"has {key.split(':')[0]}")
        for key in ("if: false", "continue-on-error: true"):
            planted = TEXT.replace("    name: fmt, clippy and tests\n", f"    name: fmt, clippy and tests\n    {key}\n")
            self.assertFails(planted, f"job rust has {key.split(':')[0]}")
        self.assertFails(TEXT.replace("  rust:\n", "  rust-later:\n"), "0 steps of job rust run")
        self.assertEqual(
            cw.GUARD,
            "python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py -v",
        )
        # The toolchain tests run without the report's prefix fail too.
        self.assertFails(TEXT.replace(GUARD_LINE, GUARD_LINE.replace(cw.REPORTED, "")), "0 steps of job rust run")

    def test_j17_each_rule_alone_catches_one_planted_fault(self):
        caught = set()
        for fault, (plant, rule_name) in FAULTS.items():
            text = plant(TEXT)
            rule = getattr(cw, rule_name)
            self.assertIn(rule, cw.RULES)
            self.assertTrue(cw.check(text), fault)
            without = tuple(r for r in cw.RULES if r is not rule)
            self.assertEqual(cw.check(text, without), [], fault)
            caught.add(rule)
        self.assertEqual(caught, set(cw.RULES))

    def test_j19_main_names_the_file_and_each_problem(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "ci.yml")
            path.write_text(remove(TEXT, CANARY_STEP))
            with contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(cw.main([str(path)]), 1)
            self.assertIn(f"{path}: 0 steps are named canary", err.getvalue())
            path.write_text("on:\n\tpush:\n")
            with contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(cw.main([str(path)]), 1)
            self.assertIn("not read: line 2: a tab in indentation", err.getvalue())
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(cw.main(["a", "b"]), 2)


class Reader(unittest.TestCase):
    def test_j18_a_comment_after_a_plain_scalar_and_an_empty_block_read_as_written(self):
        text = "a: value # a note\nb: a#b\nc: |\nd: x\ne:\n  - run: |\n    name: y\n"
        self.assertEqual(
            cw.load(text),
            {"a": "value", "b": "a#b", "c": "", "d": "x", "e": [{"run": "", "name": "y"}]},
        )

    def test_j18_the_reader_reads_the_yaml_this_repository_writes(self):
        text = (
            "# a comment\n"
            "name: ci\n"
            "on:\n"
            "  push:\n"
            "  pull_request:\n"
            "env:\n"
            "  A: \"x \\\"y\\\" \\\\ z\"  # a comment\n"
            "  B: 'it''s'\n"
            "  C: ${{ github.sha }}\n"
            "jobs:\n"
            "  one:\n"
            "    steps:\n"
            "      - uses: a/b@v1\n"
            "        with:\n"
            "          n: 22\n"
            "      # between steps\n"
            "      - name: two\n"
            "        run: |\n"
            "          echo a\n"
            "\n"
            "            # kept, as text\n"
            "          echo b\n"
            "\n"
            "      - run: |-\n"
            "          last\n"
            "      -\n"
            "        nested: yes\n"
            "      - plain\n"
            "    list:\n"
            "      - - inner\n"
        )
        self.assertEqual(
            cw.load(text),
            {
                "name": "ci",
                "on": {"push": None, "pull_request": None},
                "env": {"A": 'x "y" \\ z', "B": "it's", "C": "${{ github.sha }}"},
                "jobs": {
                    "one": {
                        "steps": [
                            {"uses": "a/b@v1", "with": {"n": "22"}},
                            {"name": "two", "run": "echo a\n\n  # kept, as text\necho b\n"},
                            {"run": "last"},
                            {"nested": "yes"},
                            "plain",
                        ],
                        "list": [["inner"]],
                    }
                },
            },
        )

    def test_j18_the_reader_refuses_what_it_does_not_take(self):
        refused = {
            "a:\n\tb: c\n": "a tab in indentation",
            "---\na: b\n": "a document marker",
            "a: [b, c]\n": "does not take: [",
            "a: {b: c}\n": "does not take: {",
            "a: &x b\n": "does not take: &",
            "a: *x\n": "does not take: *",
            "a: !tag b\n": "does not take: !",
            "a: >\n  b\n": "does not take: >",
            "a: b\n  c\n": "a value continues on the next line",
            "a: b\na: c\n": "key a given twice",
            "a: b: c\n": "a colon and a space inside a plain value",
            "a: 'b\n": "does not close on its line",
            'a: "b\n': "does not close on its line",
            'a: "\\x41"\n': "an escape this reader does not take",
            "a: |+\n  b\n": "block scalar header",
            "a: - b\n": "a sequence on a key's line",
            "a:\n  - b\n  c: d\n": "expected a dash",
            "a:\n    b: c\n  d: e\n": "unexpected indentation",
            "a: |\n    b\n   c\n  d: e\n": "less indented than its first",
            "- a\nb: c\n": "expected a dash",
            "just text\n": "a value must follow a key or a dash",
            '"a": b\n': "a value must follow a key or a dash",
        }
        for text, message in refused.items():
            with self.assertRaises(cw.YamlError, msg=text) as ctx:
                cw.load(text)
            self.assertIn(message, str(ctx.exception), text)

    def test_j18_the_reader_reads_the_workflow_files(self):
        for path in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
            doc = cw.load(path.read_text(encoding="utf-8"))
            self.assertIn("jobs", doc, path)
            self.assertTrue(re.fullmatch(r"[a-z-]+", doc["name"]), path)


class Contract(unittest.TestCase):
    def test_j26_every_case_has_a_test_and_every_test_a_case(self):
        from ref import cases
        from tests import test_hand_mutants, test_test_report, test_toolchain

        ids = cases.case_ids((ROOT / "docs" / "contracts" / "ci.md").read_text(encoding="utf-8"))
        loader = unittest.TestLoader()
        named = set()
        for module in (sys.modules[__name__], test_hand_mutants, test_toolchain, test_test_report):
            for value in vars(module).values():
                if isinstance(value, type) and issubclass(value, unittest.TestCase):
                    named.update(loader.getTestCaseNames(value))
        prefixes = set()
        for name in named:
            m = re.match(r"test_(j[1-9][0-9]*)_", name)
            self.assertIsNotNone(m, f"{name} names no case")
            prefixes.add(m.group(1).upper())
        # The Rust tests that cargo test runs for this contract (J45).
        rust = (ROOT / RUST_TESTS).read_text(encoding="utf-8")
        tests = re.findall(r"#\[test\]\s*fn (\w+)", rust)
        self.assertTrue(tests)
        for name in tests:
            m = re.match(r"(j[1-9][0-9]*)_", name)
            self.assertIsNotNone(m, f"{name} names no case")
            prefixes.add(m.group(1).upper())
        self.assertEqual(sorted(prefixes, key=lambda c: int(c[1:])), ids)


if __name__ == "__main__":
    unittest.main()
