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

Usage, from the repository root:
    python3 -I development/tools/plan_walk.py [--hence PATH] [--strict] FILE.spl...
    python3 -I development/tools/plan_walk.py --no-hence FILE.spl...   translate and run only
    python3 -I development/tools/plan_walk.py --pin TICKET.md...      record artifact hashes
Exit status 1 on any disagreement between the engines, a translation error or
a malformed record; with --strict, also on a ticket to revisit.
"""

import hashlib
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from ref import reason  # noqa: E402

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
CLAIM = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
CHECKED = ["artifacts_pinned", "artifacts_match", "artifact_changed", "artifact_missing",
           "check_captured", "claim_disputed"]
STATUS_ORDER = ["unknown", "defeated", "defeasibly-warranted", "strictly-established"]


def ticket_file(plan, description):
    m = re.match(r"(E\d+-T\d+)\b", description or "")
    if not m:
        return None
    found = sorted((Path(plan).parent / "tickets").glob(m.group(1) + "-*.md"))
    return found[0] if found else None


def blocks(text):
    return [(m.start(1), m.end(1), m.group(1)) for m in BLOCK.finditer(text)]


def sha256_file(path):
    return hashlib.sha256((ROOT / path).read_bytes()).hexdigest()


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
        for k in c.get("checks", []):
            if not isinstance(k, dict) or not isinstance(k.get("command"), str):
                errs.append(f"claim {cid}: a check needs a command")
            elif k.get("by") != "local":
                errs.append(f"claim {cid}: only local checks are read until CI capture is admitted")
    return errs


def record_facts(record):
    """Checked facts plain code reads from a record and the working tree."""
    facts = []
    for c in record["claim"]:
        cid, arts = c["id"], c.get("artifacts", [])
        pinned = arts and all("sha256" in a for a in arts)
        if pinned:
            facts.append(("artifacts_pinned", cid))
            missing = [a for a in arts if not (ROOT / a["path"]).is_file()]
            changed = [a for a in arts if a not in missing and sha256_file(a["path"]) != a["sha256"]]
            if missing:
                facts.append(("artifact_missing", cid))
            if changed:
                facts.append(("artifact_changed", cid))
            if not missing and not changed:
                facts.append(("artifacts_match", cid))
        if c.get("disputed"):
            facts.append(("claim_disputed", cid))
        # Local checks are inferred: a model can run and report them. No
        # check_captured fact is asserted until CI capture is admitted.
    return facts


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


def walk_ticket(task, record, plan_held):
    """Each claim's status and the ticket's, derived by pneuma's engine."""
    claims = [c["id"] for c in record["claim"]]
    facts = record_facts(record)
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
            status[c] = ("defeated", fates[c])
        else:
            status[c] = ("unknown", [])
    overall = min((s for s, _ in status.values()), key=STATUS_ORDER.index)
    return overall, status


def check_records(plan, plan_held, hence_held, meta, strict):
    """Lines to print and the number of problems, for every task with a record."""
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
        if errs:
            out += [f"error: {rel}: {e}" for e in errs]
            bad += 1
            continue
        overall, status = walk_ticket(task, record, plan_held)
        done = f"completed-{task}" in hence_held
        holds = overall in ("strictly-established", "defeasibly-warranted")
        detail = "; ".join(f"{c} {s}" + (f" by {', '.join(w)}" if w else "") for c, (s, w) in status.items())
        if done == holds:
            out.append(f"record: {rel}: {overall} ({detail})")
        else:
            verdict = "revisit" if done else "unrecorded"
            out.append(f"{verdict}: {rel}: plan says {'completed' if done else 'not completed'}, "
                       f"record is {overall} ({detail})")
            bad += 1 if strict else 0
    return out, bad


def pin(paths):
    """Record the current hash of every artifact in each ticket's record block."""
    for path in paths:
        p = Path(path)
        text = p.read_text(encoding="utf-8")
        found = blocks(text)
        if len(found) != 1:
            print(f"error: {path}: expected one record block")
            return 1
        start, end, body = found[0]

        def fill(m):
            art = m.group(1)
            return f'{{ path = "{art}", sha256 = "{sha256_file(art)}" }}'

        new = re.sub(r'\{ path = "([^"]+)"(?:, sha256 = "[0-9a-f]*")? \}', fill, body)
        p.write_text(text[:start] + new + text[end:], encoding="utf-8")
        print(f"pinned: {path}")
    return 0


def pneuma_conclusions(path):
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
    return {f for (f,) in given} | {a[0] for a in run.held()} | clash, read.meta


def hence_conclusions(path, hence):
    out = subprocess.run([hence, "query", "trace", str(path), "--no-color", "-q"],
                         capture_output=True, text=True, check=True).stdout
    part = out.split("\nConclusions:", 1)[1]
    return {m.group(1) for m in re.finditer(r"^\s*\+d (?!~)(\S+)$", part, re.M)}


def main(argv):
    hence = os.path.expanduser("~/.local/bin/hence")
    use_hence = True
    strict = False
    paths = []
    it = iter(argv)
    for a in it:
        if a == "--hence":
            hence = next(it)
        elif a == "--no-hence":
            use_hence = False
        elif a == "--strict":
            strict = True
        elif a == "--pin":
            return pin(list(it))
        else:
            paths.append(a)
    bad = 0
    for path in paths:
        try:
            mine, meta = pneuma_conclusions(path)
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
        lines, n = check_records(path, mine, theirs, meta, strict)
        bad += n
        for line in lines:
            print("  " + line)
    print(f"{len(paths)} plan(s), {bad} problem(s)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
