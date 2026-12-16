#!/usr/bin/env python3
"""Run pneuma's epic plans on pneuma's own rule engine, and check that it
agrees with Hence.

Each Hence SPL plan is translated into a pneuma rule set
(docs/contracts/reason.md) and run on the reference engine
(tools/ref/reason.py):

- (given x) is a checked fact. Statements inside a (claims ...) block are
  read as if outside it; the block's attribution is kept as the fact's source.
- (normally r body x) is a default rule; (always r body x) a fixed rule.
- A rule or defeater whose head is (not x) becomes an overturn condition on
  every default rule concluding x that it is not ranked below by (prefer ...).
  A fixed rule is never targeted: in both logics it outranks a default.
- A negative default that nothing positive answers, such as a plan's
  r-pending-FACT, needs no counterpart: pneuma never takes absence as
  falsity (docs/proposed.md section 7), so FACT simply does not hold until it
  is recorded.
- A label longer than pneuma's 64-character limit gets a stable id from its
  hash (`short`); only rule labels are that long.

Agreement means the positive literals Hence concludes (+d in
`hence query trace`) are exactly the facts and held atoms of the pneuma run.
Hence's negative conclusions (~x) are not compared: they are the closed-world
defaults pneuma does without.

Tickets carry a record block: a fenced ```record block of TOML that walks the
ticket as a subject (development/ticket-records.md). Plain code checks its
pinned artifacts, pneuma's engine derives each claim's status, and the result
is compared with Hence's completed-TASK.

A record may name the commit it pins (a snapshot) and pin one section of a
Markdown file. A claim may cite CI runs; plain code checks each against
GitHub's own record of the run, through the gh client, unless --offline. A
citation may name a test: plain code then reads the job's test report, an
artifact of the run (docs/contracts/ci.md, section 12), checks it against the
sha256 GitHub's record gives it, and finds the test there with result ok.
A citation may name the mutants workflow: plain code then checks every shard
or the hand list passed on the claim's own content, reads the shards' reports
for a mutant tested in the claim's files, and prints the run's scope.

Usage, from the repository root:
    python3 -I development/tools/plan_walk.py [--root REPO] [--hence PATH] [--strict] [--offline] FILE.spl...
    python3 -I development/tools/plan_walk.py --no-hence FILE.spl...   translate and run only
    python3 -I development/tools/plan_walk.py --offline --emit DIR FILE.spl...
                                       also write each run's rule set, facts and held
                                       atoms for the Rust engine's test (plans.rs)
    python3 -I development/tools/plan_walk.py [--at REV] --pin TICKET.md...
                                       record artifact hashes, from REV if given
Each recorded ticket is also graded toward the full score
(development/INITIATION.md, "Aim for the full score"): design 5's bands and
lowest-level rule, from tools/ref/grades.py, over items counted from the
record, git, the plans and GitHub's record. A grade is printed and emitted,
never written and never a gate.

Exit status 1 on any disagreement between the engines, a translation error or
a malformed record; with --strict, also on a ticket to revisit or a capture
GitHub's record refuses. A change since a snapshot's commit is a notice only.
"""

import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from ref import grades, reason  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
import spl_lint  # noqa: E402

LIMIT = 4096
MAX_NAME = 64


def short(name):
    """A name pneuma's checker accepts. Hence writes propagation labels longer
    than pneuma's 64-character limit; those get a stable id from their hash."""
    if len(name) <= MAX_NAME:
        return name
    return "h-" + hashlib.sha256(name.encode()).hexdigest()[:16]


class Untranslatable(ValueError):
    pass


def literal(node):
    """(name, positive) of a 0-ary literal: a symbol or (not symbol)."""
    value, _ = node
    if isinstance(value, str):
        return value, True
    if value and value[0][0] == "not" and len(value) == 2 and isinstance(value[1][0], str):
        return value[1][0], False
    raise Untranslatable(f"unsupported literal {value!r}")


def body(node):
    value, _ = node
    if isinstance(value, list) and value and value[0][0] == "and":
        return [literal(n) for n in value[1:]]
    return [literal(node)]


def statements(forms):
    """The plan's statements, with (claims ...) blocks opened."""
    for node, line in forms:
        head = node[0][0]
        if head == "claims":
            inner = [(n, l) for n, l in node[1:] if isinstance(n, list)]
            yield from statements(inner)
        else:
            yield node, line


def read(path):
    src = Path(path).read_text(encoding="utf-8")
    forms = spl_lint.parse(spl_lint.tokenize(src, str(path)), str(path))
    facts, rules, prefers, meta = set(), [], [], {}
    for node, line in statements(forms):
        kind = node[0][0]
        if kind == "given":
            name, positive = literal(node[1])
            if not positive:
                raise Untranslatable(f"{path}:{line}: a negative fact")
            facts.add(name)
        elif kind in ("normally", "always", "except"):
            if len(node) != 4:
                raise Untranslatable(f"{path}:{line}: an unlabelled rule")
            label = node[1][0]
            name, positive = literal(node[3])
            for b, pos in body(node[2]):
                if not pos:
                    raise Untranslatable(f"{path}:{line}: a negative body literal {b}")
            rules.append({"id": short(label), "kind": kind, "body": [b for b, _ in body(node[2])],
                          "head": name, "positive": positive})
        elif kind == "prefer":
            names = [short(n[0]) for n in node[1:]]
            prefers += [(names[0], loser) for loser in names[1:]]
        elif kind == "meta":
            label = node[1][0]
            for prop in node[2:]:
                if isinstance(prop[0], list) and prop[0][0][0] == "description" and len(prop[0]) > 1:
                    meta[label] = prop[0][1][0].lstrip('"')
        elif kind in ("import", "provide"):
            raise Untranslatable(f"{path}:{line}: {kind} is not translated")
        else:
            raise Untranslatable(f"{path}:{line}: {kind} is not translated")
    read.meta = meta
    return facts, rules, prefers


def rule_set(name, facts, rules, prefers):
    """The pneuma rule set of a plan, as TOML text."""
    above = set(prefers)
    positive = [r for r in rules if r["positive"] and r["kind"] != "except"]
    overturns = []
    for r in rules:
        if r["positive"] and r["kind"] != "except":
            continue
        targets = [p["id"] for p in positive
                   if p["head"] == r["head"] and p["kind"] == "normally" and (p["id"], r["id"]) not in above]
        if targets and r["kind"] == "always":
            raise Untranslatable(f"fixed rule {r['id']} against defaults")
        if targets:
            overturns.append({"id": r["id"], "targets": targets, "body": r["body"]})
    derived = {r["head"] for r in positive}
    clash = derived & facts
    read_ = {b for r in positive for b in r["body"]} | {b for o in overturns for b in o["body"]}
    given = (read_ - derived) | facts
    lines = [f'id = "pneuma-rules-plan-{name}/0"', 'engine = "pneuma-reason/0"', "", "[limits]",
             f"max_facts = {LIMIT}", f"max_candidates = {LIMIT}", f"max_held = {LIMIT}"]
    for p in sorted(given - clash):
        lines += ["", "[[predicate]]", f'name = "{p}"', "args = []", 'origin = "checked"']
    for p in sorted(derived):
        lines += ["", "[[predicate]]", f'name = "{p}"', "args = []", 'origin = "derived"']
    q = lambda xs: "[" + ", ".join(f'["{x}"]' for x in xs) + "]"  # noqa: E731
    for r in positive:
        kind = "fixed" if r["kind"] == "always" else "default"
        lines += ["", "[[rule]]", f'id = "{r["id"]}"', f'kind = "{kind}"', f'head = ["{r["head"]}"]',
                  f"body = {q(r['body'])}"]
    for o in overturns:
        targets = "[" + ", ".join(f'"{t}"' for t in o["targets"]) + "]"
        lines += ["", "[[overturn]]", f'id = "{o["id"]}"', f"targets = {targets}", f"body = {q(o['body'])}"]
    return "\n".join(lines) + "\n", clash


# ---- ticket records ------------------------------------------------------

TRACE = "ticket-walk/0"
FOUNDATIONAL = ["0", "O", "X", "1", "2", "O", "X", "3"]
TRANSFORMATIVE = FOUNDATIONAL + ["4", "O", "X", "5", "6", "O", "X", "7"]
BLOCK = re.compile(r"^```record\n(.*?)^```", re.S | re.M)
HEX = re.compile(r"[0-9a-f]{64}")
SHA1 = re.compile(r"[0-9a-f]{40}")
RUN = re.compile(r"[0-9]{1,20}")
CLAIM = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
HEADING = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$")
CHECKED = ["artifacts_pinned", "artifacts_match", "artifact_changed", "artifact_missing",
           "check_captured", "claim_disputed"]
STATUS_ORDER = ["unknown", "defeated", "defeasibly-warranted", "strictly-established"]
WORKFLOW = ".github/workflows/ci.yml"


def ticket_file(plan, description):
    m = re.match(r"([ES]\d+-T\d+)\b", description or "")
    if not m:
        return None
    found = sorted((Path(plan).parent / "tickets").glob(m.group(1) + "-*.md"))
    return found[0] if found else None


def blocks(text):
    return [(m.start(1), m.end(1), m.group(1)) for m in BLOCK.finditer(text)]


def git(*args):
    out = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True)
    return out.stdout if out.returncode == 0 else None


def file_bytes(path, rev=None):
    """A file's bytes in the working tree, or at a commit; None when absent."""
    if rev is None:
        f = ROOT / path
        return f.read_bytes() if f.is_file() else None
    return git("show", f"{rev}:{path}")


def section_of(data, heading):
    """The text from a Markdown heading to the next heading of its level or
    higher, outside fenced code; None when the heading is absent or repeated."""
    lines = data.decode("utf-8").splitlines(keepends=True)
    fence, found, level, out = False, [], 0, []
    for i, line in enumerate(lines):
        if line.startswith("```"):
            fence = not fence
        m = None if fence else HEADING.match(line)
        if m and m.group(2) == heading:
            found.append(i)
    if len(found) != 1:
        return None
    level = len(HEADING.match(lines[found[0]]).group(1))
    fence = False
    for line in lines[found[0]:]:
        if out and line.startswith("```"):
            fence = not fence
        m = None if fence or not out else HEADING.match(line)
        if m and len(m.group(1)) <= level:
            break
        out.append(line)
    return "".join(out).encode("utf-8")


def artifact_hash(art, rev=None):
    data = file_bytes(art["path"], rev)
    if data is not None and art.get("section"):
        data = section_of(data, art["section"])
    return None if data is None else hashlib.sha256(data).hexdigest()


def sha256_file(path):
    return artifact_hash({"path": path})


def validate(record, task):
    errs = []
    if record.get("trace") != TRACE:
        errs.append(f"trace must be {TRACE!r}")
    if record.get("subject") != f"task:{task}":
        errs.append(f"subject must be 'task:{task}'")
    for field in ("context", "goal"):
        if not isinstance(record.get(field), str) or not record.get(field):
            errs.append(f"{field} is required")
    if record.get("path") not in (FOUNDATIONAL, TRANSFORMATIVE):
        errs.append("path must be the foundational walk, or it followed by the transformative walk")
    commit = record.get("commit")
    if commit is not None and not (isinstance(commit, str) and SHA1.fullmatch(commit)):
        errs.append("commit must be a full 40-digit commit id")
    claims = record.get("claim")
    if not isinstance(claims, list) or not claims:
        errs.append("at least one [[claim]] is required")
        return errs
    seen = set()
    for c in claims:
        cid = c.get("id")
        if not isinstance(cid, str) or not CLAIM.fullmatch(cid) or cid in seen:
            errs.append(f"claim id {cid!r} is missing, malformed or repeated")
        seen.add(cid)
        if not isinstance(c.get("says"), str):
            errs.append(f"claim {cid}: says is required")
        for a in c.get("artifacts", []):
            if not isinstance(a, dict) or not isinstance(a.get("path"), str):
                errs.append(f"claim {cid}: an artifact needs a path")
            elif "sha256" in a and not HEX.fullmatch(str(a["sha256"])):
                errs.append(f"claim {cid}: {a['path']} has a malformed sha256")
            elif "section" in a and not isinstance(a["section"], str):
                errs.append(f"claim {cid}: {a['path']} has a malformed section")
        for k in c.get("checks", []):
            if not isinstance(k, dict) or not isinstance(k.get("command"), str) or k.get("by") != "local":
                errs.append(f"claim {cid}: a check needs a command and by = \"local\"")
        for cap in c.get("captured", []):
            if not isinstance(cap, dict) or not RUN.fullmatch(str(cap.get("run", ""))) \
                    or not isinstance(cap.get("job"), str):
                errs.append(f"claim {cid}: a capture needs a run id and a job")
            elif commit is None:
                errs.append(f"claim {cid}: a capture needs the record's commit")
            elif "test" in cap and not (isinstance(cap["test"], str) and cap["test"].strip()):
                errs.append(f"claim {cid}: a capture's test must name a test")
            elif "report" in cap and not ("test" in cap and HEX.fullmatch(str(cap["report"]))):
                errs.append(f"claim {cid}: a capture's report is the sha256 of the report that holds its test")
    return errs


# ---- captured CI runs -------------------------------------------------------

def job_names(commit, workflow=WORKFLOW):
    """CI job keys and their display names, from the workflow at a commit."""
    data = file_bytes(workflow, commit)
    if data is None:
        return {}
    names, key, in_jobs = {}, None, False
    for line in data.decode("utf-8").splitlines():
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" ") and not line.startswith("#"):
            in_jobs = False
        if not in_jobs:
            continue
        m = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if m:
            key = m.group(1)
            names[key] = key
            continue
        m = re.match(r"^    name:\s*(.+?)\s*$", line)
        if m and key and names[key] == key:
            names[key] = m.group(1).strip("\"'")
    return names


def github_fetch():
    """Read a CI run from GitHub's own record, through the gh client. A run's
    artifacts are listed when first asked for, and an artifact's bytes are
    downloaded only when read."""
    url = (git("remote", "get-url", "origin") or b"").decode().strip()
    m = re.search(r"github\.com[:/]([^/]+/[^/]+?)(?:\.git)?$", url)
    if not m:
        return None
    repo, cache, listed = m.group(1), {}, {}

    def gh(path):
        out = subprocess.run(["gh", "api", f"repos/{repo}/actions/{path}"], capture_output=True)
        if out.returncode:
            err = out.stderr.decode("utf-8", "replace").strip()
            raise LookupError(err.splitlines()[-1] if err else "gh failed")
        return out.stdout

    def api(path):
        return json.loads(gh(path))

    def artifacts(run_id):
        if run_id not in listed:
            found = api(f"runs/{run_id}/artifacts?per_page=100").get("artifacts", [])
            listed[run_id] = [{"name": a.get("name"), "expired": a.get("expired"), "digest": a.get("digest"),
                               "zip": lambda aid=a.get("id"): gh(f"artifacts/{aid}/zip")} for a in found]
        return listed[run_id]

    def fetch(run_id):
        if run_id not in cache:
            run = api(f"runs/{run_id}")
            jobs = api(f"runs/{run_id}/jobs?per_page=100")
            cache[run_id] = {"head_sha": run.get("head_sha"), "path": run.get("path", ""),
                             "event": run.get("event"), "head_branch": run.get("head_branch"),
                             "jobs": [{"name": j.get("name"), "conclusion": j.get("conclusion")}
                                      for j in jobs.get("jobs", [])],
                             "artifacts": lambda: artifacts(run_id)}
        return cache[run_id]
    return fetch


# A job's test report (docs/contracts/ci.md, section 12): one JSON file in an
# artifact of the run named for the job.
REPORT_FORMAT = "pneuma-test-report/0"
REPORT_FILE = "test-report.json"
REPORT_LIMIT = 64 << 20
# Results that say a test did not run: libtest's ignored, unittest's skipped.
NOT_RUN = ("ignored", "skipped")


class Unverified(str):
    """Why a capture could not be checked, when that is not a refusal: the
    artifact it needs has expired, as each one does when the repository's
    retention ends. The claim is then warranted at best, never established."""


def report_name(job):
    return f"test-report-{job}"


def run_artifact(cap, run, name):
    """(bytes, None) for the run's one artifact `name` when its bytes match
    the sha256 GitHub's record gives it, else (None, why not)."""
    try:
        found = [a for a in run["artifacts"]() if a.get("name") == name]
    except (LookupError, OSError, ValueError) as e:
        return None, f"run {cap['run']}: its artifacts were not read: {e}"
    if len(found) != 1:
        return None, f"run {cap['run']} has no single artifact {name}"
    art = found[0]
    if art.get("expired"):
        return None, Unverified(f"run {cap['run']}: artifact {name} has expired, so it shows nothing")
    digest = str(art.get("digest") or "")
    if not (digest.startswith("sha256:") and HEX.fullmatch(digest[len("sha256:"):])):
        return None, f"run {cap['run']}: GitHub's record gives artifact {name} no sha256"
    try:
        data = art["zip"]()
    except (LookupError, OSError) as e:
        return None, f"run {cap['run']}: artifact {name} was not read: {e}"
    if hashlib.sha256(data).hexdigest() != digest[len("sha256:"):]:
        return None, f"run {cap['run']}: artifact {name} does not match the sha256 GitHub's record gives it"
    return data, None


def verify_test(cap, run):
    """None when the job's report in the run shows the named test passed,
    else why not."""
    name = report_name(cap["job"])
    data, why = run_artifact(cap, run, name)
    if why:
        return why
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            info = z.getinfo(REPORT_FILE)
            if info.file_size > REPORT_LIMIT:
                raise ValueError("too large")
            raw = z.read(info)
        report = json.loads(raw.decode("utf-8"))
    except (zipfile.BadZipFile, KeyError, ValueError, UnicodeDecodeError):
        return f"run {cap['run']}: artifact {name} holds no {REPORT_FILE} that reads"
    if "report" in cap and hashlib.sha256(raw).hexdigest() != cap["report"]:
        return f"run {cap['run']}: the report in {name} is not the one the record pins by its sha256"
    if not isinstance(report, dict) or report.get("format") != REPORT_FORMAT:
        return f"run {cap['run']}: the report in {name} is not {REPORT_FORMAT}"
    if report.get("job") != cap["job"]:
        return f"run {cap['run']}: the report in {name} is job {report.get('job')!r}'s, not {cap['job']}'s"
    if str(report.get("run")) != str(cap["run"]):
        return f"run {cap['run']}: the report in {name} is from run {report.get('run')}"
    tests = report.get("tests") if isinstance(report.get("tests"), list) else []
    results = [t.get("result") for t in tests if isinstance(t, dict) and t.get("id") == cap["test"]]
    if not results:
        return f"run {cap['run']}: job {cap['job']}'s report has no test {cap['test']}"
    # A test the job ran more than once, as the rust job runs the debug and
    # release builds, passed when every run that was not skipped passed.
    ran = [r for r in results if r not in NOT_RUN]
    if not ran:
        return f"run {cap['run']}: in job {cap['job']}'s report, test {cap['test']} never ran"
    if any(r != "ok" for r in ran):
        bad = ", ".join(sorted({str(r) for r in ran} - {"ok"}))
        return f"run {cap['run']}: in job {cap['job']}'s report, test {cap['test']} is {bad}, not ok"
    return None


def verify_capture(cap, commit, fetch, claim=None, info=None):
    """None when GitHub's record shows the job passed at the commit, else why
    not. A capture of the mutants workflow is checked by verify_mutants."""
    workflow = cap.get("workflow", "ci")
    if workflow == "mutants":
        return verify_mutants(cap, commit, fetch, claim or {}, {} if info is None else info)
    if workflow != "ci":
        return f"run {cap['run']}: workflow {workflow!r} is neither ci, {WORKFLOW}, nor mutants, {MUTANTS_WORKFLOW}"
    names = job_names(commit)
    if cap["job"] not in names:
        return f"job {cap['job']} is not in {WORKFLOW} at {commit[:7]}"
    try:
        run = fetch(str(cap["run"]))
    except (LookupError, OSError) as e:
        return f"run {cap['run']}: {e}"
    if run["head_sha"] != commit:
        return f"run {cap['run']} is at {str(run['head_sha'])[:7]}, not {commit[:7]}"
    if not str(run.get("path", "")).startswith(WORKFLOW):
        return f"run {cap['run']} is not the {WORKFLOW} workflow"
    job = [j for j in run["jobs"] if j["name"] == names[cap["job"]]]
    if len(job) != 1:
        return f"run {cap['run']} has no single job named {names[cap['job']]!r}"
    if job[0]["conclusion"] != "success":
        return f"run {cap['run']}: job {cap['job']} concluded {job[0]['conclusion']}"
    if "test" in cap:
        return verify_test(cap, run)
    return None


# The mutants workflow (.github/workflows/mutants.yml; docs/contracts/ci.md,
# section 4). Its `mutants` job runs as eight shards, each keeping its
# cargo-mutants output folder as the artifact mutants-shard-<k>; its
# `hand-mutants` job runs the hand list and keeps nothing. A claim that cites
# a job pins that job's exclusions or list, so a change to it overturns the
# claim through its pin.
MUTANTS_WORKFLOW = ".github/workflows/mutants.yml"
MUTANTS_JOBS = {"mutants": ".cargo/mutants.toml", "hand-mutants": "tools/hand_mutants.toml"}
SHARDS = 8
SHARD = "${{ matrix.shard }}"
MUTANTS_FILE = "outcomes.json"
# cargo-mutants' summaries of a mutant tested, and how a note names them.
TESTED = {"CaughtMutant": "caught", "Unviable": "unviable", "MissedMutant": "missed", "Timeout": "timed out"}


class Scope(str):
    """What a mutants capture covers, printed beside its claim."""


def shard_name(k):
    return f"mutants-shard-{k}"


def label(art):
    return art["path"] + (f" § {art['section']}" if art.get("section") else "")


def run_at(cap, head, commit, claim):
    """None when a run at `head` speaks to the record's commit: it is that
    commit, or an ancestor whose bytes for every artifact of the claim equal
    their pins. A pull request's run is at its branch head, not at the merge
    commit where the record is pinned, so only content ties the two."""
    if head == commit:
        return None
    head = str(head or "")
    if not SHA1.fullmatch(head) or git("cat-file", "-e", f"{head}^{{commit}}") is None:
        return f"run {cap['run']} is at {head[:7] or 'no commit'}, which is not in this repository"
    if git("merge-base", "--is-ancestor", head, commit) is None:
        return f"run {cap['run']} is at {head[:7]}, neither {commit[:7]} nor an ancestor of it"
    differ = [label(a) for a in claim.get("artifacts", [])
              if artifact_hash(a, head) != (a["sha256"] if "sha256" in a else artifact_hash(a, commit))]
    if differ:
        return (f"run {cap['run']} is at {head[:7]}, an ancestor of {commit[:7]} where "
                f"{', '.join(differ)} {'differs' if len(differ) == 1 else 'differ'} from the pin")
    return None


def mutants_scope(cap, run):
    """What the run tested, read from its event; None when the event gives
    no scope this checker knows."""
    if cap["job"] == "hand-mutants":
        return f"every hand mutant in {MUTANTS_JOBS['hand-mutants']}"
    event = run.get("event")
    if event == "pull_request":
        branch = f" (branch {run['head_branch']})" if run.get("head_branch") else ""
        return f"only the lines its pull request changed{branch}, not the whole workspace"
    if event == "workflow_dispatch":
        return "the whole workspace"
    return None


def mutants_tested(cap, run, claim, info):
    """None when the shards' reports show a mutant tested in the claim's
    files and none missed or timed out there, else why not. The counts, per
    file of the claim with any, go into info."""
    files = {a["path"]: {k: 0 for k in TESTED.values()} for a in claim.get("artifacts", [])}
    for k in range(SHARDS):
        name = shard_name(k)
        data, why = run_artifact(cap, run, name)
        if why:
            return why
        try:
            with zipfile.ZipFile(io.BytesIO(data)) as z:
                entry = z.getinfo(MUTANTS_FILE)
                if entry.file_size > REPORT_LIMIT:
                    raise ValueError("too large")
                report = json.loads(z.read(entry).decode("utf-8"))
            outcomes = report["outcomes"]
            if not isinstance(outcomes, list):
                raise ValueError("no outcomes")
        except (zipfile.BadZipFile, KeyError, TypeError, ValueError, UnicodeDecodeError):
            return f"run {cap['run']}: artifact {name} holds no {MUTANTS_FILE} that reads"
        for o in outcomes:
            scenario = o.get("scenario") if isinstance(o, dict) else None
            mutant = scenario.get("Mutant") if isinstance(scenario, dict) else None
            kind = TESTED.get(o.get("summary")) if isinstance(mutant, dict) else None
            if kind and mutant.get("file") in files:
                files[mutant["file"]][kind] += 1
    tally = {f: n for f, n in files.items() if any(n.values())}
    info["tally"] = "; ".join(f"{f}: " + ", ".join(f"{v} {k}" for k, v in n.items()) for f, n in sorted(tally.items()))
    bad = sum(n["missed"] + n["timed out"] for n in tally.values())
    if bad:
        return f"run {cap['run']}: the shards' reports show {bad} mutant(s) missed or timed out in the claim's files"
    if not tally:
        return f"run {cap['run']}: the shards' reports show no mutant tested in the claim's files"
    return None


def verify_mutants(cap, commit, fetch, claim, info):
    """None when GitHub's record shows the mutants workflow's job passed on
    the claim's content and, for the shards, that they tested a mutant in
    the claim's files; else why not. The run's scope goes into info."""
    job = cap["job"]
    if job not in MUTANTS_JOBS:
        return f"run {cap['run']}: job {job} is not one of {MUTANTS_WORKFLOW}'s, {' or '.join(MUTANTS_JOBS)}"
    if "test" in cap or "report" in cap:
        return f"run {cap['run']}: a capture of {MUTANTS_WORKFLOW} names no test or report"
    if MUTANTS_JOBS[job] not in {a.get("path") for a in claim.get("artifacts", [])}:
        return f"a claim that cites {job} must pin {MUTANTS_JOBS[job]} among its artifacts"
    try:
        run = fetch(str(cap["run"]))
    except (LookupError, OSError) as e:
        return f"run {cap['run']}: {e}"
    if not str(run.get("path", "")).startswith(MUTANTS_WORKFLOW):
        return f"run {cap['run']} is not the {MUTANTS_WORKFLOW} workflow"
    scope = mutants_scope(cap, run)
    if scope is None:
        return f"run {cap['run']}: its event, {run.get('event')}, gives no scope"
    info["scope"] = scope
    why = run_at(cap, run["head_sha"], commit, claim)
    if why:
        return why
    names = job_names(run["head_sha"], MUTANTS_WORKFLOW)
    if job not in names:
        return f"job {job} is not in {MUTANTS_WORKFLOW} at {str(run['head_sha'])[:7]}"
    if job == "mutants" and SHARD not in names[job]:
        return f"job mutants in {MUTANTS_WORKFLOW} at {str(run['head_sha'])[:7]} is not sharded by {SHARD}"
    wanted = [names[job].replace(SHARD, str(k)) for k in range(SHARDS)] if job == "mutants" else [names[job]]
    for name in wanted:
        found = [j for j in run["jobs"] if j["name"] == name]
        if len(found) != 1:
            return f"run {cap['run']} has no single job named {name!r}"
        if found[0]["conclusion"] != "success":
            return f"run {cap['run']}: job {name!r} concluded {found[0]['conclusion']}"
    if job == "mutants":
        return mutants_tested(cap, run, claim, info)
    return None


def scope_note(cid, cap, info):
    """The line printed beside a claim for one mutants capture."""
    text = f"{cid} mutants run {cap['run']}, job {cap['job']}: "
    text += f"scope {info['scope']}" if info.get("scope") else "scope not read"
    if info.get("tally"):
        text += f"; in the claim's files, {info['tally']}"
    return Scope(text)


def captured_claims(record, fetch):
    """The claims whose every capture GitHub's record confirms, notes, and
    the number of claims with a capture GitHub's record refuses. A capture
    whose report has expired is not verified, which is no refusal. Each
    mutants capture adds a Scope note saying what its run covered."""
    ok, notes, refused = set(), [], 0
    commit = record.get("commit")
    for c in record["claim"]:
        caps = c.get("captured", [])
        if not caps:
            continue
        mutants = [cap for cap in caps if cap.get("workflow") == "mutants"]
        if fetch is None:
            notes.append(f"{c['id']} capture not verified (offline)")
            notes += [Scope(scope_note(c["id"], cap, {}) + " (offline)") for cap in mutants]
            continue
        infos = [{} for _ in caps]
        why = [w for w in (verify_capture(cap, commit, fetch, c, i) for cap, i in zip(caps, infos)) if w]
        hard = [w for w in why if not isinstance(w, Unverified)]
        if hard:
            notes.append(f"{c['id']} capture refused: {'; '.join(hard)}")
            refused += 1
        elif why:
            notes.append(f"{c['id']} capture not verified: {'; '.join(why)}")
        else:
            ok.add(c["id"])
        notes += [scope_note(c["id"], cap, i) for cap, i in zip(caps, infos) if cap.get("workflow") == "mutants"]
    return ok, notes, refused


# ---- the walk -----------------------------------------------------------------

def record_facts(record, rev=None, captured=frozenset()):
    """Checked facts plain code reads from a record, at a commit or in the
    working tree, and the artifacts that differ from their pins."""
    facts, differ = [], {}
    for c in record["claim"]:
        cid, arts = c["id"], c.get("artifacts", [])
        if arts and all("sha256" in a for a in arts):
            facts.append(("artifacts_pinned", cid))
            now = [(a, artifact_hash(a, rev)) for a in arts]
            missing = [a for a, h in now if h is None]
            changed = [a for a, h in now if h is not None and h != a["sha256"]]
            if missing:
                facts.append(("artifact_missing", cid))
            if changed:
                facts.append(("artifact_changed", cid))
            if not missing and not changed:
                facts.append(("artifacts_match", cid))
                if cid in captured:
                    facts.append(("check_captured", cid))
            differ[cid] = [a["path"] + (f" \u00a7 {a['section']}" if a.get("section") else "")
                           for a in missing + changed]
        if c.get("disputed"):
            facts.append(("claim_disputed", cid))
        # Local checks are inferred: a model can run and report them.
    return facts, differ


def record_rules(task, claims):
    ids = ", ".join(f'"{c}"' for c in claims)
    lines = [f'id = "pneuma-rules-ticket-{short(task)[:40]}/0"', 'engine = "pneuma-reason/0"', "",
             "[limits]", "max_facts = 512", "max_candidates = 512", "max_held = 512", "",
             "[enums]", f"claim = [{ids}]"]
    for p in CHECKED:
        lines += ["", "[[predicate]]", f'name = "{p}"', 'args = ["enum:claim"]', 'origin = "checked"']
    for p in ("plan_ready", "upstream_blocked"):
        lines += ["", "[[predicate]]", f'name = "{p}"', "args = []", 'origin = "checked"']
    for p in ("warranted", "established"):
        lines += ["", "[[predicate]]", f'name = "{p}"', 'args = ["enum:claim"]', 'origin = "derived"']
    lines += ["", "[[rule]]", 'id = "warranted"', 'kind = "default"', 'head = ["warranted", "?c"]',
              'body = [["artifacts_pinned", "?c"], ["plan_ready"]]',
              "", "[[rule]]", 'id = "established"', 'kind = "fixed"', 'head = ["established", "?c"]',
              'body = [["artifacts_match", "?c"], ["check_captured", "?c"], ["plan_ready"]]']
    for oid, body in (("artifact-changed", '[["artifact_changed", "?c"]]'),
                      ("artifact-missing", '[["artifact_missing", "?c"]]'),
                      ("claim-disputed", '[["claim_disputed", "?c"]]'),
                      ("upstream-blocked", '[["upstream_blocked"]]')):
        lines += ["", "[[overturn]]", f'id = "{oid}"', 'targets = ["warranted"]', f"body = {body}"]
    return "\n".join(lines) + "\n"


def walk_ticket(task, record, plan_held, rev=None, captured=frozenset(), sink=None):
    """Each claim's status and the ticket's, derived by pneuma's engine."""
    claims = [c["id"] for c in record["claim"]]
    facts, differ = record_facts(record, rev, captured)
    if f"ready-{task}" in plan_held or f"completed-{task}" in plan_held:
        facts.append(("plan_ready",))
    if f"upstream-blocked-{task}" in plan_held:
        facts.append(("upstream_blocked",))
    rs = reason.parse_toml(record_rules(task, claims))
    lints = reason.check(rs)
    if lints:
        raise Untranslatable(f"record rules lint {lints}")
    run = reason.run(reason.compile_set(rs), facts)
    held = set(run.held())
    fates = {}
    for st in run.trace:
        for cand in st["candidates"]:
            if cand["rule"] == "warranted" and cand["fate"] != "held":
                fates[cand["head"][1]] = cand.get("overturned_by", [cand["fate"]])
    status = {}
    for c in claims:
        if ("established", c) in held:
            status[c] = ("strictly-established", [])
        elif ("warranted", c) in held:
            status[c] = ("defeasibly-warranted", [])
        elif c in fates:
            status[c] = ("defeated", fates[c] + differ.get(c, []))
        else:
            status[c] = ("unknown", [])
    stated = stated_overturns(status, run, facts, differ, record["claim"])
    status = {c: (s, w, stated[c]) for c, (s, w) in status.items()}
    if sink is not None:
        sink.append({"name": f"record-{task}", "rules": record_rules(task, claims),
                     "facts": [list(f) for f in sorted(facts)], "held": [list(a) for a in run.held()],
                     "stated": {c: text for c, (_, _, text) in status.items()}})
    overall = min((s for s, _, _ in status.values()), key=STATUS_ORDER.index)
    return overall, status


def stated_overturns(status, run, facts, differ, claims):
    """For each claim, a sentence saying what would change its status.

    Every condition named is read from the record's rule set: the body of
    the default rule that warrants a claim, the body of the fixed rule that
    establishes it, and the overturn conditions that target the default
    rule. A new body atom or overturn condition in record_rules() shows here
    without a code change. Plain code adds only the detail of which
    artifacts are unpinned.
    """
    facts_set = set(facts)
    rules = run.compiled.rules.values()
    warrant = next(r for r in rules if r.kind == "default" and r.head[0] == "warranted")
    establish = next(r for r in rules if r.kind == "fixed" and r.head[0] == "established")
    overturns = sorted(run.compiled.overturns_for.get(warrant.id, []), key=lambda o: o.id)
    bodies = {o.id: o.body for o in overturns}
    defeat = ", ".join(o.id for o in overturns) or "nothing"
    artifacts_of = {c["id"]: c.get("artifacts", []) for c in claims}

    def ground(atom, cid):
        return tuple(cid if a == "?c" else a for a in atom)

    def name(atom, cid):
        pred = atom[0]
        if pred == "artifacts_pinned":
            unpinned = [a["path"] + (f" \u00a7 {a['section']}" if a.get("section") else "")
                        for a in artifacts_of[cid] if "sha256" not in a]
            if unpinned:
                return f"{pred} ({', '.join(unpinned)})"
        return pred

    def missing(rule, cid):
        return [name(atom, cid) for atom in rule.body if ground(atom, cid) not in facts_set]

    def joined(names):
        return names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]

    out = {}
    for cid, (state, why, *_) in status.items():
        if state == "unknown":
            gaps = missing(warrant, cid)
            out[cid] = (f"would become warranted if {joined(gaps)} {'holds' if len(gaps) == 1 else 'hold'}"
                        if gaps else "no condition of the warranting rule is missing")
        elif state == "defeasibly-warranted":
            gaps = missing(establish, cid)
            up = (f"would become strictly-established if {joined(gaps)} {'holds' if len(gaps) == 1 else 'hold'}"
                  if gaps else "the establishing rule's body holds")
            out[cid] = f"{up}; would be defeated by {defeat}"
        elif state == "defeated":
            parts = []
            for oid in (w for w in why if w in bodies):
                cond = f"{oid} holds"
                if differ.get(cid):
                    cond += f" for {', '.join(differ[cid])}"
                lift = " and ".join(f"not {name(atom, cid)}" for atom in bodies[oid])
                parts.append(f"{cond}; lifts if {lift}")
            out[cid] = "; ".join(parts) if parts else "no overturn condition applies"
        else:
            out[cid] = ("would reopen if any of " + ", ".join(a[0] for a in establish.body)
                        + " stops holding")
    return out


def describe(status):
    def one(c):
        s, w, stated = status[c]
        base = f"{c} {s}" + (f" by {', '.join(w)}" if w else "")
        if stated:
            base += f"; {stated}"
        return base
    return "; ".join(one(c) for c in status)


# A ticket's grade (development/INITIATION.md, "Aim for the full score"):
# design 5's bands and lowest-level rule, from tools/ref/grades.py, over items
# counted from the record, git, the plans and GitHub's record. Each kind of
# item below has a removal test; a grade is a notice and never a gate.
ITEM_KINDS = (
    ("intact", "valid"), ("intact", "plan-match"), ("intact", "pinned"),
    ("intact", "pins-match"), ("intact", "commit"), ("intact", "result"),
    ("linked", "contract-rule"), ("linked", "rule-section"), ("linked", "plan-dependency"),
    ("linked", "decision"), ("linked", "later-ticket"),
    ("constraint", "ci-job"),
    ("adaptation", "merged"), ("adaptation", "completed"), ("adaptation", "handoff"),
    ("adaptation", "built-on"),
)
RAISE = {
    "intact": "pin every artifact, name the commit, keep the pins true and name the commit and run in the Result",
    "linked": "name claims for the epic's contract rules, pin the design or contract sections that state them, and cite the decisions",
    "constraint": "cite the CI jobs that check each claim",
    "adaptation": "merge it, complete the task, and let the handoff and later tickets take it up",
}


def grade_items(inputs, without=None):
    """The items of each factor, from gathered inputs. without: one kind of
    ITEM_KINDS, the removal seam. A pin that does not match sets intact to
    nothing, as a failed hash check does for a record (design 5)."""
    if without is not None and without not in ITEM_KINDS:
        raise ValueError(f"{without!r} is not an item kind")
    items = {"intact": [], "linked": [], "constraint": [], "adaptation": []}

    def add(factor, kind, things):
        if (factor, kind) != without:
            items[factor] += [(kind, x) for x in things]

    add("intact", "valid", [True] if inputs["valid"] else [])
    add("intact", "plan-match", [True] if inputs["plan_match"] else [])
    add("intact", "pinned", [True] if inputs["pinned"] else [])
    add("intact", "pins-match", [True] if inputs["pinned"] and not inputs["mismatch"] else [])
    add("intact", "commit", [True] if inputs["commit"] else [])
    add("intact", "result", [True] if inputs["result_names_run"] else [])
    if inputs["mismatch"] and ("intact", "pins-match") != without:
        items["intact"] = []
    add("linked", "contract-rule", inputs["rule_claims"])
    add("linked", "rule-section", inputs["rule_sections"])
    add("linked", "plan-dependency", inputs["dependencies"])
    add("linked", "decision", [True] if inputs["cites_decisions"] else [])
    add("linked", "later-ticket", inputs["later_tickets"])
    add("constraint", "ci-job", inputs["ci_jobs"])
    add("adaptation", "merged", [True] if inputs["merged"] else [])
    add("adaptation", "completed", [True] if inputs["completed"] else [])
    add("adaptation", "handoff", [True] if inputs["handoff"] else [])
    add("adaptation", "built-on", inputs["built_on"])
    return items


def ticket_grade(items, disputed):
    """Counts, levels, grade and score with the reference grade functions. A
    disputed claim marks a thin ticket disputed, as a standing contradiction
    marks a thin record; its claim is defeated whatever the grade."""
    counts = {k: len(v) for k, v in items.items()}
    lv = grades.levels(counts)
    counted = grades.counted_grade(lv)
    final = grades.final_grade(counted, {"cap": False, "demoted": False,
                                         "disputed": bool(disputed) and counted == "thin"})
    lowest = min(range(3), key=lambda i: lv[i])
    factor = grades.FACTORS[lowest]
    if factor == "constraint_and_adaptation":
        factor = "constraint" if counts["constraint"] <= counts["adaptation"] else "adaptation"
    return {"counts": counts, "levels": list(lv), "grade": final["grade"],
            "score": grades.score(lv), "full": lv == (3, 3, 3), "lowest": factor}


def describe_grade(g):
    c = g["counts"]
    head = "full score" if g["full"] else f"lowest {g['lowest']}: {RAISE[g['lowest']]}"
    return (f"grade: {g['grade']} (intact {c['intact']}, linked {c['linked']}, constraint {c['constraint']}, "
            f"adaptation {c['adaptation']}; levels {'/'.join(map(str, g['levels']))}; score {g['score']}); {head}")


def section_text(text, heading):
    data = section_of(text.encode("utf-8"), heading)
    return data.decode("utf-8") if data else ""


def on_main(commit):
    for ref in ("origin/main", "main"):
        out = subprocess.run(["git", "-C", str(ROOT), "merge-base", "--is-ancestor", commit, ref],
                             capture_output=True)
        if out.returncode in (0, 1) and git("rev-parse", "--verify", "--quiet", ref) is not None:
            return out.returncode == 0
    return False


def handoff_asserted(context, plans):
    pattern = re.compile(r"\(given " + re.escape(context) + r"-handoff-accepted\)")
    for spl in plans.glob("*/*.spl"):
        text = "\n".join(l for l in spl.read_text(encoding="utf-8").splitlines()
                         if not l.lstrip().startswith(";"))
        if pattern.search(text):
            return True
    return False


def grade_inputs(plan, task, ticket, record, status, hence_held, meta, commit):
    """What the grade counts, read from the record, git, the plans and the
    claims' derived statuses as of the record's commit."""
    directory = Path(plan).resolve().parent
    context_match = re.match(r"((?:epic|spike)-(\d+))-", directory.name)
    context, number = context_match.groups() if context_match else ("", "")
    plans = directory.parent
    text = ticket.read_text(encoding="utf-8")
    _, differ = record_facts(record, commit)
    claims = record["claim"]
    arts = [a for c in claims for a in c.get("artifacts", [])]
    _, rules, _ = read(plan)
    ready = next((r for r in rules if r["head"] == f"ready-{task}"), {"body": []})
    dependents = sorted({r["head"][len("ready-"):] for r in rules
                         if r["head"].startswith("ready-") and f"completed-{task}" in r["body"]})
    later = set()
    for d in dependents:
        f = ticket_file(plan, meta.get(f"task-{d}"))
        if f is not None:
            later.add(f.resolve())
    for other in plans.glob("*/tickets/*.md"):
        if other.resolve() != ticket.resolve() and ticket.name in other.read_text(encoding="utf-8"):
            later.add(other.resolve())
    result = section_text(text, "Result")
    runs = {str(cap["run"]) for c in claims for cap in c.get("captured", [])}
    return {
        "valid": True,
        "plan_match": bool(context) and record.get("context") == context and bool(record.get("goal")),
        "pinned": all(c.get("artifacts") for c in claims) and all("sha256" in a for a in arts),
        "mismatch": any(differ.get(c["id"]) for c in claims),
        "commit": bool(commit),
        "result_names_run": bool(commit) and commit[:7] in result and any(r in result for r in runs),
        "rule_claims": [c["id"] for c in claims if c["id"].startswith(f"rule-{number}-")],
        "rule_sections": sorted({(a["path"], a["section"]) for a in arts if a.get("section")
                                 and (a["path"] == "docs/design.md" or a["path"].startswith("docs/contracts/"))}),
        "dependencies": [b for b in ready["body"] if b.startswith("completed-") or b.endswith("-handoff-accepted")],
        "cites_decisions": "decisions.md" in text,
        "later_tickets": sorted(str(f) for f in later),
        "ci_jobs": sorted({(c["id"], cap["job"]) for c in claims if status[c["id"]][0] == "strictly-established"
                           for cap in c.get("captured", [])}),
        "merged": bool(commit) and on_main(commit),
        "completed": f"completed-{task}" in hence_held,
        "handoff": bool(context) and handoff_asserted(context, plans),
        "built_on": [d for d in dependents if f"completed-{d}" in hence_held],
    }


def check_records(plan, plan_held, hence_held, meta, strict, fetch=None, sink=None, grade_sink=None):
    """Lines to print and the number of problems, for every task with a record.

    A record with a commit is a snapshot: its as-of status is read at that
    commit and compared with the plan. Its status now, in the working tree, is
    a notice when it differs, never a failure; the snapshot keeps its statuses."""
    out, bad = [], 0
    tasks = sorted(k[len("task-"):] for k in meta if k.startswith("task-"))
    for task in tasks:
        ticket = ticket_file(plan, meta.get(f"task-{task}"))
        if ticket is None:
            continue
        found = blocks(ticket.read_text(encoding="utf-8"))
        if not found:
            continue
        rel = ticket.resolve().relative_to(ROOT)
        if len(found) > 1:
            out.append(f"error: {rel}: more than one record block")
            bad += 1
            continue
        try:
            record = tomllib.loads(found[0][2])
        except tomllib.TOMLDecodeError as e:
            out.append(f"error: {rel}: {e}")
            bad += 1
            continue
        errs = validate(record, task)
        commit = record.get("commit")
        if not errs and commit and git("cat-file", "-e", f"{commit}^{{commit}}") is None:
            errs = [f"commit {commit[:7]} is not in this repository"]
        if errs:
            out += [f"error: {rel}: {e}" for e in errs]
            bad += 1
            continue
        captured, notes, refused = captured_claims(record, fetch)
        bad += refused if strict else 0
        overall, status = walk_ticket(task, record, plan_held, commit, captured, sink)
        at = f"as of {commit[:7]} " if commit else ""
        done = f"completed-{task}" in hence_held
        holds = overall in ("strictly-established", "defeasibly-warranted")
        if done == holds:
            out.append(f"record: {rel}: {at}{overall} ({describe(status)})")
        else:
            verdict = "revisit" if done else "unrecorded"
            out.append(f"{verdict}: {rel}: plan says {'completed' if done else 'not completed'}, "
                       f"record is {at}{overall} ({describe(status)})")
            bad += 1 if strict else 0
        for n in notes:
            out.append(f"  {'scope' if isinstance(n, Scope) else 'note'}: {n}")
        inputs = grade_inputs(plan, task, ticket, record, status, hence_held, meta, commit)
        g = ticket_grade(grade_items(inputs), any(c.get("disputed") for c in record["claim"]))
        out.append("  " + describe_grade(g))
        if grade_sink is not None:
            grade_sink.append({"ticket": str(rel), **g})
        if commit:
            now, now_status = walk_ticket(task, record, plan_held, None, captured)
            moved = {c: v for c, v in now_status.items() if v != status[c]}
            if moved:
                out.append(f"  changed since {commit[:7]}: now {now} ({describe(moved)})")
    return out, bad


ART = re.compile(r'\{ path = "([^"]+)"(?:, section = "([^"]+)")?(?:, sha256 = "[0-9a-f]*")? \}')


def pin(paths, at=None):
    """Record each artifact's hash, from the working tree or from a commit,
    in each ticket's record block; with a commit, write it into the record."""
    commit = None
    if at:
        commit = (git("rev-parse", "--verify", f"{at}^{{commit}}") or b"").decode().strip()
        if not SHA1.fullmatch(commit):
            print(f"error: {at} is not a commit")
            return 1
    for path in paths:
        p = Path(path)
        text = p.read_text(encoding="utf-8")
        found = blocks(text)
        if len(found) != 1:
            print(f"error: {path}: expected one record block")
            return 1
        start, end, body = found[0]
        missing = []

        def fill(m):
            art = {"path": m.group(1), "section": m.group(2)}
            h = artifact_hash(art, commit)
            if h is None:
                missing.append(m.group(1) + (f" \u00a7 {m.group(2)}" if m.group(2) else ""))
                return m.group(0)
            sec = f', section = "{m.group(2)}"' if m.group(2) else ""
            return f'{{ path = "{m.group(1)}"{sec}, sha256 = "{h}" }}'

        new = ART.sub(fill, body)
        if missing:
            print(f"error: {path}: no such artifact at {at or 'the working tree'}: {', '.join(missing)}")
            return 1
        if commit:
            if re.search(r'^commit = "[0-9a-f]*"$', new, re.M):
                new = re.sub(r'^commit = "[0-9a-f]*"$', f'commit = "{commit}"', new, flags=re.M)
            else:
                new = re.sub(r"^(path = \[)", f'commit = "{commit}"\n\\1', new, count=1, flags=re.M)
        p.write_text(text[:start] + new + text[end:], encoding="utf-8")
        print(f"pinned: {path}" + (f" at {commit[:7]}" if commit else ""))
    return 0


def pneuma_conclusions(path, sink=None):
    facts, rules, prefers = read(path)
    name = re.sub(r"[^a-z0-9]+", "-", Path(path).stem.lower()).strip("-")
    text, clash = rule_set(name, facts, rules, prefers)
    rs = reason.parse_toml(text)
    lints = reason.check(rs)
    if lints:
        raise Untranslatable(f"{path}: lints {lints}")
    cs = reason.compile_set(rs)
    given = [(f,) for f in sorted(facts - clash)]
    run = reason.run(cs, given)
    if sink is not None:
        sink.append({"name": name, "rules": text, "facts": [list(f) for f in given],
                     "held": [list(a) for a in run.held()]})
    return {f for (f,) in given} | {a[0] for a in run.held()} | clash, read.meta


def hence_conclusions(path, hence):
    out = subprocess.run([hence, "query", "trace", str(path), "--no-color", "-q"],
                         capture_output=True, text=True, check=True).stdout
    part = out.split("\nConclusions:", 1)[1]
    return {m.group(1) for m in re.finditer(r"^\s*\+d (?!~)(\S+)$", part, re.M)}


def main(argv):
    global ROOT
    hence = os.path.expanduser("~/.local/bin/hence")
    use_hence = True
    strict = offline = False
    at = pin_paths = emit = None
    explicit_root = False
    paths = []
    it = iter(argv)
    for a in it:
        if a == "--root":
            ROOT = Path(next(it)).resolve()
            explicit_root = True
        elif a == "--hence":
            hence = next(it)
        elif a == "--no-hence":
            use_hence = False
        elif a == "--strict":
            strict = True
        elif a == "--offline":
            offline = True
        elif a == "--emit":
            emit = Path(next(it))
        elif a == "--at":
            at = next(it)
        elif a == "--pin":
            pin_paths = list(it)
        else:
            paths.append(a)
    if explicit_root:
        for path in pin_paths if pin_paths is not None else paths:
            if not Path(path).resolve().is_relative_to(ROOT):
                print(f"error: {path} is outside --root {ROOT}")
                return 1
    if pin_paths is not None:
        return pin(pin_paths, at)
    fetch = None if offline else github_fetch()
    bad = 0
    for path in paths:
        sink = [] if emit is not None else None
        try:
            mine, meta = pneuma_conclusions(path, sink)
        except (Untranslatable, reason.LoadError, reason.FactError, reason.RunError) as e:
            print(f"error: {path}: {e}")
            bad += 1
            continue
        theirs = hence_conclusions(path, hence) if use_hence else mine
        if not use_hence:
            print(f"ran: {path}: {len(mine)} literals hold")
        elif mine == theirs:
            print(f"agree: {path}: {len(mine)} literals")
        else:
            bad += 1
            print(f"differ: {path}: only pneuma {sorted(mine - theirs)}; only Hence {sorted(theirs - mine)}")
        graded = [] if emit is not None else None
        lines, n = check_records(path, mine, theirs, meta, strict, fetch, sink, graded)
        bad += n
        if sink:
            emit.mkdir(parents=True, exist_ok=True)
            out = emit / (Path(path).stem + ".json")
            out.write_text(json.dumps({"plan": str(path), "sets": sink, "grades": graded}, indent=1) + "\n")
        for line in lines:
            print("  " + line)
    print(f"{len(paths)} plan(s), {bad} problem(s)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
