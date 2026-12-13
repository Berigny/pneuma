"""Subject walk passes, derived from a rule run (docs/contracts/subject-walk.md,
section 2).

A pass map is the app's own data beside a rule set. For each pass of the
walk, 0 to 1, 2 to 3, 4 to 5 and 6 to 7, it names the rules and overturn
conditions that serve the pass and the predicates the pass may read that are
neither checked facts nor its own conclusions: an earlier pass's
conclusions, and inferred facts such as the harness's proposal. The map is
not rule text, so the rule set's id and hash do not depend on it.

    load_text(text)                  a PassMap, or MapError with every problem
    check(compiled, pass_map)        every finding, as {"code", "pass", "part",
                                     "predicate"}, the last three when they apply
    derive(run, pass_map, i, subject, context, reports=())
                                     the record of pass i: its O and its X
    walk(run, pass_map, subject, context, goal, reports=None)
                                     the steps of the goal's path and the
                                     record of each pass on it

O (constraint) records what the pass requires: the checked premises present,
the fixed-rule conclusions held, and each gap, named by "why not" as the
missing body atoms of a rule of the pass, with room for the admitted reports
of outside tools. X (adaptation) records each default rule of the pass that
has a candidate, with its fate, the overturn condition or outranking rule
involved and the resulting status, or no-applicable-adaptation. A gap leaves
its claim open; the walk still derives every later pass on its path.

Every record is a view of the run, the map and the facts, so the same three
give the same records.
"""

import hashlib
import tomllib
from dataclasses import dataclass

from . import reason, subject


FOUNDATIONAL = ("0", "O", "X", "1", "2", "O", "X", "3")
TRANSFORMATIVE = ("4", "O", "X", "5", "6", "O", "X", "7")
PASSES = (("0", "1"), ("2", "3"), ("4", "5"), ("6", "7"))
GOALS = {"describe": 2, "transition": 4}  # the goal, and how many passes its path has
NO_ADAPTATION = "no-applicable-adaptation"

CODES = (
    "wrong-set",         # the map names another rule set than the run's
    "unknown-part",      # the map names a rule or overturn condition the set does not have
    "unmapped-part",     # a rule or overturn condition of the set is in no pass
    "mapped-twice",      # a rule or overturn condition is in two passes
    "overturn-apart",    # an overturn condition is in another pass than a rule it targets
    "head-not-subject",  # a rule's head is not about the walk's subject alone
    "split-predicate",   # a predicate is concluded in two passes
    "bad-read",          # a declared read is neither an inferred fact nor an earlier pass's conclusion
    "undeclared-read",   # a part reads an inferred fact or an earlier pass's conclusion its pass does not declare
    "later-read",        # a part reads a later pass's conclusion
)

PASS_MEMBERS = ("from", "to", "rules", "overturns", "reads")
FATE_MEMBERS = ("overturned_by", "blocked_by", "outranked_by", "against")


class MapError(ValueError):
    """A pass map that cannot be read: every problem, as a line of text."""

    def __init__(self, problems):
        super().__init__("; ".join(problems))
        self.problems = problems


@dataclass(frozen=True)
class Pass:
    start: str
    end: str
    rules: tuple
    overturns: tuple
    reads: tuple

    @property
    def name(self):
        return f"{self.start}-{self.end}"


@dataclass(frozen=True)
class PassMap:
    set: str
    passes: tuple
    sha256: str


def _names(value, where, problems):
    if not isinstance(value, list) or not all(isinstance(x, str) and x for x in value):
        problems.append(f"{where} is not a list of names")
        return ()
    if len(set(value)) != len(value):
        problems.append(f"{where} names one item twice")
    return tuple(value)


def load_text(text):
    """Read a pass map from TOML text. Raises MapError with every problem."""
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as err:
        raise MapError([f"not TOML: {err}"]) from None
    problems = []
    for key in sorted(set(data) - {"set", "pass"}):
        problems.append(f"unknown member {key}")
    if not isinstance(data.get("set"), str):
        problems.append("set is not a rule set id")
    entries = data.get("pass")
    passes = []
    if not isinstance(entries, list) or not all(isinstance(e, dict) for e in entries):
        problems.append("pass is not a list of tables")
        entries = []
    for n, entry in enumerate(entries, 1):
        where = f"pass {n}"
        for key in sorted(set(entry) - set(PASS_MEMBERS)):
            problems.append(f"{where}: unknown member {key}")
        for key in PASS_MEMBERS:
            if key not in entry:
                problems.append(f"{where}: missing member {key}")
        if any(key not in entry for key in PASS_MEMBERS):
            continue
        start, end = entry["from"], entry["to"]
        lists = [_names(entry[k], f"{where}: {k}", problems) for k in ("rules", "overturns", "reads")]
        passes.append(Pass(start, end, *lists))
    if not problems and tuple((p.start, p.end) for p in passes) != PASSES:
        problems.append("the passes are 0-1, 2-3, 4-5 and 6-7, each once and in that order")
    if problems:
        raise MapError(problems)
    return PassMap(data["set"], tuple(passes), hashlib.sha256(text.encode("utf-8")).hexdigest())


def _reads(atom, cs):
    """The predicates a body atom reads: none for a comparison, the
    conflict's predicates for an undecided built-in."""
    name = atom[0]
    if name in reason.COMPARISONS:
        return ()
    if name.startswith(reason.UNDECIDED):
        conflict = next((c for c in cs.conflicts if c.id == name[len(reason.UNDECIDED):]), None)
        return conflict.predicates() if conflict is not None else ()
    return (name,)


def check(cs, pm):
    """Every finding of the pass map against a compiled set, sorted by the
    code's place in CODES, then by pass, part and predicate. An empty list
    means a rule reads only checked facts, its own pass's conclusions and
    what its pass declares from earlier passes."""
    found = set()

    def add(code, pass_="", part="", predicate=""):
        found.add((CODES.index(code), pass_, part, predicate))

    if pm.set != cs.id:
        add("wrong-set")
    rules = {r.id: r for r in cs.rs.rules}
    overturns = {o.id: o for o in cs.rs.overturns}
    where = {}
    for i, p in enumerate(pm.passes):
        for kind, ids, known in (("rule", p.rules, rules), ("overturn", p.overturns, overturns)):
            for part in ids:
                if part not in known:
                    add("unknown-part", p.name, part)
                elif (kind, part) in where:
                    add("mapped-twice", p.name, part)
                else:
                    where[(kind, part)] = i
    for kind, known in (("rule", rules), ("overturn", overturns)):
        for part in sorted(known):
            if (kind, part) not in where:
                add("unmapped-part", "", part)

    concluded = {}
    for (kind, part), i in where.items():
        if kind == "rule":
            concluded.setdefault(rules[part].head[0], set()).add(i)
    for name, passes in concluded.items():
        for i in sorted(passes)[1:]:
            add("split-predicate", pm.passes[i].name, "", name)

    for i, p in enumerate(pm.passes):
        for name in p.reads:
            pred = cs.preds.get(name)
            earlier = name in concluded and all(j < i for j in concluded[name])
            if pred is None or not (pred.origin == "inferred" or (pred.origin == "derived" and earlier)):
                add("bad-read", p.name, "", name)
        parts = [(r, rules[r].body) for r in p.rules if where.get(("rule", r)) == i]
        parts += [(o, overturns[o].body) for o in p.overturns if where.get(("overturn", o)) == i]
        for r in p.rules:
            if where.get(("rule", r)) != i:
                continue
            head = rules[r].head
            if len(head) < 2 or not reason.is_var(head[1]) or any(reason.is_var(a) for a in head[2:]):
                add("head-not-subject", p.name, r)
        for o in p.overturns:
            if where.get(("overturn", o)) == i and any(where.get(("rule", t)) != i for t in overturns[o].targets):
                add("overturn-apart", p.name, o)
        for part, body in parts:
            for atom in body:
                for name in _reads(atom, cs):
                    origin = cs.preds[name].origin
                    if origin == "checked":
                        continue
                    passes = concluded.get(name, set())
                    if origin == "derived" and (not passes or i in passes):
                        continue
                    if any(j > i for j in passes):
                        add("later-read", p.name, part, name)
                    elif name not in p.reads:
                        add("undeclared-read", p.name, part, name)

    out = []
    for code, pass_, part, predicate in sorted(found):
        finding = {"code": CODES[code]}
        if pass_:
            finding["pass"] = pass_
        if part:
            finding["part"] = part
        if predicate:
            finding["predicate"] = predicate
        out.append(finding)
    return out


def _ground(head, subject_key):
    """A head about the walk's subject: its first argument bound to it."""
    return (head[0], subject_key) + tuple(head[2:])


def _fits(pattern, fact, binding):
    """Whether a ground fact matches a body atom under a binding."""
    if len(pattern) != len(fact) or pattern[0] != fact[0]:
        return False
    b = dict(binding)
    for p, v in zip(pattern[1:], fact[1:]):
        if reason.is_var(p):
            if b.setdefault(p, v) != v:
                return False
        elif p != v:
            return False
    return True


def _candidates(run_, rule, head):
    stage = run_.compiled.stage[rule.head[0]]
    return [c for c in run_.trace[stage - 1]["candidates"] if c["rule"] == rule.id and tuple(c["head"]) == head]


def derive(run_, pm, i, subject_key, context, reports=()):
    """The record of pass i: {"from", "to", "O", "X"}, from the run, the map
    and the facts the run read. reports: the admitted outside tools'
    reports whose facts reach this pass, each as its pinned record; none
    until they are admitted (ontology contract, section 4)."""
    cs = run_.compiled
    p = pm.passes[i]
    rules = [cs.rules[r] for r in sorted(p.rules)]
    overturns = {o.id: o for o in cs.rs.overturns}
    checked_facts = [a for a in run_.facts if cs.preds[a[0]].origin == "checked"]

    patterns = []
    for r in rules:
        patterns += [(atom, {r.head[1]: subject_key}) for atom in r.body]
    for o in sorted(p.overturns):
        for t in overturns[o].targets:
            patterns += [(atom, {cs.rules[t].head[1]: subject_key}) for atom in overturns[o].body]
    checked = sorted({f for f in checked_facts for atom, b in patterns if _fits(atom, f, b)})

    held, gaps, defaults = [], [], []
    for r in rules:
        head = _ground(r.head, subject_key)
        candidates = _candidates(run_, r, head)
        if r.kind == "fixed" and any(c["fate"] == "held" for c in candidates):
            held.append({"rule": r.id, "head": list(head)})
        refusal = reason.why_not(run_, r.id, head)
        if refusal["reason"] in ("missing", "no-joint-match"):
            gap = {"rule": r.id, "head": list(head), "reason": refusal["reason"]}
            if "missing" in refusal:
                gap["missing"] = refusal["missing"]
            gaps.append(gap)
        if r.kind != "default":
            continue
        claim = subject.Assertion(subject=subject_key, predicate=head[0], args=head[1:], context=context)
        status = subject.classify(run_, claim, rule_id=r.id)
        for c in candidates:
            entry = {"rule": r.id, "head": c["head"], "body": c["body"], "fate": c["fate"]}
            entry.update({k: c[k] for k in FATE_MEMBERS if k in c})
            entry["status"] = status
            defaults.append(entry)

    o_record = {
        "checked": [list(f) for f in checked],
        "held": held,
        "gaps": gaps,
        "reports": [dict(r) for r in reports],
    }
    x_record = {"defaults": defaults} if defaults else {"outcome": NO_ADAPTATION}
    return {"from": p.start, "to": p.end, "O": o_record, "X": x_record}


def walk(run_, pm, subject_key, context, goal, reports=None):
    """The steps of the goal's path and the record of every pass on it.
    A gap in one pass does not stop the walk. Raises ValueError for a goal
    that is not describe or transition, or a map the check refuses.
    reports: {pass name: [report]}, none by default."""
    if goal not in GOALS:
        raise ValueError(f"goal must be describe or transition, got {goal!r}")
    findings = check(run_.compiled, pm)
    if findings:
        raise ValueError(f"the pass map is refused: {findings}")
    reports = reports or {}
    steps = FOUNDATIONAL + TRANSFORMATIVE if goal == "transition" else FOUNDATIONAL
    records = [derive(run_, pm, i, subject_key, context, reports.get(pm.passes[i].name, ()))
               for i in range(GOALS[goal])]
    return {"steps": list(steps), "passes": records}
