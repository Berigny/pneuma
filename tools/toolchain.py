#!/usr/bin/env python3
"""The toolchain pin and the jobs that use it (docs/contracts/ci.md,
sections 6 to 10).

    python3 tools/toolchain.py [--root DIR] check    in every pinned job
    python3 tools/toolchain.py [--root DIR] report   in the stable job
    python3 tools/toolchain.py [--root DIR] jobs     the workflow rules

rust-toolchain.toml pins an exact Rust release and records that release's
char::UNICODE_VERSION beside it.

check passes, exit 0, only when the rustc that Cargo runs in DIR is the
pinned release and a program it builds prints the recorded Unicode version;
otherwise it fails, exit 1, naming both values.

report prints the release and Unicode version of the rustc here beside the
pin's, and passes whatever they are: the stable job runs it on the newest
release, where a difference is the early warning.

jobs reads .github/workflows/ci.yml and mutants.yml and fails, exit 1,
listing every problem, unless every pinned job installs and checks the pin
before it runs anything else, the jobs with a toolchain of their own name it
in every Cargo command, the stable job runs the rust job's checks on the
newest release and cannot fail the run, the macos job checks the
workspace and runs the spike's tests on macos-latest and cannot fail the
run either, and each tool's own tests run in their job right after the
pin's check.

Exit 2 means the check could not run: a usage error, a pin it cannot read
for report, or a rustc that does not run. Standard library only.
"""

import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from check_workflow import YamlError, load

ROOT = Path(__file__).resolve().parent.parent
USAGE = "usage: python3 tools/toolchain.py [--root DIR] check|report|jobs"

PIN = "rust-toolchain.toml"
CI = ".github/workflows/ci.yml"
MUTANTS = ".github/workflows/mutants.yml"

# An exact release, as rustup names one and rustc -vV reports it.
RELEASE = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
TOOLCHAIN_KEYS = ("channel", "profile", "components", "targets")
RECORDED_KEY = "char-unicode-version"
# The rust job formats and runs clippy; the purity job and pneuma-scan's
# tests run clippy too.
COMPONENTS = ("rustfmt", "clippy")

PROBE = """\
fn main() {
    let (major, minor, update) = char::UNICODE_VERSION;
    println!("{major}.{minor}.{update}");
}
"""
TIMEOUT = 600


class CannotRun(Exception):
    """The check could not run: exit 2."""


# --- The pin --------------------------------------------------------------------


def read_pin(text):
    """(channel, unicode version, problems) from rust-toolchain.toml's text.

    The channel and the version are None when they cannot be read; every
    problem is listed, not only the first.
    """
    try:
        doc = tomllib.loads(text)
    except tomllib.TOMLDecodeError as err:
        return None, None, [f"not TOML: {err}"]
    problems = [f"a table rustup and this check do not read: [{k}]" for k in doc if k not in ("toolchain", "recorded")]
    toolchain = doc.get("toolchain")
    channel = None
    if not isinstance(toolchain, dict):
        problems.append("no [toolchain] table")
    else:
        problems += [f"[toolchain] has {k}, which a pin does not take" for k in toolchain if k not in TOOLCHAIN_KEYS]
        value = toolchain.get("channel")
        if isinstance(value, str) and RELEASE.fullmatch(value):
            channel = value
        else:
            problems.append(f"[toolchain] channel is not an exact release such as 1.100.1: {value!r}")
        components = toolchain.get("components")
        if not isinstance(components, list):
            components = []
        for name in COMPONENTS:
            if name not in components:
                problems.append(f"[toolchain] components do not include {name}")
    recorded = doc.get("recorded")
    unicode = None
    if not isinstance(recorded, dict):
        problems.append("no [recorded] table")
    else:
        problems += [f"[recorded] has {k}, which this check does not read" for k in recorded if k != RECORDED_KEY]
        value = recorded.get(RECORDED_KEY)
        if isinstance(value, str) and RELEASE.fullmatch(value):
            unicode = value
        else:
            problems.append(f"[recorded] {RECORDED_KEY} is not a version such as 18.0.0: {value!r}")
    return channel, unicode, problems


def load_pin(root):
    """(channel, unicode version, problems) from DIR/rust-toolchain.toml."""
    try:
        text = (root / PIN).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as err:
        return None, None, [f"not read: {err}"]
    return read_pin(text)


# --- The rustc here ---------------------------------------------------------------


def rustc(root, *args):
    """The output of rustc with `args`, run in `root` so that rustup chooses
    the toolchain Cargo would choose there."""
    try:
        done = subprocess.run(["rustc", *args], cwd=root, capture_output=True, text=True, timeout=TIMEOUT)
    except (OSError, subprocess.TimeoutExpired) as err:
        raise CannotRun(f"rustc could not run: {err}") from err
    if done.returncode != 0:
        tail = "\n".join(done.stderr.strip().splitlines()[-20:])
        raise CannotRun(f"rustc {' '.join(args)} exited {done.returncode}\n{tail}")
    return done.stdout


def release_of(root):
    """(release, rustc -V line) of the rustc here."""
    out = rustc(root, "-vV")
    found = re.search(r"^release: (\S+)$", out, re.M)
    if not found:
        raise CannotRun("rustc -vV names no release")
    return found.group(1), out.splitlines()[0]


def unicode_of(root):
    """char::UNICODE_VERSION, from a program the rustc here builds."""
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp, "probe.rs")
        program = Path(tmp, "probe")
        source.write_text(PROBE, encoding="utf-8")
        rustc(root, "--edition", "2021", "-o", str(program), str(source))
        try:
            done = subprocess.run([str(program)], capture_output=True, text=True, timeout=TIMEOUT)
        except (OSError, subprocess.TimeoutExpired) as err:
            raise CannotRun(f"the probe could not run: {err}") from err
    value = done.stdout.strip()
    if done.returncode != 0 or not RELEASE.fullmatch(value):
        raise CannotRun(f"the probe printed no Unicode version: {value!r}")
    return value


def key(release):
    return tuple(int(part) for part in release.split("."))


def run_check(root, out, err):
    channel, unicode, problems = load_pin(root)
    for p in problems:
        print(f"{root / PIN}: {p}", file=err)
    if problems:
        return 1
    release, line = release_of(root)
    found = unicode_of(root)
    failed = False
    if release == channel:
        print(f"toolchain: {line}: the release {PIN} pins", file=out)
    else:
        print(f"toolchain: {PIN} pins {channel}, but the rustc here is {release} ({line})", file=err)
        failed = True
    if found == unicode:
        print(f"toolchain: char::UNICODE_VERSION is {found}, as recorded beside the pin", file=out)
    else:
        print(f"toolchain: char::UNICODE_VERSION is {found} here, but {unicode} is recorded beside the pin", file=err)
        failed = True
    return 1 if failed else 0


def run_report(root, out, err):
    channel, unicode, problems = load_pin(root)
    for p in problems:
        print(f"{root / PIN}: {p}", file=err)
    if problems:
        return 2
    release, line = release_of(root)
    found = unicode_of(root)
    if release == channel:
        said = "the pinned release"
    else:
        said = f"{'newer' if key(release) > key(channel) else 'older'} than the pinned {channel}"
    print(f"toolchain: {line}: {said}", file=out)
    if found == unicode:
        print(f"toolchain: char::UNICODE_VERSION is {found}, as recorded beside the pin", file=out)
        return 0
    print(f"toolchain: char::UNICODE_VERSION is {found} here and {unicode} beside the pin", file=out)
    if os.environ.get("GITHUB_ACTIONS") == "true":
        print(
            f"::warning title=Unicode version::char::UNICODE_VERSION is {found} on rustc {release} "
            f"and {unicode} on the pinned {channel}",
            file=out,
        )
    return 0


# --- The workflow rules -------------------------------------------------------------

# Jobs that must take the pin, by workflow. Any other job that runs Rust
# takes it too, unless it is one of OWN or STABLE.
PINNED = {
    CI: ("rust", "vectors", "no-network", "macos", "windows", "purity", "scan", "scale"),
    MUTANTS: ("mutants", "hand-mutants"),
}
# Jobs in ci.yml with a toolchain of their own, which every Cargo command
# names.
OWN = ("msrv", "deny")
STABLE = "stable"
MACOS = "macos"
REFERENCE = "rust"

INSTALL = "rustup toolchain install --no-self-update"
COMPARE = "rustc -V\npython3 -B tools/toolchain.py check"
REPORT = "rustc -V\npython3 -B tools/toolchain.py report"
NEWEST = "dtolnay/rust-toolchain@stable"
PLANT_INPUT = "stable_fails"
PLANT_IF = f"inputs.{PLANT_INPUT}"
PLANT_RUN = "exit 1"
CHECK = "cargo check --workspace --all-targets --locked"
SPIKE = ("pneuma-lattice", "pneuma-walks", "pneuma-codes", "pneuma-depth")
# The prefix that keeps a command's output for the job's test report
# (section 12): the command runs as before, with its own exit status.
REPORTED = "python3 -I tools/test_report.py run "
SPIKE_TESTS = re.compile(r"(?:" + re.escape(REPORTED) + r")?cargo test --locked((?: -p [a-z0-9-]+)+)")

# The steps that run each tool's own tests, by workflow and job: each is its
# job's third command, right after the pin's check, so the tools' rules run
# before anything else in those jobs (section 10, reading 40). In ci.yml each
# is kept for the job's test report (section 12).
TESTS = "python3 -B -m unittest discover -s tools/tests -t tools -p {} -v"
GUARDS = {
    (CI, "rust"): REPORTED + TESTS.format("test_toolchain.py"),
    (CI, "no-network"): REPORTED + TESTS.format("test_no_network.py"),
    (CI, "vectors"): REPORTED + "python3 -B -m unittest discover -s tools/ref/tests -t tools -v",
    (MUTANTS, "hand-mutants"): TESTS.format("test_hand_mutants.py"),
}

# Actions that install a Rust toolchain.
INSTALLERS = ("dtolnay/rust-toolchain", "actions-rs/toolchain", "actions-rust-lang/setup-rust-toolchain")
# A command of the Rust toolchain, at the start of a shell word.
COMMAND = re.compile(r"(?:^|(?<=[\s;&|(]))(cargo|rustc|rustup|rustfmt|rustdoc)(?=\s|$)")
# A cargo command, and its first argument.
CARGO = re.compile(r"(?:^|(?<=[\s;&|(]))cargo(?=\s|$)(?:\s+(\S+))?")
# The variable rustup puts before the pin, in a step's commands: set for
# one command, exported, or written to $GITHUB_ENV for the steps after.
NAMES_TOOLCHAIN = re.compile(r"RUSTUP_TOOLCHAIN")
# Commands that choose a toolchain other than the one the pin names.
SWITCH = re.compile(
    r"(?:^|(?<=[\s;&|(]))(?:(?:cargo|rustc|rustdoc|rustfmt)\s+\+\S*"
    r"|rustup\s+(?:run|default|override|update|install|toolchain\s+install\s+[^-\s]\S*))"
)


def steps(job):
    value = job.get("steps") if isinstance(job, dict) else None
    return [s for s in value if isinstance(s, dict)] if isinstance(value, list) else []


def run_of(step):
    run = step.get("run")
    return run.strip() if isinstance(run, str) else ""


def uses_of(step):
    uses = step.get("uses")
    return uses if isinstance(uses, str) else ""


def name_of(i, step):
    first = run_of(step).splitlines()[:1]
    return f"step {i + 1} ({step.get('name') or uses_of(step) or ''.join(first)})"


def env_sets(env, name):
    return isinstance(env, dict) and name in env


def runs_rust(job):
    return any(COMMAND.search(run_of(s)) or uses_of(s).startswith(INSTALLERS) for s in steps(job))


def cargo_steps(job):
    return [s for s in steps(job) if CARGO.search(run_of(s))]


def soft(step):
    return [key for key in ("if", "continue-on-error") if key in step]


def jobs_of(doc):
    jobs = doc.get("jobs") if isinstance(doc, dict) else None
    return jobs if isinstance(jobs, dict) else {}


def rule_triggers(flows):
    """The regular jobs run on pull requests, main pushes, and manual and nightly runs."""
    on = flows[CI].get("on")
    if not isinstance(on, dict):
        return [f"{CI}: the workflow triggers must be a mapping"]
    required = ("push", "pull_request", "workflow_dispatch", "schedule")
    out = [f"{CI}: the workflow does not run on {event}" for event in required if event not in on]
    if "push" in on and on["push"] != {"branches": ["main"]}:
        out.append(f"{CI}: pushes must run on main only, without path filters")
    if on.get("pull_request") not in (None, {}):
        out.append(f"{CI}: pull requests must run without filters")
    return out


def rule_pinned(flows):
    """Every pinned job installs the pin and checks rustc against it before
    it runs anything else, and nothing in it chooses another toolchain."""
    out = []
    for path, doc in flows.items():
        jobs = jobs_of(doc)
        if env_sets(doc.get("env"), "RUSTUP_TOOLCHAIN"):
            out.append(f"{path}: the workflow sets RUSTUP_TOOLCHAIN")
        mine = (*OWN, STABLE) if path == CI else ()
        names = list(PINNED[path])
        names += [n for n, j in jobs.items() if n not in names and n not in mine and runs_rust(j)]
        for name in names:
            job = jobs.get(name)
            where = f"{path}: job {name}"
            if not isinstance(job, dict) or not steps(job):
                out.append(f"{path}: no job {name} with a list of steps")
                continue
            # The macos job's own rule says what it must have.
            if "continue-on-error" in job and name != MACOS:
                out.append(f"{where} has continue-on-error")
            if env_sets(job.get("env"), "RUSTUP_TOOLCHAIN"):
                out.append(f"{where} sets RUSTUP_TOOLCHAIN")
            runs = [(i, s) for i, s in enumerate(steps(job)) if "run" in s]
            for k, (want, what) in enumerate(((INSTALL, "installs the pin"), (COMPARE, "checks rustc against the pin"))):
                if len(runs) <= k or run_of(runs[k][1]) != want:
                    got = name_of(*runs[k]) if len(runs) > k else "nothing"
                    out.append(f"{where}: command {k + 1} is {got}, not the step that {what}")
                    continue
                out += [f"{where}: {name_of(*runs[k])} has {key}" for key in soft(runs[k][1])]
            for i, s in enumerate(steps(job)):
                if uses_of(s).startswith(INSTALLERS):
                    out.append(f"{where}: {name_of(i, s)} installs a toolchain other than the pin")
                if env_sets(s.get("env"), "RUSTUP_TOOLCHAIN"):
                    out.append(f"{where}: {name_of(i, s)} sets RUSTUP_TOOLCHAIN")
                if NAMES_TOOLCHAIN.search(run_of(s)):
                    out.append(f"{where}: {name_of(i, s)} names RUSTUP_TOOLCHAIN in its commands")
                if SWITCH.search(run_of(s)):
                    out.append(f"{where}: {name_of(i, s)} chooses another toolchain")
    return out


def rule_own(flows):
    """The jobs with a toolchain of their own name it in every Cargo
    command, since rust-toolchain.toml would choose the pin for a bare one."""
    out = []
    for name in OWN:
        job = jobs_of(flows[CI]).get(name)
        if not isinstance(job, dict):
            continue
        where = f"{CI}: job {name}"
        versions = [uses_of(s).split("@", 1)[1] for s in steps(job) if uses_of(s).startswith("dtolnay/rust-toolchain@")]
        if len(versions) != 1 or not RELEASE.fullmatch(versions[0]):
            out.append(f"{where} does not install one exact release with dtolnay/rust-toolchain")
            continue
        for i, s in enumerate(steps(job)):
            for m in CARGO.finditer(run_of(s)):
                if m.group(1) != f"+{versions[0]}":
                    out.append(f"{where}: {name_of(i, s)} runs cargo without +{versions[0]}")
    return out


def rule_stable(flows):
    """The stable job runs on the workflow's triggers, on the newest
    release, and runs the rust job's checks."""
    jobs = jobs_of(flows[CI])
    job = jobs.get(STABLE)
    where = f"{CI}: job {STABLE}"
    if not isinstance(job, dict) or not steps(job):
        return [f"{CI}: no job {STABLE} with a list of steps"]
    out = []
    if not str(job.get("runs-on", "")).startswith("ubuntu-"):
        out.append(f"{where} does not run on an ubuntu runner")
    if "if" in job:
        out.append(f"{where} has if")
    env = job.get("env")
    if not isinstance(env, dict) or env.get("RUSTUP_TOOLCHAIN") != "stable":
        out.append(f"{where} does not set RUSTUP_TOOLCHAIN to stable, so the pin would choose its toolchain")
    newest = [s for s in steps(job) if uses_of(s) == NEWEST]
    if len(newest) != 1:
        out.append(f"{where}: {len(newest)} steps use {NEWEST}, not one")
    else:
        given = newest[0].get("with")
        given = given.get("components") if isinstance(given, dict) else None
        listed = set(re.split(r"[\s,]+", given.strip())) if isinstance(given, str) else set()
        out += [f"{where}: {NEWEST} does not install {c}" for c in COMPONENTS if c not in listed]
    for i, s in enumerate(steps(job)):
        if uses_of(s).startswith(INSTALLERS) and uses_of(s) != NEWEST:
            out.append(f"{where}: {name_of(i, s)} installs a release other than the newest")
        if env_sets(s.get("env"), "RUSTUP_TOOLCHAIN"):
            out.append(f"{where}: {name_of(i, s)} sets RUSTUP_TOOLCHAIN")
        if NAMES_TOOLCHAIN.search(run_of(s)):
            out.append(f"{where}: {name_of(i, s)} names RUSTUP_TOOLCHAIN in its commands")
        if SWITCH.search(run_of(s)):
            out.append(f"{where}: {name_of(i, s)} chooses another toolchain")
    if [run_of(s) for s in steps(job)].count(REPORT) != 1:
        out.append(f"{where}: no one step prints rustc -V and runs tools/toolchain.py report")
    reference = cargo_steps(jobs.get(REFERENCE))
    if not reference:
        out.append(f"{CI}: job {REFERENCE} runs no Cargo step for {STABLE} to repeat")
    elif cargo_steps(job) != reference:
        out.append(f"{where}: its Cargo steps are not the {REFERENCE} job's, in the same order")
    return out


def needed(flows, job):
    """A problem for each job, in either workflow, that needs this one."""
    out = []
    for path, doc in flows.items():
        for name, other in jobs_of(doc).items():
            needs = other.get("needs") if isinstance(other, dict) else None
            if needs == job or (isinstance(needs, list) and job in needs):
                out.append(f"{path}: job {name} needs {job}")
    return out


def rule_stable_soft(flows):
    """A failure in the stable job cannot fail the run or hold up any job,
    and a manual run can plant one to show it."""
    jobs = jobs_of(flows[CI])
    job = jobs.get(STABLE)
    if not isinstance(job, dict):
        return []
    where = f"{CI}: job {STABLE}"
    out = []
    if job.get("continue-on-error") != "true":
        out.append(f"{where} does not have continue-on-error: true, so its failure would fail the run")
    out += needed(flows, STABLE)
    on = flows[CI].get("on")
    manual = on.get("workflow_dispatch") if isinstance(on, dict) else None
    inputs = manual.get("inputs") if isinstance(manual, dict) else None
    plant = inputs.get(PLANT_INPUT) if isinstance(inputs, dict) else None
    if not isinstance(plant, dict) or plant.get("type") != "boolean" or plant.get("default") != "false":
        out.append(f"{CI}: workflow_dispatch has no boolean input {PLANT_INPUT} that is false by default")
    planted = [s for s in steps(job) if s.get("if") == PLANT_IF and run_of(s) == PLANT_RUN]
    if len(planted) != 1:
        out.append(f"{where}: no one step plants a failure when {PLANT_IF} is set")
    return out


def rule_macos(flows):
    """The macos job runs on the workflow's triggers on macos-latest,
    checks the workspace, then runs the spike's tests. Neither a failure
    in it nor a run with no macOS runner can fail the run or hold up any
    job, and no step of it can be skipped or fail softly."""
    job = jobs_of(flows[CI]).get(MACOS)
    where = f"{CI}: job {MACOS}"
    if not isinstance(job, dict) or not steps(job):
        return [f"{CI}: no job {MACOS} with a list of steps"]
    out = []
    if job.get("runs-on") != "macos-latest":
        out.append(f"{where} does not run on macos-latest")
    if "if" in job:
        out.append(f"{where} has if")
    if job.get("continue-on-error") != "true":
        out.append(f"{where} does not have continue-on-error: true, so a run with no macOS runner would fail")
    out += needed(flows, MACOS)
    runs = [run_of(s) for s in steps(job)]
    if runs.count(CHECK) != 1:
        out.append(f"{where}: no one step runs {CHECK}")
        return out
    at = runs.index(CHECK)
    out += [f"{where}: {name_of(at, steps(job)[at])} has {key}" for key in soft(steps(job)[at])]
    tested = set()
    for i, s in enumerate(steps(job)[at + 1 :], at + 1):
        m = SPIKE_TESTS.fullmatch(run_of(s))
        if m:
            tested |= set(m.group(1).split()[1::2])
            out += [f"{where}: {name_of(i, s)} has {key}" for key in soft(s)]
    out += [f"{where}: no step after the check runs the tests of {c}" for c in SPIKE if c not in tested]
    return out


def rule_guards(flows):
    """Each job that runs a tool's own tests runs them as its third command,
    right after the pin's check, on a job with no if and no
    continue-on-error, from a step with no if, continue-on-error or shell of
    its own, so no change can drop or soften them without failing a rule."""
    out = []
    for (path, name), want in GUARDS.items():
        job = jobs_of(flows[path]).get(name)
        where = f"{path}: job {name}"
        if not isinstance(job, dict) or not steps(job):
            out.append(f"{path}: no job {name} with a list of steps")
            continue
        out += [f"{where} has {key}" for key in soft(job)]
        runs = [(i, s) for i, s in enumerate(steps(job)) if "run" in s]
        if len(runs) < 3 or run_of(runs[2][1]) != want:
            got = name_of(*runs[2]) if len(runs) > 2 else "nothing"
            out.append(f"{where}: command 3 is {got}, not {want}")
            continue
        i, s = runs[2]
        out += [f"{where}: {name_of(i, s)} has {key}" for key in (*soft(s), "shell") if key in s]
    return out


RULES = (rule_triggers, rule_pinned, rule_own, rule_stable, rule_stable_soft, rule_macos, rule_guards)


def check_jobs(pin_text, ci_text, mutants_text, rules=RULES):
    """Every problem with the pin and the jobs that use it."""
    _, _, problems = read_pin(pin_text)
    out = [f"{PIN}: {p}" for p in problems]
    flows = {}
    for path, text in ((CI, ci_text), (MUTANTS, mutants_text)):
        try:
            doc = load(text)
        except YamlError as err:
            out.append(f"{path}: not read: {err}")
            continue
        if not isinstance(doc, dict):
            out.append(f"{path}: not read: the workflow is not a mapping")
            continue
        flows[path] = doc
    if len(flows) < 2:
        return out
    return out + check_flows(flows, rules)


def check_flows(flows, rules=RULES):
    """Every problem the rules find in the workflows, read as
    {CI: document, MUTANTS: document}."""
    return [p for rule in rules for p in rule(flows)]


def run_jobs(root, out, err):
    texts = []
    for path in (PIN, CI, MUTANTS):
        try:
            texts.append((root / path).read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError) as e:
            print(f"{root / path}: not read: {e}", file=err)
            return 1
    problems = check_jobs(*texts)
    for p in problems:
        print(f"{root}{os.sep}{p}", file=err)
    if problems:
        return 1
    channel, unicode, _ = read_pin(texts[0])
    print(
        f"toolchain: {PIN} pins {channel}, with char::UNICODE_VERSION {unicode}; every pinned job checks it, "
        f"{STABLE} runs the {REFERENCE} job's checks on the newest release and may fail, {MACOS} checks "
        "the workspace and runs the spike's tests on macos-latest and may fail or find no runner, "
        "and each tool's tests run in their job",
        file=out,
    )
    return 0


COMMANDS = {"check": run_check, "report": run_report, "jobs": run_jobs}


def main(argv, out=None, err=None):
    out, err = out or sys.stdout, err or sys.stderr
    args = list(argv)
    root = ROOT
    if args[:1] == ["--root"] and len(args) >= 2:
        root = Path(args[1]).resolve()
        args = args[2:]
    if len(args) != 1 or args[0] not in COMMANDS:
        print(USAGE, file=err)
        return 2
    try:
        return COMMANDS[args[0]](root, out, err)
    except CannotRun as e:
        print(f"toolchain: {e}", file=err)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
