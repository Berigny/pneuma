#!/usr/bin/env python3
"""A CI job's test report (docs/contracts/ci.md, section 12).

    python3 -I tools/test_report.py run COMMAND...
        Run COMMAND with its output and errors on one stream, pass that
        stream through to standard output, keep a copy of it under
        target/test-report/, and exit with COMMAND's own exit status.
    python3 -I tools/test_report.py write [--job KEY] [--vectors]
        Write target/test-report.json: the job key (GITHUB_JOB unless
        --job names one), `rustc -V`, with --vectors the sha256 of every
        file under spikes/vectors/, every command run kept, and each test
        that ran in it with its result.

Tests are read from libtest's plain output and unittest's verbose output,
since libtest's JSON format is unstable on the pinned release. A command
whose arguments include `unittest` is read as unittest's; any other as
libtest's, through cargo's `Running` and `Doc-tests` lines.

Standard library only. Exit status: `run` exits as its command does, 127
when the command cannot start; `write` exits 0, 1 when the report cannot
be written, and 2 on a usage error.
"""

import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FORMAT = "pneuma-test-report/0"
LOGS = Path("target") / "test-report"
REPORT = Path("target") / "test-report.json"
VECTORS = Path("spikes") / "vectors"
# What a job's steps put before each command whose tests the report reads.
REPORTED = "python3 -I tools/test_report.py run "
# The jobs of ci.yml that run tests, and so write and keep a report.
REPORTING = ("rust", "macos", "windows", "vectors", "purity", "no-network", "snapshot-recall", "adapter")
USAGE = "usage: python3 -I tools/test_report.py run COMMAND... | write [--job KEY] [--vectors]"

# Colour codes, which CARGO_TERM_COLOR=always puts on cargo's own lines.
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")

# libtest
RUNNING = re.compile(r"^\s*Running (?:unittests )?(\S+) \((.+)\)$")
DOC_TESTS = re.compile(r"^\s*Doc-tests (\S+)$")
LIB_STATUS = re.compile(r"ok|FAILED|ignored(?:, .*)?")
LIB_LINE = re.compile(r"^test (.+?) \.\.\.(?: (.*))?$")
LIB_RUNNING = re.compile(r"^running \d+ tests?$")
NEW_LAYOUT = re.compile(r"(?:^|/)build/([^/]+)/[0-9a-f]+/out/[^/]+$")
HASHED = re.compile(r"^(.+)-[0-9a-f]{8,}$")

# unittest
UNIT_STATUS = re.compile(r"ok|FAIL|ERROR|skipped.*|expected failure|unexpected success")
UNIT_HEAD = re.compile(r"^(\w+) \(([\w.]+)\)(?: \.\.\.(?: (.*))?)?$")
UNIT_DOC = re.compile(r"^.* \.\.\. (.*)$")
UNIT_SUB = re.compile(r"^\s+(\w+) \(([\w.]+)\) .*\.\.\. (FAIL|ERROR)$")
# The line that opens unittest's account of its failures, after every result.
UNIT_DETAILS = "=" * 70

RESULTS = {
    "ok": "ok",
    "FAILED": "failed",
    "FAIL": "failed",
    "ERROR": "error",
    "expected failure": "expected-failure",
    "unexpected success": "unexpected-success",
}


def result_of(status):
    if status is None:
        return "unknown"
    if status.startswith("ignored"):
        return "ignored"
    if status.startswith("skipped"):
        return "skipped"
    return RESULTS[status]


def lines_of(text):
    return [ANSI.sub("", line).rstrip() for line in text.splitlines()]


# --- Running a command ---------------------------------------------------------


def run(command, root=ROOT, out=None):
    """Run `command`, pass its output through to `out`, keep a copy, and
    return its exit status: 128 plus the signal for one a signal ended,
    127 for one that could not start."""
    out = out if out is not None else sys.stdout.buffer
    logs = root / LOGS
    logs.mkdir(parents=True, exist_ok=True)
    n = len(list(logs.glob("command-*.log")))
    log = logs / f"command-{n}.log"
    with log.open("wb") as kept:
        try:
            child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        except OSError as e:
            message = f"test_report: {command[0]} did not start: {e}\n".encode()
            out.write(message)
            out.flush()
            kept.write(message)
            code = 127
        else:
            with child.stdout:
                while True:
                    chunk = child.stdout.read1(65536)
                    if not chunk:
                        break
                    out.write(chunk)
                    out.flush()
                    kept.write(chunk)
            code = child.wait()
            if code < 0:
                code = 128 - code
    with (logs / "commands.jsonl").open("a", encoding="utf-8") as f:
        f.write(json.dumps({"command": command, "exit": code, "log": log.name}) + "\n")
    return code


# --- Reading tests from a command's output ----------------------------------------


def package_of(binary, source, root):
    """The Cargo package a test binary belongs to: from its folder in the
    pinned release's build layout, else from its dep-info file."""
    m = NEW_LAYOUT.search(binary)
    if m:
        return m.group(1)
    try:
        info = (root / (binary + ".d")).read_text(encoding="utf-8").splitlines()[0]
    except (OSError, IndexError, UnicodeDecodeError):
        return "?"
    for path in info.split(":", 1)[-1].split():
        if path.endswith("/" + source):
            manifest = Path(path[: -len(source)]) / "Cargo.toml"
            try:
                found = re.search(r'^name\s*=\s*"([^"]+)"', manifest.read_text(encoding="utf-8"), re.M)
            except (OSError, UnicodeDecodeError):
                found = None
            if found:
                return found.group(1)
    return "?"


def status(pattern, text):
    """The status `text` names, or None when it is other output."""
    return text if text is not None and pattern.fullmatch(text) else None


def libtest(text, root=ROOT):
    """(id, result) for each test in cargo test's output. An id is
    `package::target::name`: the target is `lib` for a library's unit
    tests, `doc` for its doc tests, and otherwise the test binary's name.

    A test's line may be split by output from a process the test started;
    its result is then the next line that is only a result. Lines in a
    binary's account of its failures, which quote the tests' own output,
    are not read."""
    suite, pending, quoting, out = "?::?", None, False, []
    for line in lines_of(text):
        m = RUNNING.match(line)
        if m:
            source, binary = m.groups()
            stem = Path(binary).name
            stem = HASHED.match(stem).group(1) if HASHED.match(stem) else stem
            target = "lib" if source == "src/lib.rs" else stem
            suite, pending, quoting = f"{package_of(binary, source, root)}::{target}", None, False
            continue
        m = DOC_TESTS.match(line)
        if m:
            suite, pending, quoting = f"{m.group(1).replace('_', '-')}::doc", None, False
            continue
        if LIB_RUNNING.match(line):
            pending, quoting = None, False
            continue
        if line == "failures:":
            pending, quoting = None, True
            continue
        if quoting:
            continue
        m = LIB_LINE.match(line)
        if m:
            name = m.group(1).removesuffix(" - should panic")
            found = status(LIB_STATUS, m.group(2))
            pending = None if found else len(out)
            out.append([f"{suite}::{name}", result_of(found)])
            continue
        if pending is not None and status(LIB_STATUS, line):
            out[pending][1] = result_of(line)
            pending = None
    return [tuple(t) for t in out]


def unittest_(text):
    """(id, result) for each test in unittest's verbose output, its id the
    test's full dotted name. A failing subtest fails its test; a stray line
    between a test's name and its result is passed over, as in libtest."""
    pending, out, index = None, [], {}
    for line in lines_of(text):
        if line == UNIT_DETAILS:
            break
        m = UNIT_SUB.match(line)
        if m:
            ident = full_id(m.group(1), m.group(2))
            if ident in index:
                out[index[ident]][1] = result_of(m.group(3))
            continue
        m = UNIT_HEAD.match(line)
        if m:
            ident = full_id(m.group(1), m.group(2))
            found = status(UNIT_STATUS, m.group(3))
            index[ident] = len(out)
            out.append([ident, result_of(found)])
            pending = None if found else len(out) - 1
            continue
        if pending is None:
            continue
        m = UNIT_DOC.match(line)
        found = status(UNIT_STATUS, line) or status(UNIT_STATUS, m.group(1) if m else None)
        if found:
            if out[pending][1] == "unknown":
                out[pending][1] = result_of(found)
            pending = None
    return [tuple(t) for t in out]


def full_id(method, named):
    """unittest names a test `module.Class.method` from Python 3.11 and
    `module.Class` before it."""
    return named if named.endswith("." + method) else f"{named}.{method}"


def kind_of(command):
    return "unittest" if "unittest" in command else "libtest"


# --- The report --------------------------------------------------------------------


def sha256(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def rustc_version():
    try:
        done = subprocess.run(["rustc", "-V"], capture_output=True, text=True)
    except OSError:
        return None
    return done.stdout.strip() if done.returncode == 0 and done.stdout.strip() else None


def report(root, job, vectors, rustc, env):
    """The report, from the commands kept under target/test-report/."""
    logs = root / LOGS
    commands, tests = [], []
    kept = logs / "commands.jsonl"
    entries = kept.read_text(encoding="utf-8").splitlines() if kept.is_file() else []
    for i, line in enumerate(entries):
        entry = json.loads(line)
        text = (logs / entry["log"]).read_text(encoding="utf-8", errors="replace")
        kind = kind_of(entry["command"])
        found = unittest_(text) if kind == "unittest" else libtest(text, root)
        commands.append({"command": shlex.join(entry["command"]), "exit": entry["exit"], "kind": kind,
                         "tests": len(found)})
        tests += [{"id": ident, "result": result, "command": i} for ident, result in found]
    files = []
    if vectors:
        base = root / VECTORS
        files = [{"path": p.relative_to(root).as_posix(), "sha256": sha256(p)}
                 for p in sorted(base.rglob("*")) if p.is_file()]
    return {
        "format": FORMAT,
        "job": job,
        "run": env.get("GITHUB_RUN_ID"),
        "attempt": env.get("GITHUB_RUN_ATTEMPT"),
        "commit": env.get("GITHUB_SHA"),
        "event": env.get("GITHUB_EVENT_NAME"),
        "rustc": rustc,
        "vectors": files,
        "commands": commands,
        "tests": tests,
    }


def write(args, root=ROOT, env=None, rustc=rustc_version):
    env = os.environ if env is None else env
    job, vectors, rest = env.get("GITHUB_JOB"), False, list(args)
    while rest:
        a = rest.pop(0)
        if a == "--vectors":
            vectors = True
        elif a == "--job" and rest:
            job = rest.pop(0)
        else:
            print(USAGE, file=sys.stderr)
            return 2
    if not job:
        print("test_report: no job key: GITHUB_JOB is not set and --job names none", file=sys.stderr)
        return 2
    try:
        body = report(root, job, vectors, rustc(), env)
        path = root / REPORT
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(body, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    except (OSError, ValueError, KeyError) as e:
        print(f"test_report: no report: {e}", file=sys.stderr)
        return 1
    failed = sum(1 for t in body["tests"] if t["result"] not in ("ok", "ignored", "skipped"))
    print(f"test_report: {REPORT} for job {job}: {len(body['commands'])} command(s), "
          f"{len(body['tests'])} test(s), {failed} not passed, {len(body['vectors'])} vector file(s)")
    return 0


def main(argv):
    if argv[:1] == ["run"] and len(argv) > 1:
        return run(argv[1:])
    if argv[:1] == ["write"]:
        return write(argv[1:])
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
