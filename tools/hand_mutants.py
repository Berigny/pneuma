#!/usr/bin/env python3
"""The hand-mutant runner (foundation 2.5; docs/contracts/ci.md, section 5).

    python3 tools/hand_mutants.py [--list FILE] [--check] [--timeout SECONDS] [NAME ...]

Each entry of the list, tools/hand_mutants.toml by default, names a file, a
text that occurs in it exactly once, the text's replacement, and the test
that must then fail. Where one text repeats, as a rule set's lines do across
the cases of a vector file, the entry may name a second text, `after`, that
occurs once; the replacement then goes at the text's first occurrence after
it. For each entry, in a copy of the repository, the runner:

1. runs the test on the unchanged copy, where it must pass as the one test
   run;
2. puts the replacement in and builds the test, which must build;
3. runs the test again: if it fails, the mutant is killed;
4. puts the text back.

A mutant whose test passes has survived: a rule changed and no test
noticed. The run fails, exit 1, unless every mutant it runs is killed. A
list with a problem, or a NAME that selects no entry, fails it before
anything runs, exit 2.

--check reads the list and checks each entry against the files, and runs
nothing. NAME runs only the entries whose name contains it.

The copy holds the files Git would keep (tracked, and new ones it does not
ignore) under target/hand-mutants/src, and builds into
target/hand-mutants/target, so the checkout itself never changes and a
later run rebuilds only what changed. Standard library only.
"""

import os
import re
import shutil
import signal
import subprocess
import sys
import tomllib
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
LIST = ROOT / "tools" / "hand_mutants.toml"
TIMEOUT = 900

FIELDS = ("name", "file", "old", "new", "test")
# An optional field: a text that occurs once, before the place to change.
OPTIONAL = ("after",)
TEST_FIELDS = ("package", "target", "name")
# A Cargo package, a test target ("lib" for the library's unit tests) and a
# test's path within its target.
PACKAGE = re.compile(r"[A-Za-z0-9_-]+")
TARGET = re.compile(r"[A-Za-z0-9_-]+")
TEST = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*")
RESULT = re.compile(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed;", re.M)


class ListError(Exception):
    def __init__(self, problems):
        super().__init__("\n".join(problems))
        self.problems = problems


def load(path, root):
    """The list's entries, each a dict of FIELDS, checked against `root`.

    Every problem is reported, never only the first: a field missing, blank,
    unknown or of the wrong type, a name given twice, a file outside the
    repository or missing, a text that does not occur exactly once, an
    `after` that does not occur exactly once or has no text after it, a
    replacement equal to its text, or a test that does not name a package,
    a target and a test.
    """
    try:
        doc = tomllib.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as err:
        raise ListError([f"{path}: not readable: {err}"]) from None
    problems = []
    if set(doc) != {"mutant"} or not isinstance(doc["mutant"], list) or not doc["mutant"]:
        raise ListError([f"{path}: the list holds only [[mutant]] entries, at least one"])
    seen = set()
    entries = []
    for n, entry in enumerate(doc["mutant"], 1):
        where = f"{path}: entry {n}"
        if not isinstance(entry, dict):
            problems.append(f"{where}: not a table")
            continue
        if isinstance(entry.get("name"), str) and entry["name"].strip():
            where += f" ({entry['name']})"
        bad = entry_problems(entry, root, seen)
        problems += [f"{where}: {p}" for p in bad]
        if not bad:
            entries.append(entry)
    if problems:
        raise ListError(problems)
    return entries


def entry_problems(entry, root, seen):
    out = [f"unknown field {k}" for k in entry if k not in FIELDS + OPTIONAL]
    for k in FIELDS + OPTIONAL:
        if k not in entry:
            if k in FIELDS:
                out.append(f"no {k}")
        elif k != "test" and (not isinstance(entry[k], str) or not entry[k].strip()):
            out.append(f"{k} is not a text")
    if out:
        return out
    if entry["name"] in seen:
        out.append("name given twice")
    seen.add(entry["name"])
    out += test_problems(entry["test"])
    if entry["old"] == entry["new"]:
        out.append("new is the same as old")
    rel = PurePosixPath(entry["file"])
    if rel.is_absolute() or ".." in rel.parts or str(rel) != entry["file"]:
        out.append("file is not a plain path inside the repository")
        return out
    path = Path(root, *rel.parts)
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        out.append(f"file {entry['file']} cannot be read")
        return out
    anchor = entry.get("after")
    if anchor is None:
        count = text.count(entry["old"])
        if count != 1:
            out.append(f"old occurs {count} times in {entry['file']}, not once")
        return out
    count = text.count(anchor)
    if count != 1:
        out.append(f"after occurs {count} times in {entry['file']}, not once")
    elif entry["old"] not in text[text.index(anchor) + len(anchor):]:
        out.append(f"old does not occur after the text after names in {entry['file']}")
    return out


def mutate(text, entry):
    """The text with the entry's replacement in: at the one occurrence of
    `old`, or, with `after`, at the first occurrence of `old` after the end
    of `after`'s one occurrence."""
    start = 0
    if "after" in entry:
        start = text.index(entry["after"]) + len(entry["after"])
    at = text.index(entry["old"], start)
    return text[:at] + entry["new"] + text[at + len(entry["old"]):]


def test_problems(test):
    if not isinstance(test, dict):
        return ["test is not a table of package, target and name"]
    out = [f"unknown test field {k}" for k in test if k not in TEST_FIELDS]
    out += [f"no test {k}" for k in TEST_FIELDS if not isinstance(test.get(k), str)]
    if out:
        return out
    for k, form in (("package", PACKAGE), ("target", TARGET), ("name", TEST)):
        if not form.fullmatch(test[k]):
            out.append(f"test {k} {test[k]!r} is not a Cargo {k}")
    return out


def tracked_files(root):
    """The files Git would keep: tracked, and new ones it does not ignore."""
    out = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        capture_output=True,
        check=True,
    ).stdout
    return sorted({p for p in out.decode("utf-8").split("\0") if p})


def make_copy(root, copy):
    """Brings the copy at `copy` up to the repository's files.

    A file whose bytes differ is written afresh, so its time is newer than
    any build from an earlier run's mutant, and Cargo rebuilds from it; a
    file that is the same is left alone, so Cargo need not. Files the
    repository no longer holds are removed.
    """
    wanted = {}
    for rel in tracked_files(root):
        src = Path(root, rel)
        if src.is_file():  # not one deleted in the working tree
            wanted[Path(copy, rel)] = src
    if copy.exists():
        for path in sorted(copy.rglob("*"), reverse=True):
            if path.is_dir() and not path.is_symlink():
                if not any(path.iterdir()):
                    path.rmdir()
            elif path not in wanted:
                path.unlink()
    for dst, src in wanted.items():
        data = src.read_bytes()
        if dst.is_symlink() or not dst.is_file() or dst.read_bytes() != data:
            if dst.is_symlink():
                dst.unlink()
            dst.parent.mkdir(parents=True, exist_ok=True)
            dst.write_bytes(data)
        shutil.copymode(src, dst)


class Cargo:
    """Runs `cargo test` for one test in the copy, into a shared target."""

    def __init__(self, program, copy, target_dir, timeout):
        self.program = program
        self.copy = copy
        self.env = dict(os.environ, CARGO_TARGET_DIR=str(target_dir))
        self.timeout = timeout

    def args(self, test, build_only):
        select = ["--lib"] if test["target"] == "lib" else ["--test", test["target"]]
        args = [self.program, "test", "--locked", "-p", test["package"], *select]
        if build_only:
            return args + ["--no-run"]
        return args + ["--", "--exact", test["name"]]

    def run(self, test, build_only=False):
        """(exit code, output), or (None, output) on a timeout."""
        child = subprocess.Popen(
            self.args(test, build_only),
            cwd=self.copy,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        try:
            out, _ = child.communicate(timeout=self.timeout)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            out, _ = child.communicate()
            return None, out.decode("utf-8", "replace")
        return child.returncode, out.decode("utf-8", "replace")


def results(output):
    """(passed, failed) of each test binary's summary line."""
    return [(int(p), int(f)) for _, p, f in RESULT.findall(output)]


def baseline(cargo, test):
    """None when the unchanged test passes as the one test run, else why."""
    code, out = cargo.run(test)
    if code is None:
        return "the test timed out unchanged", out
    if code != 0:
        return "the test does not pass unchanged", out
    if results(out) != [(1, 0)]:
        return "the test name selects no test, or more than one", out
    return None, out


def outcome(cargo, test):
    """("killed" or a word for what else happened, output) for the mutant."""
    code, out = cargo.run(test, build_only=True)
    if code is None:
        return "timed out building", out
    if code != 0:
        return "does not build", out
    code, out = cargo.run(test)
    if code is None:
        return "timed out", out
    if code == 0:
        return "survived", out
    # The test failed if it ran as the one test and did not pass; a test
    # process that dies before its summary failed too.
    found = results(out)
    if "running 1 test" in out and found in ([(0, 1)], []):
        return "killed", out
    return "failed without the test failing", out


# How each outcome is reported: only "killed" passes.
LABELS = {
    "killed": "killed",
    "survived": "SURVIVED",
    "does not build": "UNVIABLE",
    "timed out building": "TIMEOUT",
    "timed out": "TIMEOUT",
    "failed without the test failing": "UNCLEAR",
}


def tail(output, lines=20):
    return "\n".join("    " + line for line in output.rstrip().splitlines()[-lines:])


def run(entries, root, program, timeout, out):
    """Runs each entry; returns how many were not killed."""
    work = Path(root, "target", "hand-mutants")
    copy = work / "src"
    make_copy(root, copy)
    cargo = Cargo(program, copy, work / "target", timeout)
    failed = 0
    for entry in entries:
        name = entry["name"]
        path = Path(copy, *PurePosixPath(entry["file"]).parts)
        saved = path.read_bytes()
        why, output = baseline(cargo, entry["test"])
        if why is not None:
            print(f"BAD      {name}: {why}", file=out)
            print(tail(output), file=out)
            failed += 1
            continue
        text = saved.decode("utf-8")
        path.write_bytes(mutate(text, entry).encode("utf-8"))
        try:
            what, output = outcome(cargo, entry["test"])
        finally:
            path.write_bytes(saved)
        if what in ("killed", "survived"):
            print(f"{LABELS[what]:8} {name}", file=out)
        else:
            print(f"{LABELS[what]:8} {name}: the mutant {what}", file=out)
            print(tail(output), file=out)
        if what != "killed":
            failed += 1
    return failed


USAGE = "usage: python3 tools/hand_mutants.py [--list FILE] [--check] [--timeout SECONDS] [NAME ...]"


def main(argv, out=None, root=ROOT, program="cargo"):
    out = out or sys.stdout
    path, check_only, timeout, names = LIST, False, TIMEOUT, []
    args = list(argv)
    while args:
        arg = args.pop(0)
        if arg == "--check":
            check_only = True
        elif arg in ("--list", "--timeout") and args:
            value = args.pop(0)
            if arg == "--list":
                path = Path(value)
            elif value.isdigit() and int(value) > 0:
                timeout = int(value)
            else:
                print(USAGE, file=sys.stderr)
                return 2
        elif arg.startswith("-"):
            print(USAGE, file=sys.stderr)
            return 2
        else:
            names.append(arg)
    try:
        entries = load(path, root)
    except ListError as err:
        for p in err.problems:
            print(p, file=out)
        return 2
    if names:
        entries = [e for e in entries if any(n in e["name"] for n in names)]
        if not entries:
            print(f"no entry's name holds {' or '.join(names)}", file=out)
            return 2
    if check_only:
        noun = "hand mutant" if len(entries) == 1 else "hand mutants"
        print(f"{len(entries)} {noun} read; each names one place in its file", file=out)
        return 0
    failed = run(entries, root, program, timeout, out)
    print(f"\n{len(entries) - failed} of {len(entries)} hand mutants killed", file=out)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
