"""The first slice's decisions through the reference engine, in Python
(docs/contracts/decide.md).

Standard library only. This is the reference that spikes/vectors/decide/
comes from. It reads the shipped sets under rules/ with tools/ref/reason.py,
builds the facts each set reads from typed inputs, runs the set and reads
the decision from the run. pneuma-decide (foundation step F3.4) is the
second implementation; until it lands, pneuma-rules runs the facts these
builders write. Section numbers below are the contract's.

    load(name), compiled(name)    a shipped set, read and compiled (1.1)
    decided(cs, facts)            what a removal compares (1.3)
    repaired(rs, part)            a set less one part, made well-formed (1.3)
    removals(rs, cases)           the cases each part's removal changes (1.3)

The shared fact builders (section 2):

    BuildError, ERRORS            a batch the builders refuse, with every
                                  problem by code and JSON pointer
    later(items)                  every (earlier, later) pair, by seq
    stored_default(rs, parts, o)  a capture's default place, by the place
                                  set's type list

The place set (section 3):

    place_facts(batch)            the facts the place set reads
    place_decision(cs, batch, r)  the place, the "also" entries and each
                                  claim's state, read from a run
    decide_place(batch)           all three at once

Every check is explicit, never `assert`, so `python3 -O` keeps them.
"""

import re
from dataclasses import replace

from . import ROOT, place, reason

# The sets under rules/, in the order foundation 3.3 lists them.
SETS = ("place", "evidence", "standing", "recall", "links", "decay")

# The codes the builders refuse an input with (section 2.3), in the order
# of the contract's table and of BuildError::ALL in pneuma-decide.
ERRORS = ("bad-input", "repeated-id", "repeated-seq", "after-read", "unknown-record", "unknown-claim",
          "retraction-before-claim", "bad-also")

# A claim's state as of the run's seq (section 3.4), in the order of the
# contract's table. The place tool answers the first four (design 6).
STATES = ("in_force", "same_as_default", "outranked", "refused", "replaced", "retracted")

# The overturn conditions of the place set that refuse a claim or an act
# by a check; `retracted` and `replaced` name the person's later acts, and
# `same-as-default` a model's claim of the default address (section 3.4).
REFUSING = ("closed", "other-session")

SOURCES = ("person", "model")
RECORD = re.compile(r"sha256:[0-9a-f]{64}")
SESSION = re.compile(r"[0-9a-f]{32}")
DECIMAL = re.compile(r"0|[1-9][0-9]*")


class BuildError(ValueError):
    """A batch the builders refuse, whole: every problem, each (code, where)
    with where a JSON pointer into the batch, in reading order (section
    2.3)."""

    def __init__(self, problems):
        problems = [tuple(x) for x in problems]
        if not problems or any(code not in ERRORS for code, _ in problems):
            raise ValueError(f"{problems!r} are not build errors")
        super().__init__("; ".join(f"{code} at {where or '/'}" for code, where in problems))
        self.problems = problems

    def codes(self):
        return [code for code, _ in self.problems]

    def json(self):
        return [{"code": code, "where": where} for code, where in self.problems]


# ---------------------------------------------------------------------------
# 1. The sets and their runs


def load(name, root=ROOT):
    """A shipped set, rules/<name>.toml, parsed."""
    if name not in SETS:
        raise ValueError(f"{name!r} is not a shipped set")
    return reason.parse_toml((root / "rules" / f"{name}.toml").read_text(encoding="utf-8"))


def compiled(name, root=ROOT):
    return reason.compile_set(load(name, root))


def decided(cs, facts):
    """What a removal compares, as reason.md's X12 does: the held atoms and
    undecided records, or the error."""
    try:
        r = reason.run(cs, facts)
    except reason.RunError as err:
        return {"error": err.detail}
    return {"held": [list(a) for a in r.held()], "undecided": r.undecided()}


def repaired(rs, part):
    """The set without one part, compiled. A removal the checker refuses is
    made well-formed with the least change (reason.md, reading 62): a
    rule's removal keeps the outranking the set completed to among the rules
    left; a conflict whose rivals no outranking then decides may stay
    undecided; a derived predicate no rule concludes any longer is given; and
    a conflict naming such a predicate goes, since nothing it could block or
    outrank is left. Anything else is a ValueError."""
    less = reason.without(rs, part)
    if part.startswith("rule:"):
        left = {r.id for r in less.rules}
        declared = set(less.outranks)
        kept = sorted(p for p in reason.completion(rs.outranks)
                      if p[0] in left and p[1] in left and p not in declared)
        less = replace(less, outranks=less.outranks + tuple(kept))
    made_given = set()
    for _ in range(len(reason.parts(rs)) + 1):
        findings = reason.check(less)
        if not findings:
            return reason.compile_set(less)
        for f in findings:
            lint, subject = f["lint"], f["part"]
            kind, _, name = subject.partition(":")
            if lint == "unranked-conflict" and kind == "conflict":
                less = replace(less, conflicts=tuple(replace(c, may_be_undecided=True) if c.id == name else c
                                                     for c in less.conflicts))
            elif lint == "unknown-predicate":
                concluded = {r.head[0] for r in less.rules}
                preds = []
                for p in less.predicates:
                    if p.origin == "derived" and p.name not in concluded:
                        p = replace(p, origin="checked", counted=False)
                        made_given.add(p.name)
                    preds.append(p)
                less = replace(less, predicates=tuple(preds))
            elif lint == "conflict-across-stages" and kind == "conflict" and any(
                    c.id == name and set(c.predicates()) & made_given for c in less.conflicts):
                less = replace(less, conflicts=tuple(c for c in less.conflicts if c.id != name))
            else:
                raise ValueError(f"{part}: refused with {lint} on {subject}, which no repair answers")
    raise ValueError(f"{part}: no repair is well-formed")


def removals(rs, cases):
    """For each part of the set, in reason.parts order: the lints its plain
    removal gives, and the names of the cases, (name, facts), whose held
    atoms, undecided records or error the set without it changes, judged on
    the repair when the checker refuses the removal."""
    cs = reason.compile_set(rs)
    base = [decided(cs, facts) for _, facts in cases]
    out = []
    for part in reason.parts(rs):
        lints = sorted({f["lint"] for f in reason.check(reason.without(rs, part))},
                       key=reason.LINTS.index)
        less = repaired(rs, part)
        changes = [name for (name, facts), b in zip(cases, base) if decided(less, facts) != b]
        out.append({"part": part, "lints": lints, "changes": changes})
    return out


# ---------------------------------------------------------------------------
# 2. The shared fact builders


def pointer(*steps):
    """A JSON pointer (RFC 6901) to a member or entry of the batch."""
    return "".join("/" + str(step).replace("~", "~0").replace("/", "~1") for step in steps)


def _members(problems, value, required, optional, at):
    """Whether value is an object; each member it has that is neither
    required nor optional, then each required member it lacks, is a
    problem at that member."""
    if not isinstance(value, dict):
        problems.append(("bad-input", at))
        return False
    problems.extend(("bad-input", at + pointer(key)) for key in value if key not in required + optional)
    problems.extend(("bad-input", at + pointer(key)) for key in required if key not in value)
    return True


def _list(problems, value, at):
    if not isinstance(value, list):
        problems.append(("bad-input", at))
        return []
    return value


def _text(problems, value, pattern, at):
    if isinstance(value, str) and pattern.fullmatch(value):
        return value
    problems.append(("bad-input", at))
    return None


def record_id(problems, value, at):
    """A record id, sha256: and 64 lowercase hex, or None."""
    return _text(problems, value, RECORD, at)


def session_key(problems, value, at):
    """A session key, 32 lowercase hex (profile.md, section 2.2), or None."""
    return _text(problems, value, SESSION, at)


def seq_of(problems, value, at):
    """A seq, a decimal string without a leading zero, as an integer, or
    None."""
    text = _text(problems, value, DECIMAL, at)
    return None if text is None else int(text)


def a_place(problems, value, at):
    """A place, any category but the core (design 3), or None."""
    if isinstance(value, str) and place.parse_category(value) not in (None, (0,)):
        return value
    problems.append(("bad-input", at))
    return None


def entries(problems, value, address, at):
    """"also" entries: places, none repeated and none the address beside
    them. A repeat, or the address, is bad-also at that entry."""
    out = []
    for i, a in enumerate(_list(problems, value, at)):
        got = a_place(problems, a, at + pointer(i))
        if got is None:
            continue
        if got in out or got == address:
            problems.append(("bad-also", at + pointer(i)))
            continue
        out.append(got)
    return out


def later(items):
    """Every pair (earlier, later) of the items, each (seq, id), in which the
    second has the greater seq: log order, compared as numbers."""
    ordered = sorted(items)
    return [(e[1], c[1]) for i, e in enumerate(ordered) for c in ordered[i + 1:]]


def type_list(rs):
    """The place set's type list: its enum-list parameters <mode>_parts
    (reason.md, reading 41)."""
    out = {}
    for name, value in rs.params:
        if value[0] == "enum" and name.endswith("_parts"):
            out[name] = list(value[2])
    return place.TypeList(out)


def stored_default(rs, parts, open_addresses):
    """The default place a capture stores for a record of these parts, with
    the open set then in force, by the place set's type list (place.md,
    section 2): {"place", "also"}."""
    got = place.default_place(parts, place.parse_open(open_addresses), type_list(rs))
    return got.json()


# ---------------------------------------------------------------------------
# 3. The place set


BATCH = ("read_seq", "open", "records", "claims", "retractions")
RECORD_MEMBERS = ("id", "session", "default")
CLAIM_MEMBERS = ("id", "seq", "source", "record", "address", "also", "session")


def _read_batch(batch):
    """The batch, checked (section 3.1): (read seq, open set, records by id,
    claims by id, retractions). Raises BuildError with every problem, in
    reading order: the batch's members in BATCH's order, each list in its
    order, and within each object its unknown members, then its missing
    ones, then each member's own problems in the contract's order."""
    problems = []
    if not _members(problems, batch, BATCH, (), ""):
        raise BuildError(problems)

    def member(value, name, at, read):
        return read(value[name], at + pointer(name)) if name in value else None

    read = member(batch, "read_seq", "", lambda v, at: seq_of(problems, v, at))
    open_set = set()
    for i, a in enumerate(_list(problems, batch.get("open", []), "/open")):
        c = place.parse_category(a)
        if c is None or len(c) == 1 and c[0] <= 6 or a in open_set:
            problems.append(("bad-input", pointer("open", i)))
            continue
        open_set.add(a)
    ids, seqs = set(), set()

    def new_id(value, at):
        rid = record_id(problems, value, at)
        if rid is None:
            return None
        if rid in ids:
            problems.append(("repeated-id", at))
            return None
        ids.add(rid)
        return rid

    def new_seq(value, at):
        s = seq_of(problems, value, at)
        if s is None:
            return None
        if s in seqs:
            problems.append(("repeated-seq", at))
        if read is not None and s > read:
            problems.append(("after-read", at))
        seqs.add(s)
        return s

    records = {}
    for i, rec in enumerate(_list(problems, batch.get("records", []), "/records")):
        at = pointer("records", i)
        if not _members(problems, rec, ("id", "default"), ("session",), at):
            continue
        rid = member(rec, "id", at, new_id)
        session = member(rec, "session", at, lambda v, w: session_key(problems, v, w))
        address, also = None, []
        d = rec.get("default")
        if "default" in rec and _members(problems, d, ("place", "also"), (), at + "/default"):
            address = member(d, "place", at + "/default", lambda v, w: a_place(problems, v, w))
            also = member(d, "also", at + "/default", lambda v, w: entries(problems, v, address, w)) or []
        if rid is not None:
            records[rid] = {"session": session, "place": address, "also": also}
    claims = {}
    for i, c in enumerate(_list(problems, batch.get("claims", []), "/claims")):
        at = pointer("claims", i)
        source = c.get("source") if isinstance(c, dict) else None
        model = source == "model"
        if source in SOURCES:
            required, optional = CLAIM_MEMBERS[:6] + (("session",) if model else ()), ()
        else:
            required, optional = CLAIM_MEMBERS[:6], ("session",)
        if not _members(problems, c, required, optional, at):
            continue
        cid = member(c, "id", at, new_id)
        seq = member(c, "seq", at, new_seq)
        if "source" in c and source not in SOURCES:
            problems.append(("bad-input", at + "/source"))
        rid = member(c, "record", at, lambda v, w: record_id(problems, v, w))
        if rid is not None and rid not in records:
            problems.append(("unknown-record", at + "/record"))
        address = None
        if "address" in c:
            listed = _list(problems, c["address"], at + "/address")
            got = [a_place(problems, a, at + pointer("address", j)) for j, a in enumerate(listed)]
            if len(listed) > 1 or model and not listed:
                problems.append(("bad-input", at + "/address"))
            elif got:
                address = got[0]
        also = member(c, "also", at, lambda v, w: entries(problems, v, address, w)) or []
        session = member(c, "session", at, lambda v, w: session_key(problems, v, w)) if model else None
        if cid is not None:
            claims[cid] = {"seq": seq, "source": source, "record": rid, "address": address, "also": also,
                           "session": session}
    retractions = []
    for i, x in enumerate(_list(problems, batch.get("retractions", []), "/retractions")):
        at = pointer("retractions", i)
        if not _members(problems, x, ("seq", "of"), (), at):
            continue
        s = member(x, "seq", at, new_seq)
        of = member(x, "of", at, lambda v, w: record_id(problems, v, w))
        if of is None:
            continue
        if of not in claims:
            problems.append(("unknown-claim", at + "/of"))
        elif s is not None and claims[of]["seq"] is not None and s < claims[of]["seq"]:
            problems.append(("retraction-before-claim", at + "/seq"))
        retractions.append(of)
    if problems:
        raise BuildError(problems)
    return read, open_set, records, claims, retractions


def _is_open(address, open_set):
    """Modes are open from install; a pair, trio or kind only when the open
    set names it (design 3; place.md, section 7)."""
    return place.is_open(place.parse_category(address), place.parse_open(open_set))


def place_facts(batch):
    """The facts the place set reads for one batch (section 3.2), sorted:
    the stored default places, every claim and act, log order between one
    source's claims and after an act, retractions, closed categories and
    another session's model claims. Raises BuildError."""
    _, open_set, records, claims, retractions = _read_batch(batch)
    facts = set()
    for rid, rec in records.items():
        facts.add(("default_place", rid, rec["place"]))
    for cid, c in claims.items():
        rid = c["record"]
        if c["source"] == "model":
            facts.add(("model_claim", rid, cid, c["address"]))
            if records[rid]["session"] != c["session"]:
                facts.add(("other_session", cid))
        elif c["address"] is not None:
            facts.add(("person_claim", rid, cid, c["address"]))
        else:
            facts.add(("person_also", rid, cid))
        named = ([c["address"]] if c["address"] is not None else []) + c["also"]
        if not all(_is_open(a, open_set) for a in named):
            facts.add(("closed", cid))
    for rid in records:
        for source in SOURCES:
            mine = [(c["seq"], cid) for cid, c in claims.items()
                    if c["record"] == rid and c["source"] == source and c["address"] is not None]
            facts.update(("later_claim", e, c) for e, c in later(mine))
        person = [(c["seq"], cid) for cid, c in claims.items() if c["record"] == rid and c["source"] == "person"]
        for e, c in later(person):
            if claims[e]["address"] is None:
                facts.add(("later_also", e, c))
    facts.update(("retracted", of) for of in retractions)
    return [list(a) for a in sorted(facts)]


def _candidate(r, rule, head):
    """The one candidate of a rule with this head in the run's trace."""
    found = [c for st in r.trace for c in st["candidates"] if c["rule"] == rule and c["head"] == list(head)]
    if len(found) != 1:
        raise ValueError(f"{rule} has {len(found)} candidates for {head}")
    return found[0]


def state_of(candidate):
    """A claim's or an act's state, and the ids that decided it, from its
    candidate's fate (section 3.4)."""
    fate = candidate["fate"]
    if fate == "held":
        return "in_force", []
    if fate == "outranked":
        return "outranked", list(candidate["outranked_by"])
    if fate != "overturned":
        raise ValueError(f"the place set left a claim {fate}")
    by = list(candidate["overturned_by"])
    if any(o in by for o in REFUSING):
        return "refused", by
    for o, state in (("retracted", "retracted"), ("replaced", "replaced"), ("same-as-default", "same_as_default")):
        if o in by:
            return state, by
    raise ValueError(f"no state for a claim overturned by {by}")


def place_decision(cs, batch, r):
    """What a place run decides (section 3.3): for each record, the place in
    force with its source and the claim whose address it is, and the "also"
    entries in force with the act that set them and its source; for each
    claim and act, its state as of the run's seq and the ids that decided
    it. Records by id, claims in log order."""
    _, _, records, claims, _ = _read_batch(batch)
    held = r.held()
    out = {"set": {"id": cs.id, "hash": cs.hash}, "records": [], "claims": []}
    for rid in sorted(records):
        places = [a for a in held if a[0] == "place" and a[1] == rid]
        alsos = [a for a in held if a[0] == "also" and a[1] == rid]
        if len(places) != 1 or len(alsos) != 1:
            raise ValueError(f"{rid}: {len(places)} places and {len(alsos)} \"also\" acts in force")
        _, _, address, source, claim = places[0]
        _, _, act, also_source = alsos[0]
        entries_of = records[rid]["also"] if act == rid else claims[act]["also"]
        out["records"].append({"record": rid, "place": address, "source": source, "claim": claim,
                               "also": sorted(entries_of, key=place.parse_category), "also_source": also_source,
                               "also_act": act})
    for cid in sorted(claims, key=lambda k: claims[k]["seq"]):
        c = claims[cid]
        if c["address"] is None:
            cand = _candidate(r, "also-by-person", ("also", c["record"], cid, "person"))
        else:
            rule = "by-person" if c["source"] == "person" else "by-model"
            cand = _candidate(r, rule, ("place", c["record"], c["address"], c["source"], cid))
        state, by = state_of(cand)
        out["claims"].append({"claim": cid, "state": state, "by": by})
    return out


def decide_place(batch, cs=None, why_not=()):
    """The facts, the run and why-not answers, and the decision, for one
    batch of the place set. Raises BuildError, or reason.RunError for a run
    that concludes nothing."""
    cs = cs or compiled("place")
    facts = place_facts(batch)
    r = reason.run(cs, facts)
    out = {"facts": facts, "run": r.to_json()}
    if why_not:
        out["why_not"] = [reason.why_not(r, rule, head) for rule, head in why_not]
    out["decision"] = place_decision(cs, batch, r)
    return out
