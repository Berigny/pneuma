"""docs/contracts/ci.md, sections 6 to 9: the toolchain pin, its check in
every pinned job, the stable job's report, and the rules for the jobs that
use the pin, each on the repository and on planted faults. Each test's name
begins with the case id it covers."""

import contextlib
import copy
import io
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import check_workflow as cw
import toolchain as tc

ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / "tools" / "toolchain.py"
PIN_TEXT = (ROOT / tc.PIN).read_text(encoding="utf-8")
CI_TEXT = (ROOT / tc.CI).read_text(encoding="utf-8")
MUTANTS_TEXT = (ROOT / tc.MUTANTS).read_text(encoding="utf-8")
CHANNEL, UNICODE, _ = tc.read_pin(PIN_TEXT)

# A stand-in for rustc: it answers -vV with FAKE_RELEASE, and "builds" the
# probe into a script that prints FAKE_UNICODE. It logs its arguments.
FAKE_RUSTC = """#!/usr/bin/env python3
import os, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a") as log:
    log.write(" ".join(args) + "\\n")
if args == ["-vV"]:
    if os.environ.get("FAKE_VV"):
        print(os.environ["FAKE_VV"])
    elif os.environ.get("FAKE_NO_RELEASE"):
        print("rustc, of no release")
    else:
        release = os.environ["FAKE_RELEASE"]
        print(f"rustc {release} (0123456789 2026-01-01)\\nbinary: rustc\\nrelease: {release}")
    sys.exit(0)
if "-o" in args:
    if os.environ.get("FAKE_BUILD_FAILS"):
        print("error: the probe does not build", file=sys.stderr)
        sys.exit(1)
    assert "char::UNICODE_VERSION" in open(args[-1]).read()
    out = args[args.index("-o") + 1]
    with open(out, "w") as f:
        f.write("#!/bin/sh\\necho '" + os.environ["FAKE_UNICODE"] + "'\\nexit " + os.environ.get("FAKE_PROBE_EXIT", "0") + "\\n")
    os.chmod(out, 0o755)
    sys.exit(0)
sys.exit(3)
"""


class Fixture(unittest.TestCase):
    """A root holding a pin, and a stand-in rustc first on the path."""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.root = self.tmp / "root"
        self.root.mkdir()
        (self.root / tc.PIN).write_text(PIN_TEXT)
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        fake = bin_dir / "rustc"
        fake.write_text(FAKE_RUSTC)
        fake.chmod(fake.stat().st_mode | stat.S_IXUSR)
        self.log = self.tmp / "rustc.log"
        self.env = dict(os.environ, PATH=f"{bin_dir}{os.pathsep}{os.environ.get('PATH', '')}", FAKE_LOG=str(self.log))
        self.env.pop("GITHUB_ACTIONS", None)

    def run_tool(self, *args, release=CHANNEL, unicode=UNICODE, **env):
        environ = dict(self.env, FAKE_RELEASE=release, FAKE_UNICODE=unicode, **env)
        return subprocess.run(
            [sys.executable, "-B", str(TOOL), "--root", str(self.root), *args],
            env=environ,
            capture_output=True,
            text=True,
        )

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []


# --- 6. The pin -----------------------------------------------------------------


class Pin(unittest.TestCase):
    def test_j27_the_repository_pins_an_exact_release_and_records_its_unicode_version(self):
        channel, unicode, problems = tc.read_pin(PIN_TEXT)
        self.assertEqual(problems, [])
        self.assertRegex(channel, tc.RELEASE)
        self.assertRegex(unicode, tc.RELEASE)

    def test_j27_every_problem_with_a_pin_is_reported(self):
        good = '[toolchain]\nchannel = "1.100.1"\ncomponents = ["rustfmt", "clippy"]\n\n[recorded]\nchar-unicode-version = "18.0.0"\n'
        self.assertEqual(tc.read_pin(good), ("1.100.1", "18.0.0", []))
        for channel in ('"stable"', '"1.100"', '"nightly-2026-11-01"', '"1.100.1-x86_64-unknown-linux-gnu"', '"01.100.1"', "1"):
            _, _, problems = tc.read_pin(good.replace('"1.100.1"', channel))
            self.assertEqual(len(problems), 1, channel)
            self.assertIn("channel is not an exact release", problems[0])
        faults = {
            good + "[other]\nx = 1\n": "a table rustup and this check do not read: [other]",
            good.replace("[toolchain]\n", '[toolchain]\npath = "/opt/rust"\n'): "[toolchain] has path",
            good.replace('"rustfmt", ', ""): "components do not include rustfmt",
            good.replace(', "clippy"', ""): "components do not include clippy",
            good.replace('"18.0.0"', '"18.0"'): "char-unicode-version is not a version",
            good.replace('"18.0.0"', "18"): "char-unicode-version is not a version",
            good + 'release-date = "2026-11-25"\n': "[recorded] has release-date",
            good.split("\n[recorded]")[0]: "no [recorded] table",
            good.split("[recorded]")[1]: "no [toolchain] table",
            "[toolchain\n": "not TOML",
        }
        for text, message in faults.items():
            _, _, problems = tc.read_pin(text)
            self.assertTrue(any(message in p for p in problems), (message, problems))
        everything = "[toolchain]\nchannel = \"stable\"\n[recorded]\n"
        _, _, problems = tc.read_pin(everything)
        self.assertEqual(len(problems), 4, problems)


class Check(Fixture):
    def test_j28_the_pinned_release_and_unicode_version_pass(self):
        done = self.run_tool("check")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn(f"rustc {CHANNEL} (0123456789 2026-01-01): the release rust-toolchain.toml pins", done.stdout)
        self.assertIn(f"char::UNICODE_VERSION is {UNICODE}, as recorded beside the pin", done.stdout)
        self.assertEqual(done.stderr, "")
        # rustc runs in the root, so rustup chooses the toolchain Cargo would.
        self.assertEqual(self.calls()[0], "-vV")
        self.assertRegex(self.calls()[1], r"^--edition 2021 -o \S+probe \S+probe\.rs$")

    def test_j28_another_release_or_unicode_version_fails_naming_both(self):
        done = self.run_tool("check", release="1.101.0")
        self.assertEqual(done.returncode, 1)
        self.assertIn(f"rust-toolchain.toml pins {CHANNEL}, but the rustc here is 1.101.0", done.stderr)
        self.assertIn("char::UNICODE_VERSION is", done.stdout)
        done = self.run_tool("check", unicode="19.0.0")
        self.assertEqual(done.returncode, 1)
        self.assertIn(f"char::UNICODE_VERSION is 19.0.0 here, but {UNICODE} is recorded beside the pin", done.stderr)
        # A release the pin's is a prefix of is another release.
        done = self.run_tool("check", release=CHANNEL + "0")
        self.assertEqual(done.returncode, 1)
        self.assertIn(f"rust-toolchain.toml pins {CHANNEL}, but the rustc here is {CHANNEL}0", done.stderr)
        done = self.run_tool("check", release="1.89.0", unicode="16.0.0")
        self.assertEqual(done.returncode, 1)
        self.assertIn("the rustc here is 1.89.0", done.stderr)
        self.assertIn("char::UNICODE_VERSION is 16.0.0 here", done.stderr)

    def test_j29_a_rustc_that_cannot_answer_exits_2(self):
        for env, message in (
            ({"FAKE_NO_RELEASE": "1"}, "rustc -vV names no release"),
            ({"FAKE_BUILD_FAILS": "1"}, "the probe does not build"),
        ):
            done = self.run_tool("check", **env)
            self.assertEqual(done.returncode, 2, env)
            self.assertIn(message, done.stderr)
        done = self.run_tool("check", unicode="eighteen")
        self.assertEqual(done.returncode, 2)
        self.assertIn("the probe printed no Unicode version: 'eighteen'", done.stderr)
        done = self.run_tool("check", PATH=str(self.tmp / "empty"))
        self.assertEqual(done.returncode, 2)
        self.assertIn("rustc could not run", done.stderr)

    def test_j29_a_release_line_out_of_place_or_a_probe_that_fails_exits_2(self):
        # Only a whole line `release: <one word>` names the release.
        for vv in (
            f"rustc {CHANNEL}\nbinary: rustc\nnot-release: {CHANNEL}",
            f"rustc {CHANNEL}\nbinary: rustc\nrelease: {CHANNEL} and more",
            f"rustc {CHANNEL}\nbinary: rustc release: {CHANNEL}",
        ):
            done = self.run_tool("check", FAKE_VV=vv)
            self.assertEqual(done.returncode, 2, vv)
            self.assertIn("rustc -vV names no release", done.stderr)
        # A probe that prints a version but fails proves nothing.
        done = self.run_tool("check", FAKE_PROBE_EXIT="3")
        self.assertEqual(done.returncode, 2)
        self.assertIn(f"the probe printed no Unicode version: '{UNICODE}'", done.stderr)

    def test_j29_a_pin_with_a_problem_fails_before_rustc_runs(self):
        (self.root / tc.PIN).write_text(PIN_TEXT.replace(f'"{CHANNEL}"', '"stable"'))
        done = self.run_tool("check")
        self.assertEqual(done.returncode, 1)
        self.assertIn("channel is not an exact release", done.stderr)
        self.assertEqual(self.calls(), [])
        (self.root / tc.PIN).unlink()
        done = self.run_tool("check")
        self.assertEqual(done.returncode, 1)
        self.assertIn("not read", done.stderr)


class Here(unittest.TestCase):
    def test_j30_the_rustc_here_is_the_pinned_release(self):
        done = subprocess.run([sys.executable, "-B", str(TOOL), "check"], capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn(f"rustc {CHANNEL} (", done.stdout)
        self.assertIn(f"char::UNICODE_VERSION is {UNICODE}, as recorded", done.stdout)


class Report(Fixture):
    def test_j31_report_says_how_the_newest_release_differs_and_passes(self):
        done = self.run_tool("report", release="1.101.0", unicode="19.0.0")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn(f"rustc 1.101.0 (0123456789 2026-01-01): newer than the pinned {CHANNEL}", done.stdout)
        self.assertIn(f"char::UNICODE_VERSION is 19.0.0 here and {UNICODE} beside the pin", done.stdout)
        self.assertNotIn("::warning", done.stdout)
        done = self.run_tool("report", release="1.101.0", unicode="19.0.0", GITHUB_ACTIONS="true")
        self.assertEqual(done.returncode, 0)
        self.assertIn(
            f"::warning title=Unicode version::char::UNICODE_VERSION is 19.0.0 on rustc 1.101.0 and {UNICODE} on the pinned {CHANNEL}",
            done.stdout,
        )
        done = self.run_tool("report", GITHUB_ACTIONS="true")
        self.assertEqual(done.returncode, 0)
        self.assertIn(": the pinned release", done.stdout)
        self.assertIn("as recorded beside the pin", done.stdout)
        self.assertNotIn("::warning", done.stdout)
        done = self.run_tool("report", release="1.99.0")
        self.assertIn(f"older than the pinned {CHANNEL}", done.stdout)
        # Releases compare as numbers, not as text.
        self.assertTrue(tc.key("1.100.0") > tc.key("1.99.9"))
        done = self.run_tool("report", release=CHANNEL + "0")
        self.assertIn(f"rustc {CHANNEL}0 (0123456789 2026-01-01): newer than the pinned {CHANNEL}", done.stdout)
        major, minor, update = CHANNEL.split(".")
        done = self.run_tool("report", release=f"{major}.{minor}.{int(update) + 9}")
        self.assertIn("newer than the pinned", done.stdout)
        done = self.run_tool("report", release=f"{major}.{int(minor) - 1}.{int(update) + 10}")
        self.assertIn("older than the pinned", done.stdout)

    def test_j31_report_without_a_readable_pin_exits_2(self):
        (self.root / tc.PIN).write_text("[toolchain]\n")
        done = self.run_tool("report")
        self.assertEqual(done.returncode, 2)
        self.assertEqual(self.calls(), [])
        done = self.run_tool("report", FAKE_BUILD_FAILS="1")
        self.assertEqual(done.returncode, 2)


class Usage(unittest.TestCase):
    def test_j32_bad_arguments_exit_2(self):
        for argv in ([], ["checks"], ["check", "report"], ["--root"], ["--root", "x"], ["check", "--root", "x"]):
            with contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(tc.main(argv), 2, argv)
            self.assertIn("usage:", err.getvalue())


# --- 7 to 9. The jobs that use the pin -----------------------------------------------


FLOWS = {tc.CI: cw.load(CI_TEXT), tc.MUTANTS: cw.load(MUTANTS_TEXT)}


def flows():
    return copy.deepcopy(FLOWS)


def job(f, name, path=tc.CI):
    return f[path]["jobs"][name]


def at(j, run=None, uses=None, name=None):
    """The index of the job's one step that runs `run`, uses `uses` or is
    named `name`."""
    found = [
        i
        for i, s in enumerate(j["steps"])
        if (run is not None and tc.run_of(s) == run.strip())
        or (uses is not None and s.get("uses") == uses)
        or (name is not None and s.get("name") == name)
    ]
    assert len(found) == 1, (run, uses, name, found)
    return found[0]


def step(j, **how):
    return j["steps"][at(j, **how)]


RUST_STEPS = [s for s in tc.cargo_steps(FLOWS[tc.CI]["jobs"]["rust"])]
CLIPPY = "cargo clippy --workspace --all-targets --locked -- -D warnings"
SPIKE = tc.REPORTED + "cargo test --locked -p pneuma-lattice -p pneuma-walks -p pneuma-codes -p pneuma-depth"


def plant_rust_toolchain(f):
    """The rust job takes dtolnay/rust-toolchain@stable instead of the pin."""
    j = job(f, "rust")
    j["steps"][at(j, run=tc.INSTALL)] = {"uses": "dtolnay/rust-toolchain@stable", "with": {"components": "rustfmt, clippy"}}


def plant_scan_toolchain(f):
    """The scan job takes dtolnay/rust-toolchain@stable instead of the pin."""
    j = job(f, "scan")
    j["steps"][at(j, run=tc.INSTALL)] = {"uses": "dtolnay/rust-toolchain@stable"}


def plant_no_toolchain_tests(f):
    j = job(f, "rust")
    del j["steps"][at(j, run=tc.GUARDS[(tc.CI, "rust")])]


def plant_deny_bare(f):
    s = step(job(f, "deny"), name="Check deny.toml")
    s["run"] = s["run"].replace("cargo +1.89.0 deny", "cargo deny")


def plant_stable_clippy(f):
    step(job(f, "stable"), run=CLIPPY)["run"] = "cargo clippy --workspace --all-targets --locked"


def plant_stable_hard(f):
    del job(f, "stable")["continue-on-error"]


def plant_macos_runner(f):
    job(f, "macos")["runs-on"] = "macos-14"


def plant_macos_hard(f):
    del job(f, "macos")["continue-on-error"]


def plant_no_pull_requests(f):
    del f[tc.CI]["on"]["pull_request"]


# Each planted fault, with the rule that alone must catch it (J40).
FAULTS = {
    "the scan job takes the newest stable release": (plant_scan_toolchain, "rule_pinned"),
    "the rust job without the toolchain tests": (plant_no_toolchain_tests, "rule_guards"),
    "deny runs a bare cargo": (plant_deny_bare, "rule_own"),
    "stable's clippy differs from the rust job's": (plant_stable_clippy, "rule_stable"),
    "stable may fail the run": (plant_stable_hard, "rule_stable_soft"),
    "macos on another runner": (plant_macos_runner, "rule_macos"),
    "macos may fail the run": (plant_macos_hard, "rule_macos"),
    "no pull requests": (plant_no_pull_requests, "rule_triggers"),
}


class Jobs(unittest.TestCase):
    def assertFails(self, f, *pieces, rules=tc.RULES):
        problems = tc.check_flows(f, rules)
        self.assertTrue(problems, "the fault passed")
        for piece in pieces:
            self.assertTrue(any(piece in p for p in problems), (piece, problems))
        return problems

    def test_j33_the_repository_passes(self):
        self.assertEqual(tc.check_jobs(PIN_TEXT, CI_TEXT, MUTANTS_TEXT), [])
        out, err = io.StringIO(), io.StringIO()
        self.assertEqual(tc.run_jobs(ROOT, out, err), 0, err.getvalue())
        self.assertIn(f"rust-toolchain.toml pins {CHANNEL}, with char::UNICODE_VERSION {UNICODE}", out.getvalue())
        pinned = [n for path, names in tc.PINNED.items() for n in names]
        self.assertEqual(
            pinned, ["rust", "vectors", "no-network", "macos", "windows", "purity", "scan", "scale", "mutants", "hand-mutants"]
        )

    def test_j34_a_pinned_job_without_the_pin_or_its_check_fails(self):
        f = flows()
        plant_rust_toolchain(f)
        self.assertFails(f, "job rust: command 1 is", "job rust: step 2 (dtolnay/rust-toolchain@stable) installs a toolchain other than the pin")
        for path, names in tc.PINNED.items():
            for name in names:
                f = flows()
                j = job(f, name, path)
                del j["steps"][at(j, run=tc.INSTALL)]
                self.assertFails(f, f"{path}: job {name}: command 1 is")
                f = flows()
                j = job(f, name, path)
                del j["steps"][at(j, run=tc.COMPARE)]
                self.assertFails(f, f"{path}: job {name}: command 2 is")
        f = flows()
        step(job(f, "rust"), run=tc.INSTALL)["run"] = "rustup toolchain install stable"
        self.assertFails(f, "job rust: command 1 is", "chooses another toolchain")
        f = flows()
        step(job(f, "rust"), run=tc.COMPARE)["run"] = "python3 -B tools/toolchain.py check"
        self.assertFails(f, "job rust: command 2 is")

    def test_j34_the_check_after_a_command_or_soft_fails(self):
        f = flows()
        j = job(f, "macos")
        compare = j["steps"].pop(at(j, run=tc.COMPARE))
        j["steps"].insert(at(j, run=tc.CHECK) + 1, compare)
        self.assertFails(f, "job macos: command 2 is step 5 (Check every crate and target)")
        for key, value in (("if", "false"), ("continue-on-error", "true")):
            for run in (tc.INSTALL, tc.COMPARE):
                f = flows()
                step(job(f, "scan"), run=run)[key] = value
                self.assertFails(f, f"has {key}")
        f = flows()
        job(f, "vectors")["continue-on-error"] = "true"
        self.assertFails(f, "job vectors has continue-on-error")

    def test_j34_another_toolchain_chosen_anywhere_fails(self):
        f = flows()
        f[tc.CI]["env"]["RUSTUP_TOOLCHAIN"] = "stable"
        self.assertFails(f, f"{tc.CI}: the workflow sets RUSTUP_TOOLCHAIN")
        f = flows()
        job(f, "purity")["env"] = {"RUSTUP_TOOLCHAIN": "1.101.0"}
        self.assertFails(f, "job purity sets RUSTUP_TOOLCHAIN")
        f = flows()
        step(job(f, "hand-mutants", tc.MUTANTS), run="python3 -B tools/hand_mutants.py")["env"] = {"RUSTUP_TOOLCHAIN": "x"}
        self.assertFails(f, "job hand-mutants: step", "sets RUSTUP_TOOLCHAIN")
        # The variable named in a step's commands, for one command, for the
        # step, or for every step after it.
        for run in (
            "RUSTUP_TOOLCHAIN=stable cargo fmt --all --check",
            "export RUSTUP_TOOLCHAIN=stable\ncargo fmt --all --check",
            'echo "RUSTUP_TOOLCHAIN=stable" >> "$GITHUB_ENV"',
            "env RUSTUP_TOOLCHAIN=1.101.0 cargo fmt --all --check",
        ):
            f = flows()
            step(job(f, "rust"), name="Format")["run"] = run
            self.assertFails(f, "job rust: step", "(Format) names RUSTUP_TOOLCHAIN in its commands")
            f = flows()
            step(job(f, "hand-mutants", tc.MUTANTS), run="python3 -B tools/hand_mutants.py")["run"] = run
            self.assertFails(f, "job hand-mutants: step", "names RUSTUP_TOOLCHAIN in its commands")
        for run in (
            "cargo +stable test --workspace --locked",
            "rustc +nightly -V",
            "rustup default stable",
            "rustup override set stable",
            "rustup run stable cargo test",
            "rustup update",
            "echo; cargo +1.101.0 fmt --all --check",
        ):
            f = flows()
            step(job(f, "rust"), name="Format")["run"] = run
            self.assertFails(f, "job rust: step", "(Format) chooses another toolchain")

    def test_j34_a_missing_pinned_job_or_a_new_unpinned_one_fails(self):
        f = flows()
        del f[tc.CI]["jobs"]["vectors"]
        self.assertFails(f, f"{tc.CI}: no job vectors with a list of steps")
        f = flows()
        f[tc.MUTANTS]["jobs"]["later"] = {"runs-on": "ubuntu-latest", "steps": [{"run": "cargo build"}]}
        self.assertFails(f, f"{tc.MUTANTS}: job later: command 1 is step 1 (cargo build)")
        f = flows()
        f[tc.CI]["jobs"]["later"] = {"runs-on": "ubuntu-latest", "steps": [{"uses": "dtolnay/rust-toolchain@stable"}]}
        self.assertFails(f, f"{tc.CI}: job later: command 1 is nothing")
        # A job that runs no Rust takes no pin.
        f = flows()
        f[tc.CI]["jobs"]["later"] = {"runs-on": "ubuntu-latest", "steps": [{"run": "node x.mjs"}]}
        self.assertEqual(tc.check_flows(f), [])

    def test_j35_a_job_with_its_own_toolchain_names_it_in_every_cargo_command(self):
        f = flows()
        plant_deny_bare(f)
        self.assertFails(f, "job deny: step", "(Check deny.toml) runs cargo without +1.89.0")
        f = flows()
        s = step(job(f, "msrv"), name="Check every crate and target on 1.89")
        s["run"] = s["run"].replace("+1.89.0", "+1.90.0")
        self.assertFails(f, "job msrv: step", "runs cargo without +1.89.0")
        f = flows()
        step(job(f, "msrv"), uses="dtolnay/rust-toolchain@1.89.0")["uses"] = "dtolnay/rust-toolchain@stable"
        self.assertFails(f, "job msrv does not install one exact release")
        f = flows()
        s = step(job(f, "deny"), name="Install cargo-deny 0.22.3")
        s["run"] += "\ncargo-deny --version\n"
        self.assertEqual(tc.check_flows(f), [])

    def test_j36_the_stable_job_runs_the_rust_jobs_checks_on_the_newest_release(self):
        f = flows()
        del f[tc.CI]["jobs"]["stable"]
        self.assertFails(f, f"{tc.CI}: no job stable with a list of steps")
        f = flows()
        del job(f, "stable")["env"]
        self.assertFails(f, "job stable does not set RUSTUP_TOOLCHAIN to stable")
        f = flows()
        step(job(f, "stable"), uses=tc.NEWEST)["uses"] = f"dtolnay/rust-toolchain@{CHANNEL}"
        self.assertFails(f, "0 steps use dtolnay/rust-toolchain@stable, not one", "installs a release other than the newest")
        f = flows()
        step(job(f, "stable"), uses=tc.NEWEST)["with"]["components"] = "rustfmt"
        self.assertFails(f, "dtolnay/rust-toolchain@stable does not install clippy")
        f = flows()
        plant_stable_clippy(f)
        self.assertFails(f, "job stable: its Cargo steps are not the rust job's")
        f = flows()
        j = job(f, "stable")
        del j["steps"][at(j, run=tc.REPORTED + "cargo test --workspace --locked --release")]
        self.assertFails(f, "job stable: its Cargo steps are not the rust job's")
        f = flows()
        job(f, "rust")["steps"].append({"name": "Docs", "run": "cargo doc --workspace --locked"})
        self.assertFails(f, "job stable: its Cargo steps are not the rust job's")
        f = flows()
        j = job(f, "stable")
        del j["steps"][at(j, run=tc.REPORT)]
        self.assertFails(f, "no one step prints rustc -V and runs tools/toolchain.py report")
        f = flows()
        job(f, "stable")["if"] = "github.event_name == 'push'"
        self.assertFails(f, "job stable has if")
        f = flows()
        job(f, "stable")["runs-on"] = "macos-latest"
        self.assertFails(f, "job stable does not run on an ubuntu runner")
        f = flows()
        step(job(f, "stable"), name="Format")["run"] = "cargo +1.100.1 fmt --all --check"
        self.assertFails(f, "(Format) chooses another toolchain")
        f = flows()
        step(job(f, "stable"), name="Clippy")["env"] = {"RUSTUP_TOOLCHAIN": CHANNEL}
        self.assertFails(f, "(Clippy) sets RUSTUP_TOOLCHAIN")
        f = flows()
        job(f, "stable")["steps"].insert(0, {"name": "Pin", "run": f'echo "RUSTUP_TOOLCHAIN={CHANNEL}" >> "$GITHUB_ENV"'})
        self.assertFails(f, "job stable: step 1 (Pin) names RUSTUP_TOOLCHAIN in its commands")
        # A Cargo step equal but for its if or env differs.
        for key, value in (("if", "always()"), ("env", {"CARGO_TERM_COLOR": "always"})):
            f = flows()
            step(job(f, "stable"), name="Clippy")[key] = value
            self.assertFails(f, "job stable: its Cargo steps are not the rust job's")
        f = flows()
        for name in ("rust", "stable"):
            del job(f, name)["steps"][at(job(f, name), name="Clippy")]
        self.assertEqual(tc.check_flows(f), [])
        self.assertTrue(RUST_STEPS)

    def test_j37_the_stable_job_cannot_fail_the_run_and_a_manual_run_can_plant_a_failure(self):
        f = flows()
        plant_stable_hard(f)
        self.assertFails(f, "job stable does not have continue-on-error: true")
        f = flows()
        job(f, "stable")["continue-on-error"] = "false"
        self.assertFails(f, "job stable does not have continue-on-error: true")
        for path, name, needs in ((tc.CI, "rust", "stable"), (tc.CI, "macos", ["rust", "stable"]), (tc.MUTANTS, "mutants", "stable")):
            f = flows()
            job(f, name, path)["needs"] = needs
            self.assertFails(f, f"{path}: job {name} needs stable")
        f = flows()
        j = job(f, "stable")
        del j["steps"][at(j, run=tc.PLANT_RUN)]
        self.assertFails(f, "no one step plants a failure when inputs.stable_fails is set")
        f = flows()
        step(job(f, "stable"), run=tc.PLANT_RUN)["if"] = "always()"
        self.assertFails(f, "no one step plants a failure")
        for change in (
            lambda d: d.pop("workflow_dispatch"),
            lambda d: d["workflow_dispatch"]["inputs"]["stable_fails"].update(type="string"),
            lambda d: d["workflow_dispatch"]["inputs"]["stable_fails"].update(default="true"),
        ):
            f = flows()
            change(f[tc.CI]["on"])
            self.assertFails(f, "workflow_dispatch has no boolean input stable_fails that is false by default")

    def test_j38_the_macos_job_checks_the_workspace_and_runs_the_spikes_tests(self):
        f = flows()
        del f[tc.CI]["jobs"]["macos"]
        self.assertFails(f, f"{tc.CI}: no job macos with a list of steps")
        for runner in ("macos-14", "ubuntu-latest"):
            f = flows()
            job(f, "macos")["runs-on"] = runner
            self.assertFails(f, "job macos does not run on macos-latest")
        f = flows()
        job(f, "macos")["if"] = "github.event_name == 'push'"
        self.assertFails(f, "job macos has if")
        for key, value in (("if", "github.event_name == 'push'"), ("continue-on-error", "true")):
            for run in (tc.CHECK, SPIKE):
                f = flows()
                step(job(f, "macos"), run=run)[key] = value
                self.assertFails(f, f"has {key}")
        f = flows()
        step(job(f, "macos"), run=tc.CHECK)["run"] = "cargo check --workspace --locked"
        self.assertFails(f, f"job macos: no one step runs {tc.CHECK}")
        for crate in tc.SPIKE:
            f = flows()
            step(job(f, "macos"), run=SPIKE)["run"] = SPIKE.replace(f" -p {crate}", "")
            self.assertFails(f, f"job macos: no step after the check runs the tests of {crate}")
        f = flows()
        step(job(f, "macos"), run=SPIKE)["run"] = SPIKE + " || true"
        self.assertFails(f, "no step after the check runs the tests of pneuma-lattice")
        f = flows()
        j = job(f, "macos")
        tests = j["steps"].pop(at(j, run=SPIKE))
        j["steps"].insert(at(j, run=tc.CHECK), tests)
        self.assertFails(f, "no step after the check runs the tests of pneuma-lattice")
        # The spike's tests split over two steps, and later crates beside
        # them, still pass, with the test report's prefix or without it.
        f = flows()
        j = job(f, "macos")
        step(j, run=SPIKE)["run"] = "cargo test --locked -p pneuma-lattice -p pneuma-walks -p pneuma-vault"
        j["steps"].append({"run": "cargo test --locked -p pneuma-codes -p pneuma-depth"})
        j["steps"].append({"run": "cargo test --locked -p pneuma-synth --test spine"})
        self.assertEqual(tc.check_flows(f), [])

    def test_j53_the_macos_job_cannot_fail_the_run_and_nothing_waits_for_it(self):
        self.assertEqual(job(flows(), "macos")["continue-on-error"], "true")
        f = flows()
        plant_macos_hard(f)
        self.assertFails(f, "job macos does not have continue-on-error: true, so a run with no macOS runner would fail")
        f = flows()
        job(f, "macos")["continue-on-error"] = "false"
        self.assertFails(f, "job macos does not have continue-on-error: true")
        for path, name, needs in ((tc.CI, "rust", "macos"), (tc.CI, "windows", ["rust", "macos"]), (tc.MUTANTS, "mutants", "macos")):
            f = flows()
            job(f, name, path)["needs"] = needs
            self.assertFails(f, f"{path}: job {name} needs macos")
        # It stays a pinned job: its rustc is still checked against the
        # pin, and no other pinned job may fail softly.
        f = flows()
        j = job(f, "macos")
        del j["steps"][at(j, run=tc.COMPARE)]
        self.assertFails(f, "job macos: command 2 is")
        for name in ("rust", "windows", "no-network", "vectors", "purity", "scan", "scale"):
            f = flows()
            job(f, name)["continue-on-error"] = "true"
            self.assertFails(f, f"job {name} has continue-on-error")

    def test_j39_the_workflow_keeps_each_trigger(self):
        for event in ("push", "pull_request", "workflow_dispatch", "schedule"):
            with self.subTest(event=event):
                f = flows()
                del f[tc.CI]["on"][event]
                self.assertFails(f, f"{tc.CI}: the workflow does not run on {event}")

    def test_j39_only_pushes_to_main_start_ci(self):
        unapproved = (
            None,
            {"branches": ["main", "feature"]},
            {"branches": ["feature"]},
            {"branches": ["main"], "paths": ["docs/**"]},
        )
        for push in unapproved:
            with self.subTest(push=push):
                f = flows()
                f[tc.CI]["on"]["push"] = push
                self.assertFails(f, "pushes must run on main only")

    def test_j39_pull_requests_run_without_filters(self):
        f = flows()
        f[tc.CI]["on"]["pull_request"] = {"paths": ["docs/**"]}
        self.assertFails(f, "pull requests must run without filters")

    def test_j43_each_tool_s_tests_run_in_their_job_after_the_check(self):
        self.assertEqual(
            {k: v.split(" -s ")[1] for k, v in tc.GUARDS.items()},
            {
                (tc.CI, "rust"): "tools/tests -t tools -p test_toolchain.py -v",
                (tc.CI, "no-network"): "tools/tests -t tools -p test_no_network.py -v",
                (tc.CI, "vectors"): "tools/ref/tests -t tools -v",
                (tc.MUTANTS, "hand-mutants"): "tools/tests -t tools -p test_hand_mutants.py -v",
            },
        )
        for (path, name), run in tc.GUARDS.items():
            where = f"{path}: job {name}"
            # In ci.yml each is kept for the job's test report (section 12).
            bare = run.removeprefix(tc.REPORTED) if path == tc.CI else run
            self.assertTrue(bare.startswith("python3 -B -m unittest discover -s tools/"), run)
            self.assertEqual(run.startswith(tc.REPORTED), path == tc.CI, run)
            # Removed, changed, or after another command.
            f = flows()
            j = job(f, name, path)
            del j["steps"][at(j, run=run)]
            self.assertFails(f, f"{where}: command 3 is", f"not {run}")
            f = flows()
            step(job(f, name, path), run=run)["run"] = run + " || true"
            self.assertFails(f, f"{where}: command 3 is")
            f = flows()
            j = job(f, name, path)
            j["steps"].insert(at(j, run=run), {"name": "first", "run": "echo first"})
            self.assertFails(f, f"{where}: command 3 is step", "(first), not")
            # Soft or skipped, or given a shell of its own.
            for key, value in (("if", "false"), ("continue-on-error", "true"), ("shell", "bash -c 'true' {0}")):
                f = flows()
                step(job(f, name, path), run=run)[key] = value
                self.assertFails(f, f"{where}: step", f"has {key}")
            for key, value in (("if", "false"), ("continue-on-error", "true")):
                f = flows()
                job(f, name, path)[key] = value
                self.assertFails(f, f"{where} has {key}")
            f = flows()
            del f[path]["jobs"][name]
            self.assertFails(f, f"{path}: no job {name} with a list of steps")

    def test_j40_each_rule_alone_catches_one_planted_fault(self):
        caught = set()
        for fault, (plant, rule_name) in FAULTS.items():
            f = flows()
            plant(f)
            rule = getattr(tc, rule_name)
            self.assertIn(rule, tc.RULES)
            self.assertTrue(tc.check_flows(f), fault)
            without = tuple(r for r in tc.RULES if r is not rule)
            self.assertEqual(tc.check_flows(f, without), [], fault)
            caught.add(rule)
        self.assertEqual(caught, set(tc.RULES))

    def test_j41_main_names_the_files_and_each_problem(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / ".github" / "workflows").mkdir(parents=True)
            (root / tc.PIN).write_text(PIN_TEXT.replace(f'"{CHANNEL}"', '"stable"'))
            (root / tc.CI).write_text(CI_TEXT.replace("    continue-on-error: true\n", ""))
            (root / tc.MUTANTS).write_text(MUTANTS_TEXT)
            with contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(tc.main(["--root", tmp, "jobs"]), 1)
            said = err.getvalue()
            self.assertIn(f"{root / tc.PIN}: [toolchain] channel is not an exact release", said)
            self.assertIn(f"{root / tc.CI}: job stable does not have continue-on-error: true", said)
            (root / tc.MUTANTS).write_text("on:\n\tpush:\n")
            with contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(tc.main(["--root", tmp, "jobs"]), 1)
            self.assertIn(f"{root / tc.MUTANTS}: not read: line 2: a tab in indentation", err.getvalue())
            (root / tc.MUTANTS).unlink()
            with contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(tc.main(["--root", tmp, "jobs"]), 1)
            self.assertIn(f"{root / tc.MUTANTS}: not read", err.getvalue())


if __name__ == "__main__":
    unittest.main()
