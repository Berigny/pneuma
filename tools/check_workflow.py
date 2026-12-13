#!/usr/bin/env python3
"""The workflow test of CI's no-network job (docs/contracts/ci.md, section 3).

    python3 tools/check_workflow.py [WORKFLOW]   default .github/workflows/ci.yml

It reads the workflow and fails, exit 1, listing every problem, unless its
no-network job fetches every dependency, then opens one namespace with no
network, then runs the step named canary in it, then the release tests in
the same namespace with --offline, and nothing in between can be skipped or
fail softly; and unless the rust job runs the toolchain tests, whose rules
require this job's own workflow test. Standard library only: the workflow is read by a small reader
of the YAML this repository writes, which refuses anything else.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github" / "workflows" / "ci.yml"

JOB = "no-network"
FETCH = "cargo fetch --locked"
OPEN = "bash tools/offline.sh open"
SHELL = "bash tools/offline.sh enter {0}"
CANARY = "canary"
CANARY_RUN = "python3 -B tools/canary.py"
# The prefix that keeps a command's output for the job's test report
# (docs/contracts/ci.md, section 12); the command runs as before.
REPORTED = "python3 -I tools/test_report.py run "
TESTS = REPORTED + "cargo test --workspace --locked --offline --release"
RECORD = ("PNEUMA_OFFLINE_DIR", "PNEUMA_OFFLINE_MODE")
# The rust job's step that runs the toolchain tests, whose rules require
# this job's own workflow test: each of the two jobs keeps the other's.
GUARD_JOB = "rust"
GUARD = REPORTED + "python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py -v"
# The action that keeps the job's test report: the one kind of step that may
# run outside the namespace after it opens, and only after every test step.
UPLOAD = "actions/upload-artifact@"


# --- A reader of the YAML this repository writes ------------------------


class YamlError(Exception):
    def __init__(self, line, message):
        super().__init__(f"line {line}: {message}")
        self.line = line


KEY = re.compile(r"([A-Za-z_][A-Za-z0-9_.-]*):(?: +(.*))?$")
# Indicators that start YAML this reader does not take: flow collections,
# anchors, aliases, tags, folded scalars, directives and reserved ones.
REFUSED = "[]{}&*!>%@`,?"


def load(text):
    """The document as dicts, lists, strings and None.

    It reads block mappings and sequences, plain, single- and
    double-quoted scalars on one line, literal block scalars and comments;
    every scalar is a string. Anything else, such as tabs in indentation, a
    flow collection, an anchor, a folded or multi-line plain scalar, a
    repeated key or a second document, is a YamlError with its line.
    """
    reader = _Reader(text)
    value = reader.node(0, -1)
    i = reader.skip(reader.i)
    if i < len(reader.lines):
        raise YamlError(i + 1, "unexpected indentation")
    return value


class _Reader:
    def __init__(self, text):
        self.lines = text.split("\n")
        self.i = 0
        for n, line in enumerate(self.lines, 1):
            head = line[: len(line) - len(line.lstrip(" \t"))]
            if "\t" in head:
                raise YamlError(n, "a tab in indentation")
            if line.startswith(("---", "...", "%")):
                raise YamlError(n, "a document marker or directive")

    @staticmethod
    def indent(line):
        return len(line) - len(line.lstrip(" "))

    def significant(self, line):
        body = line.strip()
        return bool(body) and not body.startswith("#")

    def skip(self, i):
        while i < len(self.lines) and not self.significant(self.lines[i]):
            i += 1
        return i

    def node(self, i, parent):
        """The block node starting at line i, more indented than parent."""
        i = self.skip(i)
        if i >= len(self.lines) or self.indent(self.lines[i]) <= parent:
            self.i = i
            return None
        ind = self.indent(self.lines[i])
        body = self.lines[i][ind:]
        if body == "-" or body.startswith("- "):
            return self.sequence(i, ind)
        if KEY.match(body):
            return self.mapping(i, ind)
        raise YamlError(i + 1, "a value must follow a key or a dash")

    def mapping(self, i, ind):
        out = {}
        while True:
            i = self.skip(i)
            if i >= len(self.lines) or self.indent(self.lines[i]) < ind:
                break
            line = self.lines[i]
            if self.indent(line) > ind:
                raise YamlError(i + 1, "unexpected indentation")
            m = KEY.match(line[ind:])
            if not m:
                raise YamlError(i + 1, "expected a key")
            key = m.group(1)
            if key in out:
                raise YamlError(i + 1, f"key {key} given twice")
            out[key], i = self.value(i, ind, m.group(2))
        self.i = i
        return out

    def sequence(self, i, ind):
        out = []
        while True:
            i = self.skip(i)
            if i >= len(self.lines) or self.indent(self.lines[i]) < ind:
                break
            line = self.lines[i]
            body = line[ind:]
            if self.indent(line) > ind or not (body == "-" or body.startswith("- ")):
                raise YamlError(i + 1, "expected a dash")
            rest = body[1:].lstrip(" ")
            if not rest or rest.startswith("#"):
                item = self.node(i + 1, ind)
                i = self.i
            elif KEY.match(rest) or rest == "-" or rest.startswith("- "):
                # A mapping or a sequence that starts on the dash's line: it
                # lines up where its first key or dash starts.
                self.lines[i] = line[:ind] + " " + line[ind + 1 :]
                item = self.node(i, ind)
                i = self.i
            else:
                item, i = self.value(i, ind, rest)
            out.append(item)
        self.i = i
        return out

    def value(self, i, ind, rest):
        """(value, next line) for what follows a key or a dash at line i."""
        if rest is None or rest.startswith("#"):
            value = self.node(i + 1, ind)
            return value, self.i
        if rest[0] == "|":
            return self.literal(i, ind, rest)
        if rest[0] in REFUSED:
            raise YamlError(i + 1, f"YAML this reader does not take: {rest[0]}")
        if rest == "-" or rest.startswith("- "):
            raise YamlError(i + 1, "a sequence on a key's line")
        if rest[0] == "'":
            value = self.single(i, rest)
        elif rest[0] == '"':
            value = self.double(i, rest)
        else:
            value = self.plain(i, rest)
        j = self.skip(i + 1)
        if j < len(self.lines) and self.indent(self.lines[j]) > ind:
            raise YamlError(j + 1, "a value continues on the next line")
        return value, i + 1

    @staticmethod
    def plain(i, rest):
        text = re.split(r" #", rest, maxsplit=1)[0].rstrip()
        if ": " in text or text.endswith(":"):
            raise YamlError(i + 1, "a colon and a space inside a plain value")
        return text

    @staticmethod
    def single(i, rest):
        m = re.match(r"'((?:[^']|'')*)'(?: *(?:#.*)?)$", rest)
        if not m:
            raise YamlError(i + 1, "a single-quoted value that does not close on its line")
        return m.group(1).replace("''", "'")

    @staticmethod
    def double(i, rest):
        m = re.match(r'"((?:[^"\\]|\\.)*)"(?: *(?:#.*)?)$', rest)
        if not m:
            raise YamlError(i + 1, "a double-quoted value that does not close on its line")
        escapes = {"\\": "\\", '"': '"', "/": "/", "n": "\n", "t": "\t"}

        def unescape(e):
            if e.group(1) not in escapes:
                raise YamlError(i + 1, f"an escape this reader does not take: \\{e.group(1)}")
            return escapes[e.group(1)]

        return re.sub(r"\\(.)", unescape, m.group(1))

    def literal(self, i, ind, rest):
        m = re.match(r"\|(-?)(?: +#.*)?$", rest)
        if not m:
            raise YamlError(i + 1, "a block scalar header this reader does not take")
        chomp = m.group(1)
        j = i + 1
        content = None
        lines = []
        while j < len(self.lines):
            line = self.lines[j]
            if line.strip() == "":
                lines.append("")
                j += 1
                continue
            n = self.indent(line)
            if n <= ind:
                break
            if content is None:
                content = n
            elif n < content:
                raise YamlError(j + 1, "a block scalar line less indented than its first")
            lines.append(line[content:])
            j += 1
        while lines and lines[-1] == "":
            lines.pop()
            j -= 1
        text = "\n".join(lines)
        if chomp != "-" and lines:
            text += "\n"
        return text, j


# --- The rules --------------------------------------------------------------


def steps_of(doc):
    """The no-network job and its steps, or (None, None)."""
    jobs = doc.get("jobs") if isinstance(doc, dict) else None
    job = jobs.get(JOB) if isinstance(jobs, dict) else None
    steps = job.get("steps") if isinstance(job, dict) else None
    if not isinstance(steps, list) or not all(isinstance(s, dict) for s in steps):
        return None, None
    return job, steps


def label(i, step):
    return f"step {i + 1} ({step.get('name') or step.get('uses') or run_of(step)})"


def run_of(step):
    run = step.get("run")
    return run.strip() if isinstance(run, str) else ""


def inside(step):
    return step.get("shell") == SHELL


def index_of(steps, test):
    return [i for i, s in enumerate(steps) if test(s)]


def opens(step):
    return run_of(step) == OPEN


def is_canary(step):
    return step.get("name") == CANARY


def runs_tests(step):
    return "cargo test" in run_of(step)


def rule_triggers(doc, job, steps):
    """The workflow runs on every push and pull request."""
    on = doc.get("on")
    names = set(on) if isinstance(on, (dict, list)) else {on}
    return [f"the workflow does not run on {t}" for t in ("push", "pull_request") if t not in names]


def rule_job(doc, job, steps):
    """The job exists, runs on Linux, and is never skipped or soft."""
    if job is None:
        return [f"no job {JOB} with a list of steps"]
    out = []
    if not str(job.get("runs-on", "")).startswith("ubuntu-"):
        out.append(f"job {JOB} does not run on an ubuntu runner")
    for key in ("if", "continue-on-error"):
        if key in job:
            out.append(f"job {JOB} has {key}")
    return out


def rule_fetch(doc, job, steps):
    """Every dependency is fetched before the namespace opens."""
    if steps is None:
        return []
    at = index_of(steps, lambda s: run_of(s) == FETCH and not inside(s))
    if not at:
        return [f"no step runs {FETCH} outside the namespace"]
    first_open = index_of(steps, opens)
    if first_open and at[0] > first_open[0]:
        return [f"{label(at[0], steps[at[0]])} fetches after the namespace opens"]
    return []


def rule_open(doc, job, steps):
    """One step opens one namespace, outside it, and nothing redirects it."""
    if steps is None:
        return []
    out = []
    at = index_of(steps, opens)
    if len(at) != 1:
        out.append(f"{len(at)} steps run {OPEN}, not one")
    out += [f"{label(i, steps[i])} opens the namespace from inside one" for i in at if inside(steps[i])]
    places = [("the workflow", doc.get("env")), (f"job {JOB}", (job or {}).get("env"))]
    places += [(label(i, s), s.get("env")) for i, s in enumerate(steps)]
    for where, env in places:
        for name in RECORD:
            if isinstance(env, dict) and name in env:
                out.append(f"{where} sets {name}")
    return out


def rule_canary(doc, job, steps):
    """The canary runs in the namespace after it opens and before every
    step that runs the tests."""
    if steps is None:
        return []
    at = index_of(steps, is_canary)
    if len(at) != 1:
        return [f"{len(at)} steps are named {CANARY}, not one"]
    i, step = at[0], steps[at[0]]
    out = []
    if run_of(step) != CANARY_RUN:
        out.append(f"{label(i, step)} does not run {CANARY_RUN}")
    if not inside(step):
        out.append(f"{label(i, step)} is not in the namespace")
    first_open = index_of(steps, opens)
    if first_open and i < first_open[0]:
        out.append(f"{label(i, step)} comes before the namespace opens")
    tests = index_of(steps, runs_tests)
    if tests and i > tests[0]:
        out.append(f"{label(i, step)} comes after {label(tests[0], steps[tests[0]])}")
    return out


def rule_tests(doc, job, steps):
    """The release tests run, with --offline, in the namespace."""
    if steps is None:
        return []
    out = []
    if not index_of(steps, lambda s: run_of(s) == TESTS):
        out.append(f"no step runs {TESTS}")
    for i in index_of(steps, runs_tests):
        if not inside(steps[i]):
            out.append(f"{label(i, steps[i])} runs tests outside the namespace")
    return out


def uploads(step):
    """The step only uses the action that keeps an artifact: it runs no
    command of its own."""
    return str(step.get("uses", "")).startswith(UPLOAD) and "run" not in step and "shell" not in step


def rule_inside(doc, job, steps):
    """No step after the namespace opens runs outside it, but the upload of
    the test report after every step that runs the tests."""
    if steps is None:
        return []
    first_open = index_of(steps, opens)
    if not first_open:
        return []
    tests = index_of(steps, runs_tests)
    last = tests[-1] if tests else len(steps)
    return [
        f"{label(i, s)} runs outside the namespace after it opens"
        for i, s in enumerate(steps)
        if i > first_open[0] and not opens(s) and not inside(s) and not (uploads(s) and i > last)
    ]


def rule_before(doc, job, steps):
    """Before the namespace opens, Cargo only fetches."""
    if steps is None:
        return []
    first_open = index_of(steps, opens)
    if not first_open:
        return []
    return [
        f"{label(i, s)} runs Cargo before the namespace opens"
        for i, s in enumerate(steps[: first_open[0]])
        if re.search(r"\bcargo\b", run_of(s)) and run_of(s) != FETCH
    ]


def rule_unconditional(doc, job, steps):
    """The fetch, the open, the canary and the tests have no if and no
    continue-on-error, so none can be skipped or fail softly."""
    if steps is None:
        return []
    out = []
    for i, s in enumerate(steps):
        if run_of(s) in (FETCH, OPEN) or is_canary(s) or runs_tests(s):
            out += [f"{label(i, s)} has {key}" for key in ("if", "continue-on-error") if key in s]
    return out


def rule_guard(doc, job, steps):
    """The rust job runs the toolchain tests, which require this job's own
    workflow test, from one step with no if, continue-on-error or shell, on
    a job with no if and no continue-on-error."""
    jobs = doc.get("jobs") if isinstance(doc, dict) else None
    rust = jobs.get(GUARD_JOB) if isinstance(jobs, dict) else None
    found = rust.get("steps") if isinstance(rust, dict) else None
    found = [s for s in found if isinstance(s, dict)] if isinstance(found, list) else []
    at = index_of(found, lambda s: run_of(s) == GUARD)
    if len(at) != 1:
        return [f"{len(at)} steps of job {GUARD_JOB} run {GUARD}, not one"]
    out = [f"job {GUARD_JOB} has {key}" for key in ("if", "continue-on-error") if key in rust]
    step = found[at[0]]
    out += [f"job {GUARD_JOB}: {label(at[0], step)} has {key}" for key in ("if", "continue-on-error", "shell") if key in step]
    return out


RULES = (
    rule_triggers,
    rule_job,
    rule_fetch,
    rule_open,
    rule_canary,
    rule_tests,
    rule_inside,
    rule_before,
    rule_unconditional,
    rule_guard,
)


def check(text, rules=RULES):
    """Every problem with the no-network job in the workflow `text`."""
    try:
        doc = load(text)
    except YamlError as err:
        return [f"not read: {err}"]
    if not isinstance(doc, dict):
        return ["not read: the workflow is not a mapping"]
    job, steps = steps_of(doc)
    return [p for rule in rules for p in rule(doc, job, steps)]


def main(argv):
    if len(argv) > 1:
        print("usage: python3 tools/check_workflow.py [WORKFLOW]", file=sys.stderr)
        return 2
    path = Path(argv[0]) if argv else WORKFLOW
    problems = check(path.read_text(encoding="utf-8"))
    for p in problems:
        print(f"{path}: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"{path}: job {JOB} fetches, opens one namespace, runs {CANARY}, then the tests in it")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
