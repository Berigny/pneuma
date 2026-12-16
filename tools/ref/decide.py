"""The first slice's decisions through the reference engine, in Python
(docs/contracts/decide.md).

Standard library only. This is the reference that spikes/vectors/decide/
comes from. It reads the shipped sets under rules/ with tools/ref/reason.py,
builds the facts each set reads from typed inputs, runs the set and reads
the decision from the run. pneuma-decide (foundation step F3.4) is the
second implementation, which builds the same facts and reads the same
decisions in Rust. Section numbers below are the contract's.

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
    open_entries(problems, v, at) the pairs, trios and kinds a batch lists
                                  open

The place set (section 3):

    MODEL_CLAIMS                  the most model claims one record takes
    place_facts(batch)            the facts the place set reads
    place_decision(cs, batch, r)  the place, the "also" entries and each
                                  claim's state, read from a run
    decide_place(batch)           all three at once

The evidence set (section 4):

    taint_events(rs, tools)       the taint events capture writes for tool
                                  uses, by the evidence set's taint_sources
    COPY_GROUP                    the most turns one copy group lists
    copy_group(own, log)          the copy group plain code lists for a
                                  batch, cut to COPY_GROUP turns
    evidence_facts(batch)         the facts the evidence set reads
    evidence_decision(cs, b, r)   each use's and copy's outcome and the
                                  items each record gains, read from a run
    decide_evidence(batch)        all three at once

The standing set (section 5):

    standing_facts(batch, rd)     the facts the standing set reads, thin(t)
                                  under one reading of question 5's sixth
    thin_fact(counted, capped,    that reading's switch (grades.md, 4.4)
              cap, reading)
    graded(rec), maker_grade(rec) a record's counted and capped grades, and
                                  a maker's own count for its standing
    standing_decision(cs, b, r)   each supersession's and contradiction's
                                  state and each record's standing, read
                                  from a run
    decide_standing(batch)        all three at once

The recall set (section 6):

    recall_facts(batch)           the facts the recall set reads for one
                                  query, each record's states from its
                                  final grade, age and ticks under the decay
                                  set's windows
    recall_decision(cs, b, r)     each record's result, the abstain reason
                                  and every reason that applied, read from a
                                  run
    decide_recall(batch)          all three at once

The links set (section 7):

    shared_depth(a, b)            the shared-category depth of two places
    links_facts(batch)            the facts the links set reads for one
                                  idle-pass batch, a moved link in force
                                  proposed again
    links_decision(cs, b, r)      each pair's state with the ids that decided
                                  it, read from a run
    decide_links(batch)           all three at once

Every check is explicit, never `assert`, so `python3 -O` keeps them.
"""

import re
from dataclasses import replace

from . import ROOT, grades, place, reason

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

# The most model claims one record takes, of any session and whatever their
# state: the place tool refuses a model's claim past them, and the builder
# each one a batch holds (section 3.1; reading 73).
MODEL_CLAIMS = 256

SOURCES = ("person", "model")
RECORD = re.compile(r"sha256:[0-9a-f]{64}")
SESSION = re.compile(r"[0-9a-f]{32}")
DECIMAL = re.compile(r"0|[1-9][0-9]*")
# The digits of 2^53 - 1, the largest seq, period or tick count (section
# 2.1): a longer run of digits is out of range before int() reads it, as
# Python refuses to read more than 4300 digits at all.
SAFE_DIGITS = len(str(grades.SAFE_INT))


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


def decimal_of(problems, value, at, most=grades.SAFE_INT):
    """A decimal string without a leading zero, of at most `most`, as an
    integer, or None: a longer or larger one is bad-input at its member,
    its digits counted before int() reads them."""
    text = _text(problems, value, DECIMAL, at)
    if text is None:
        return None
    if len(text) > SAFE_DIGITS or int(text) > most:
        problems.append(("bad-input", at))
        return None
    return int(text)


def seq_of(problems, value, at):
    """A seq, a decimal string without a leading zero, of at most 2^53 - 1
    (section 2.1), as an integer, or None."""
    return decimal_of(problems, value, at)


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


def open_entries(problems, value, at):
    """The pairs, trios and kinds open as of the run's seq: a set of
    categories. Modes are open from install and are never listed (reading
    6), so a mode, the core, a value that is no category, or a repeat, is a
    problem at that entry."""
    out = set()
    for i, a in enumerate(_list(problems, value, at)):
        c = place.parse_category(a)
        if c is None or len(c) == 1 and c[0] <= 6 or a in out:
            problems.append(("bad-input", at + pointer(i)))
            continue
        out.add(a)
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
    claims by id, retractions), with at most MODEL_CLAIMS model claims on
    each record. Raises BuildError with every problem, in
    reading order: the batch's members in BATCH's order, each list in its
    order, and within each object its unknown members, then its missing
    ones, then each member's own problems in the contract's order."""
    problems = []
    if not _members(problems, batch, BATCH, (), ""):
        raise BuildError(problems)

    def member(value, name, at, read):
        return read(value[name], at + pointer(name)) if name in value else None

    read = member(batch, "read_seq", "", lambda v, at: seq_of(problems, v, at))
    open_set = open_entries(problems, batch.get("open", []), "/open")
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
    claims, by_model = {}, {}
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
        elif rid is not None and model:
            by_model[rid] = by_model.get(rid, 0) + 1
            if by_model[rid] > MODEL_CLAIMS:
                problems.append(("bad-input", at + "/record"))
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


def _read_taints(problems, batch, member, new_seq, source_of):
    """A batch's taints, each {session, seq, source}, and a flag's `from`
    (section 4.1): (session, start, own), the session tainted at each seq
    after `start`, or at `start` too when `own`. A model's flag of a turn
    taints from that turn, its `from`, at or before the flag's own seq; any
    other event from its own seq, and carries no `from`."""
    taints = []
    for i, t in enumerate(_list(problems, batch.get("taints", []), "/taints")):
        at = pointer("taints", i)
        if not _members(problems, t, ("session", "seq", "source"), ("from",), at):
            continue
        s = member(t, "session", at, lambda v, w: session_key(problems, v, w))
        seq = member(t, "seq", at, new_seq)
        source = member(t, "source", at, source_of)
        start = member(t, "from", at, lambda v, w: seq_of(problems, v, w))
        if source == FLAG and "from" not in t:
            problems.append(("bad-input", at))
            continue
        if source not in (None, FLAG) and "from" in t:
            problems.append(("bad-input", at + "/from"))
            continue
        if None not in (start, seq) and start > seq:
            problems.append(("bad-input", at + "/from"))
            continue
        if None in (s, seq) or (source == FLAG and start is None):
            continue
        taints.append((s, start, True) if source == FLAG else (s, seq, False))
    return taints


def _session_tainted(rec, taints):
    """Whether a record's session is tainted at its seq: a taint event of
    its session at an earlier seq, or a flag from its seq or before
    (design 7, "Taint")."""
    return rec["session"] is not None and any(
        s == rec["session"] and (start <= rec["seq"] if own else start < rec["seq"]) for s, start, own in taints)


# ---------------------------------------------------------------------------
# 4. The evidence set


EVIDENCE_BATCH = ("read_seq", "records", "earlier", "uses", "copies", "counted", "taints", "cleared")
EVIDENCE_RECORD = ("id", "seq", "kind", "verifies", "path", "session")
# The kinds of record a batch names (section 4.1): a captured turn, and the
# three a model writes through its write tools (design 6, "Write tools").
KINDS = ("turn", "note", "decision", "supersession")
MODEL_KINDS = ("note", "decision", "supersession")
# A turn's capture paths (profile.md, section 2.1), and those of the
# person's copies, which are not the app's own capture (design 5, "a copy").
PATHS = ("card", "display-hook", "hook-stop", "import", "paste", "transcript")
COPY_PATHS = ("import", "paste")
# The most turns one copy group lists: plain code cuts a larger group with
# copy_group, and the builder refuses one (section 4.1; reading 74).
COPY_GROUP = 128
HOWS = ("quote", "id")
# A taint event's source beside the tool kinds: a tainted record received
# in hits[] or from get (design 7, "Taint").
RECEIVED = "received"
# A taint event's source for a model's flag of a turn of its own session:
# the session is tainted from the flagged turn on (design 6, "Write tools").
FLAG = "flag"
# A use's or a copy's outcome (section 4.4), in the order of the contract's
# table.
OUTCOMES = ("admitted", "outranked", "refused", "not-verified")
# The conclusions a use or a copy can give, with the rule that concludes
# each and its head, and the items each gives (section 4.3).
ITEMS = ("link", "constraint", "adaptation")


def _evidence_set():
    return load("evidence")


def tool_kinds(rs):
    """The evidence set's tool kinds, its enum `tool`: the kinds a hook
    reports a tool use by (foundation 3.3, pneuma-capture)."""
    return list(dict(rs.enums)["tool"])


def taint_sources(rs):
    """The evidence set's taint sources: the tool kinds that bring outside
    content (reason.md, reading 46)."""
    for name, value in rs.params:
        if name == "taint_sources":
            return list(value[2])
    raise ValueError(f"{rs.id} has no taint_sources")


def taint_events(rs, tools):
    """The taint events capture writes for tool uses (section 4.2): one for
    each use whose kind is in the evidence set's taint_sources, for its
    session from its seq, and none for any other kind. Each tool use is
    {session, seq, kind}, its kind one of the set's enum `tool`; a use of
    another kind is a ValueError."""
    kinds, sources = tool_kinds(rs), set(taint_sources(rs))
    out = []
    for t in tools:
        if t["kind"] not in kinds:
            raise ValueError(f"{t['kind']!r} is no tool kind of {rs.id}")
        if t["kind"] in sources:
            out.append({"session": t["session"], "seq": t["seq"], "source": t["kind"]})
    return out


def copy_group(own, log):
    """The copy group plain code lists for one batch (section 4.1; reading
    74), from the batch's own turns equal in bytes after the witness
    normalisation, `own`, and the log's, `log`, each {id, seq, path}: every
    turn of `own`, the two earliest of `log` of each capture path, then the
    earliest others of `log`, COPY_GROUP turns at most, as ids in log
    order. Every pair of two turns it lists has the facts it has in the
    whole group, since a repeat of a copy's path is found among the two
    earliest of that path (section 4.2). Raises ValueError when `own` and
    those two of each path pass COPY_GROUP."""
    def seq(t):
        return int(t["seq"])

    firsts, others, seen = [], [], {}
    for t in sorted(log, key=seq):
        n = seen.get(t["path"], 0)
        seen[t["path"]] = n + 1
        (firsts if n < 2 else others).append(t)
    room = COPY_GROUP - len(own) - len(firsts)
    if room < 0:
        raise ValueError(f"{len(own)} of the batch's own turns and {len(firsts)} of the log's pass {COPY_GROUP}")
    return [t["id"] for t in sorted(list(own) + firsts + others[:room], key=seq)]


def _read_evidence(batch, rs=None):
    """The batch, checked (section 4.1): (records by id, the ids of the
    batch's own, uses, copy groups, counted, taints). Raises BuildError with
    every problem, in reading order: the batch's members in EVIDENCE_BATCH's
    order, each list in its order, and within each object its unknown
    members, then its missing ones, then each member's own problems, a
    problem that compares two entries coming after both."""
    rs = rs or _evidence_set()
    sources = tool_kinds(rs) + [RECEIVED, FLAG]
    problems = []
    if not _members(problems, batch, EVIDENCE_BATCH, (), ""):
        raise BuildError(problems)

    def member(value, name, at, read):
        return read(value[name], at + pointer(name)) if name in value else None

    read = member(batch, "read_seq", "", lambda v, at: seq_of(problems, v, at))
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

    def one_of(choices):
        def read_one(value, at):
            if isinstance(value, str) and value in choices:
                return value
            problems.append(("bad-input", at))
            return None
        return read_one

    def a_flag(value, at):
        if isinstance(value, bool):
            return value
        problems.append(("bad-input", at))
        return None

    records, own = {}, set()
    for list_name in ("records", "earlier"):
        for i, rec in enumerate(_list(problems, batch.get(list_name, []), "/" + list_name)):
            at = pointer(list_name, i)
            kind = rec.get("kind") if isinstance(rec, dict) else None
            # A record's family, its session's oldest known ancestor, when it
            # is not the session itself (reading 90).
            if kind == "turn":
                required, optional = EVIDENCE_RECORD, ("family",)
            elif kind in MODEL_KINDS:
                required, optional = EVIDENCE_RECORD[:4], ("session", "family")
            else:
                required, optional = EVIDENCE_RECORD[:4], EVIDENCE_RECORD[4:] + ("family",)
            if not _members(problems, rec, required, optional, at):
                continue
            rid = member(rec, "id", at, new_id)
            seq = member(rec, "seq", at, new_seq)
            kind = member(rec, "kind", at, one_of(KINDS))
            verifies = member(rec, "verifies", at, a_flag)
            path = member(rec, "path", at, one_of(PATHS))
            session = member(rec, "session", at, lambda v, w: session_key(problems, v, w))
            family = member(rec, "family", at, lambda v, w: session_key(problems, v, w))
            if rid is not None:
                records[rid] = {"seq": seq, "kind": kind, "verifies": verifies, "path": path,
                                "session": session, "family": family}
                if list_name == "records":
                    own.add(rid)

    def known(value, at, mine=False):
        rid = record_id(problems, value, at)
        if rid is not None and rid not in (own if mine else records):
            problems.append(("unknown-record", at))
            return None
        return rid

    uses = []
    for i, u in enumerate(_list(problems, batch.get("uses", []), "/uses")):
        at = pointer("uses", i)
        if not _members(problems, u, ("reply", "record", "how"), (), at):
            continue
        x = member(u, "reply", at, lambda v, w: known(v, w, mine=True))
        y = member(u, "record", at, known)
        how = member(u, "how", at, one_of(HOWS))
        if x is not None and x == y:
            problems.append(("bad-input", at + "/record"))
            continue
        if None in (x, y, how):
            continue
        if (x, y, how) in uses:
            problems.append(("bad-input", at))
            continue
        uses.append((x, y, how))
    groups, grouped = [], set()
    for i, g in enumerate(_list(problems, batch.get("copies", []), "/copies")):
        at = pointer("copies", i)
        group = []
        for j, rid in enumerate(_list(problems, g, at)):
            got = known(rid, at + pointer(j))
            if got is None:
                continue
            if records[got]["kind"] != "turn" or got in grouped:
                problems.append(("bad-input", at + pointer(j)))
                continue
            grouped.add(got)
            group.append(got)
        if isinstance(g, list) and not 2 <= len(g) <= COPY_GROUP:
            problems.append(("bad-input", at))
        groups.append(group)
    counted = []
    for i, c in enumerate(_list(problems, batch.get("counted", []), "/counted")):
        at = pointer("counted", i)
        if not _members(problems, c, ("record", "session"), (), at):
            continue
        y = member(c, "record", at, known)
        s = member(c, "session", at, lambda v, w: session_key(problems, v, w))
        if None in (y, s):
            continue
        if (y, s) in counted:
            problems.append(("bad-input", at))
            continue
        counted.append((y, s))
    taints = _read_taints(problems, batch, member, new_seq, one_of(sources))
    cleared = set()
    for i, c in enumerate(_list(problems, batch.get("cleared", []), "/cleared")):
        at = pointer("cleared", i)
        if not _members(problems, c, ("record", "seq"), (), at):
            continue
        x = member(c, "record", at, known)
        member(c, "seq", at, new_seq)
        if x is not None:
            cleared.add(x)
    if problems:
        raise BuildError(problems)
    return records, own, uses, groups, counted, taints, cleared


def _captured(rec):
    """Whether a record is a turn the app captured itself: by a hook, a
    transcript or a card, not the person's paste or import."""
    return rec["kind"] == "turn" and rec["path"] not in COPY_PATHS


def _pairs(records, own, groups):
    """The copies a run decides: each ordered pair (r, w) of a group, r and
    w apart, one of them the batch's own (section 4.2), found from the
    batch's own turns, so a group's pairs of the log's turns alone cost
    nothing."""
    out = set()
    for g in groups:
        for o in g:
            if o in own:
                out.update(p for v in g if v != o for p in ((o, v), (v, o)))
    return sorted(out, key=lambda p: (records[p[0]]["seq"], records[p[1]]["seq"]))


def _earliest(records, group, n):
    """The n earliest turns of each capture path in a group, by seq."""
    out = {}
    for v in sorted(group, key=lambda v: records[v]["seq"]):
        firsts = out.setdefault(records[v]["path"], [])
        if len(firsts) < n:
            firsts.append(v)
    return out


def _citing(rec):
    """The key a use counts once per: the record's family when the batch
    gives one, else its session (reading 90)."""
    return rec.get("family") or rec["session"]


def evidence_facts(batch, rs=None):
    """The facts the evidence set reads for one batch (section 4.2), sorted:
    the uses with the verify results of the records they use, the copies
    with their capture paths, taint, the author, the person's copies, what
    the log and the batch already counted, and unmatched pastes. Raises
    BuildError."""
    records, own, uses, groups, counted, taints, cleared = _read_evidence(batch, rs)
    facts = set()
    for rid in cleared:
        facts.add(("taint_cleared", rid))
    group_of = {rid: g for g in groups for rid in g}
    for rid, rec in records.items():
        if rec["kind"] in MODEL_KINDS:
            facts.add(("model_written", rid))
        if rec["kind"] == "turn" and rec["path"] in COPY_PATHS:
            facts.add(("not_captured", rid))
            if not any(_captured(records[v]) for v in group_of.get(rid, [])):
                facts.add(("unmatched_paste", rid))
        if _session_tainted(rec, taints):
            facts.add(("session_tainted", rid))
    for x, y, how in uses:
        facts.add(("quote_match" if how == "quote" else "id_match", x, y))
        if records[y]["verifies"]:
            facts.add(("verified", y))
        # Once per citing session's family (reading 90).
        s = _citing(records[x])
        if s is None:
            continue
        earlier = [e for e, f, _ in uses if f == y and e != x and _captured(records[e])
                   and _citing(records[e]) == s and records[e]["seq"] < records[x]["seq"]]
        if (y, s) in counted or earlier:
            facts.add(("already_counted", y, x))
    for g in groups:
        # A third turn of w's path before w is one of the two earliest of
        # that path whenever the group holds one: the earliest, or the next
        # when the earliest is r.
        firsts = _earliest(records, g, 2)
        for r, w in _pairs(records, own, [g]):
            facts.add(("copy_match", r, w))
            if records[r]["path"] == records[w]["path"]:
                facts.add(("same_path", r, w))
            if any(v not in (r, w) and records[v]["seq"] < records[w]["seq"] for v in firsts[records[w]["path"]]):
                facts.add(("repeat_path", r, w))
    return [list(a) for a in sorted(facts)]


def _outcome(r, rule, head):
    """A conclusion's outcome (section 4.4): its candidate's fate in the
    run's trace, or not-verified when the run formed no candidate, since
    every use gives its match and only the used record's verify result can
    be missing."""
    found = [c for st in r.trace for c in st["candidates"] if c["rule"] == rule and c["head"] == list(head)]
    if not found:
        return {"state": "not-verified", "by": []}
    if len(found) != 1:
        raise ValueError(f"{rule} has {len(found)} candidates for {head}")
    fate = found[0]["fate"]
    if fate == "held":
        return {"state": "admitted", "by": []}
    if fate == "outranked":
        return {"state": "outranked", "by": list(found[0]["outranked_by"])}
    if fate == "overturned":
        return {"state": "refused", "by": list(found[0]["overturned_by"])}
    raise ValueError(f"the evidence set left {head} {fate}")


def items_of(held):
    """The items the held conclusions give each record (section 4.3): a
    citation a link item to its reply, with a constraint item when it quotes; a
    later citation a link item to the used record, with an adaptation item when it
    quotes; a quote's constraint a constraint item to the used record; a witness a
    constraint item to the reply it copies. Each record's are a list of names,
    one per item, its links first, then its constraint items, then its adaptation."""
    counts = {}

    def add(rid, item):
        counts.setdefault(rid, dict.fromkeys(ITEMS, 0))[item] += 1

    for a in held:
        if a[0] == "citation":
            add(a[1], "link")
            if a[3] == "quote":
                add(a[1], "constraint")
        elif a[0] == "later_citation":
            add(a[1], "link")
            if a[3] == "quote":
                add(a[1], "adaptation")
        elif a[0] in ("quote_constraint", "witness"):
            add(a[1], "constraint")
    return [{"record": rid, "gains": [k for k in ITEMS for _ in range(counts[rid][k])]} for rid in sorted(counts)]


def evidence_decision(cs, batch, r):
    """What an evidence run decides (section 4.3): for each use, in log
    order of its reply, the outcome of its citation, its later citation
    and, for a quote, its constraint item; for each copy the run decides, the
    outcome of its witness; and the items each record gains."""
    records, own, uses, groups, _, _, _ = _read_evidence(batch, cs.rs)
    out = {"set": {"id": cs.id, "hash": cs.hash}, "uses": [], "copies": [], "items": items_of(r.held())}
    for x, y, how in sorted(uses, key=lambda u: (records[u[0]]["seq"], u[1], HOWS.index(u[2]))):
        use = {"reply": x, "record": y, "how": how,
               "citation": _outcome(r, "cite-by-" + how, ("citation", x, y, how)),
               "later_citation": _outcome(r, "used-by-" + how, ("later_citation", y, x, how))}
        if how == "quote":
            use["quote_constraint"] = _outcome(r, "quote-adds-constraint", ("quote_constraint", y, x))
        out["uses"].append(use)
    for w_r, w_w in _pairs(records, own, groups):
        out["copies"].append({"reply": w_r, "copy": w_w,
                              "witness": _outcome(r, "copy-witnesses", ("witness", w_r, w_w))})
    return out


def decide_evidence(batch, cs=None, why_not=()):
    """The facts, the run and why-not answers, and the decision, for one
    batch of the evidence set. Raises BuildError, or reason.RunError for a
    run that concludes nothing."""
    cs = cs or compiled("evidence")
    facts = evidence_facts(batch, cs.rs)
    r = reason.run(cs, facts)
    out = {"facts": facts, "run": r.to_json()}
    if why_not:
        out["why_not"] = [reason.why_not(r, rule, head) for rule, head in why_not]
    out["decision"] = evidence_decision(cs, batch, r)
    return out


# ---------------------------------------------------------------------------
# 5. The standing set


STANDING_BATCH = ("read_seq", "records", "contradictions", "retractions", "taints")
STANDING_RECORD = ("id", "seq", "kind", "target", "session", "cap", "counts")
# A record's counts as of the run's seq (section 5.1): the three factors
# besides adaptation, then adaptation by the act or fact that gives it. Design 5's
# reuse is two acts here, opening and attaching, since the standing test
# counts one and not the other (reading 30).
COUNTS = ("intact", "linked", "constraint", "setting", "next-prompt", "copy", "open", "attach",
          "quoted-later-citation")
ADAPTATION = COUNTS[3:]
# The adaptation a maker's standing counts: the person's own acts on it, copying
# it and attaching it to a prompt (design 5). Every maker is model-written
# (reading 29).
OWN_ADAPTATION = ("copy", "attach")
# A supersession's or contradiction's state (section 5.4), in the order of
# the contract's table.
STANDINGS = ("stands", "refused", "not-established")
# Question 5's sixth reading, chosen by the owner on 2026-12-07, and the
# two stricter readings grades.md, section 4.4, names beside it. The
# identifier "default" names the chosen reading.
READINGS = ("default", "lowest-level", "cap-wins")


def _grade_of(counts, adaptation):
    """The counted grade of counts whose adaptation is the sum of the adaptation
    members named."""
    return grades.counted_grade(grades.levels({"intact": counts["intact"], "linked": counts["linked"],
                                               "constraint": counts["constraint"],
                                               "adaptation": sum(counts[k] for k in adaptation)}))


def graded(rec):
    """A record's counted grade, every adaptation member counted, and its grade
    after the model-written cap: (counted, capped)."""
    counted = _grade_of(rec["counts"], ADAPTATION)
    capped = grades.final_grade(counted, {"cap": rec["cap"], "demoted": False, "disputed": False})["capped"]
    return counted, capped


def maker_grade(rec):
    """A maker's own count for its standing (section 5.2): its counted
    grade with adaptation from the person's copies and attaches alone, read from
    the counts as of the run's seq, before any demotion."""
    return _grade_of(rec["counts"], OWN_ADAPTATION)


def thin_fact(counted, capped, cap, reading="default"):
    """Whether plain code writes thin(t) for a record: the one switch of
    question 5's sixth reading (grades.md, section 4.4). default (reading
    6, the owner's decision): its grade counted and capped is Thin, so a
    capped record can be marked.
    lowest-level: its lowest level is 1, read before the cap. cap-wins: as
    in DSS, the cap wins, so a record still capped is never marked."""
    if reading == "default":
        return capped == "thin"
    if reading == "lowest-level":
        return counted == "thin"
    if reading == "cap-wins":
        return counted == "thin" and not cap
    raise ValueError(f"{reading!r} is not one of {READINGS}")


def _read_standing(batch):
    """The batch, checked (section 5.1): (records by id, contradictions by
    id, retractions, taints). Raises BuildError with every problem, in
    reading order: the batch's members in STANDING_BATCH's order, each list
    in its order, and within each object its unknown members, then its
    missing ones, then each member's own problems, a problem that compares
    two entries coming after both."""
    sources = tool_kinds(_evidence_set()) + [RECEIVED, FLAG]
    problems = []
    if not _members(problems, batch, STANDING_BATCH, (), ""):
        raise BuildError(problems)

    def member(value, name, at, read):
        return read(value[name], at + pointer(name)) if name in value else None

    read = member(batch, "read_seq", "", lambda v, at: seq_of(problems, v, at))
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

    def one_of(choices):
        def read_one(value, at):
            if isinstance(value, str) and value in choices:
                return value
            problems.append(("bad-input", at))
            return None
        return read_one

    def a_flag(value, at):
        if isinstance(value, bool):
            return value
        problems.append(("bad-input", at))
        return None

    def counts_of(value, at):
        if not _members(problems, value, COUNTS, (), at):
            return None
        out = {}
        for name in COUNTS:
            if name not in value:
                continue
            out[name] = decimal_of(problems, value[name], at + pointer(name), grades.MAX_COUNT)
        if len(out) != len(COUNTS) or None in out.values():
            return None
        if sum(out[k] for k in ADAPTATION) > grades.MAX_COUNT:
            # The adaptation count is one count (grades.md, section 1.2).
            problems.append(("bad-input", at))
            return None
        return out

    records, targets = {}, []
    for i, rec in enumerate(_list(problems, batch.get("records", []), "/records")):
        at = pointer("records", i)
        kind = rec.get("kind") if isinstance(rec, dict) else None
        if kind == "turn":
            required, optional = ("id", "seq", "kind", "session", "counts"), ()
        elif kind == "supersession":
            required, optional = ("id", "seq", "kind", "target", "cap", "counts"), ("session",)
        elif kind in MODEL_KINDS:
            required, optional = ("id", "seq", "kind", "cap", "counts"), ("session",)
        else:
            required, optional = ("id", "seq", "kind", "counts"), ("target", "session", "cap")
        if not _members(problems, rec, required, optional, at):
            continue
        rid = member(rec, "id", at, new_id)
        seq = member(rec, "seq", at, new_seq)
        kind = member(rec, "kind", at, one_of(KINDS))
        target = member(rec, "target", at, lambda v, w: record_id(problems, v, w))
        if target is not None:
            targets.append((rid, target, at + "/target"))
        session = member(rec, "session", at, lambda v, w: session_key(problems, v, w))
        cap = member(rec, "cap", at, a_flag)
        counts = member(rec, "counts", at, counts_of)
        if rid is not None:
            records[rid] = {"seq": seq, "kind": kind, "target": target, "session": session, "cap": bool(cap),
                            "counts": counts}
    for rid, target, at in targets:
        if target == rid:
            problems.append(("bad-input", at))
        elif target not in records:
            problems.append(("unknown-record", at))
    contradictions, pairs = {}, set()
    for i, c in enumerate(_list(problems, batch.get("contradictions", []), "/contradictions")):
        at = pointer("contradictions", i)
        if not _members(problems, c, ("id", "seq", "note", "target"), (), at):
            continue
        cid = member(c, "id", at, new_id)
        seq = member(c, "seq", at, new_seq)
        note = member(c, "note", at, lambda v, w: record_id(problems, v, w))
        if note is not None and note not in records:
            problems.append(("unknown-record", at + "/note"))
            note = None
        elif note is not None and records[note]["kind"] != "note":
            problems.append(("bad-input", at + "/note"))
            note = None
        target = member(c, "target", at, lambda v, w: record_id(problems, v, w))
        if target is not None and target not in records:
            problems.append(("unknown-record", at + "/target"))
            target = None
        elif target is not None and target == note:
            problems.append(("bad-input", at + "/target"))
            target = None
        if None not in (note, target):
            if (note, target) in pairs:
                problems.append(("bad-input", at))
            pairs.add((note, target))
        if cid is not None:
            contradictions[cid] = {"seq": seq, "note": note, "target": target}
    retractions = []
    for i, x in enumerate(_list(problems, batch.get("retractions", []), "/retractions")):
        at = pointer("retractions", i)
        if not _members(problems, x, ("seq", "of"), (), at):
            continue
        s = member(x, "seq", at, new_seq)
        of = member(x, "of", at, lambda v, w: record_id(problems, v, w))
        if of is None:
            continue
        if of in contradictions:
            made = contradictions[of]["seq"]
        elif of in records and records[of]["kind"] == "supersession":
            made = records[of]["seq"]
        else:
            problems.append(("unknown-claim", at + "/of"))
            continue
        if s is not None and made is not None and s < made:
            problems.append(("retraction-before-claim", at + "/seq"))
        retractions.append(of)
    taints = _read_taints(problems, batch, member, new_seq, one_of(sources))
    if problems:
        raise BuildError(problems)
    return records, contradictions, retractions, taints


def standing_records(batch):
    """The batch's records, read and checked as standing_facts reads them:
    {id: {seq, kind, target, session, cap, counts}}, each count an integer.
    Raises BuildError."""
    return _read_standing(batch)[0]


def _made(records, contradictions):
    """Every supersession and contradiction of the batch, (id, maker,
    target), in log order."""
    out = [(rid, rid, rec["target"], rec["seq"]) for rid, rec in records.items() if rec["kind"] == "supersession"]
    out += [(cid, c["note"], c["target"], c["seq"]) for cid, c in contradictions.items()]
    return [(i, s, t) for i, s, t, _ in sorted(out, key=lambda m: m[3])]


def standing_facts(batch, reading="default"):
    """The facts the standing set reads for one recount (section 5.2),
    sorted: each supersession and contradiction with its maker and target,
    the makers whose own count is Established or better, taint, the
    person's retractions, and the records whose grade counted and capped is
    Thin. reading is grades.md 4.4's switch; only the default ships. Raises
    BuildError."""
    records, contradictions, retractions, taints = _read_standing(batch)
    facts = set()
    for rid, rec in records.items():
        if rec["kind"] == "supersession":
            facts.add(("supersedes", rid, rec["target"]))
        if _session_tainted(rec, taints):
            facts.add(("tainted", rid))
        if thin_fact(*graded(rec), rec["cap"], reading):
            facts.add(("thin", rid))
    for c in contradictions.values():
        facts.add(("contradicts", c["note"], c["target"]))
    for _, maker, _ in _made(records, contradictions):
        if maker_grade(records[maker]) in ("established", "durable"):
            facts.add(("maker_established", maker))
    for of in retractions:
        if of in contradictions:
            facts.add(("retracted", contradictions[of]["note"], contradictions[of]["target"]))
        else:
            facts.add(("retracted", of, records[of]["target"]))
    return [list(a) for a in sorted(facts)]


def _standing_of(r, rule, head):
    """A supersession's or contradiction's state (section 5.4): its
    candidate's fate in the run's trace, or not-established when the run
    formed no candidate, since every supersession and contradiction gives
    its fact and only its maker's count can be missing."""
    found = [c for st in r.trace for c in st["candidates"] if c["rule"] == rule and c["head"] == list(head)]
    if not found:
        return {"state": "not-established", "by": []}
    if len(found) != 1:
        raise ValueError(f"{rule} has {len(found)} candidates for {head}")
    fate = found[0]["fate"]
    if fate == "held":
        return {"state": "stands", "by": []}
    if fate == "overturned":
        return {"state": "refused", "by": list(found[0]["overturned_by"])}
    raise ValueError(f"the standing set left {head} {fate}")


def standing_decision(cs, batch, r):
    """What a standing run decides (section 5.3): each supersession's and
    contradiction's state, in log order, and each record's standing as
    pneuma-grade's final grade takes it, {cap, demoted, disputed}, by id."""
    records, contradictions, _, _ = _read_standing(batch)
    held = set(r.held())
    out = {"set": {"id": cs.id, "hash": cs.hash}, "supersessions": [], "contradictions": [], "records": []}
    for made, maker, target in _made(records, contradictions):
        if made in records:
            out["supersessions"].append(dict({"supersession": made, "target": target},
                                             **_standing_of(r, "supersession-stands",
                                                            ("supersession_stands", maker, target))))
        else:
            out["contradictions"].append(dict({"contradiction": made, "note": maker, "target": target},
                                              **_standing_of(r, "contradiction-stands",
                                                             ("contradiction_stands", maker, target))))
    for rid in sorted(records):
        out["records"].append({"record": rid, "cap": records[rid]["cap"], "demoted": ("demoted", rid) in held,
                               "disputed": ("disputed", rid) in held})
    return out


def decide_standing(batch, cs=None, why_not=(), reading="default"):
    """The facts, the run and why-not answers, and the decision, for one
    recount of the standing set. Raises BuildError, or reason.RunError for a
    run that concludes nothing."""
    cs = cs or compiled("standing")
    facts = standing_facts(batch, reading)
    r = reason.run(cs, facts)
    out = {"facts": facts, "run": r.to_json()}
    if why_not:
        out["why_not"] = [reason.why_not(r, rule, head) for rule, head in why_not]
    out["decision"] = standing_decision(cs, batch, r)
    return out


# ---------------------------------------------------------------------------
# 6. The recall set


RECALL_BATCH = ("read_seq", "now", "open", "query", "records")
RECALL_QUERY = ("place", "includes", "out_of_scope", "unknown_terms")
RECALL_RECORD = ("id", "seq", "kind", "path", "matched", "written", "grade", "ticks", "erased", "withdrawn",
                 "in_scope", "matches", "verifies")
# A record's result in a recall run (section 6.4), in the order of the
# contract's table.
RESULTS = ("hit", "eligible", "skipped", "out-of-scope")
# pneuma-grade's recall state of a final grade at an age with its fade
# ticks (grades.md, section 5), as the recall set's enum `state` names it:
# a Collapsed record, `never` in recall, is skipped as collapsed, and a
# record `in` recall has no state.
GRADE_STATES = {"never": "collapsed", "rolled-off": "rolled-off", "expired": "expired", "faded": "faded"}
# The modes, the only categories a query's `includes` may name (design 7).
MODES = tuple(range(1, 7))


def decay_windows(rs=None):
    """The decay set's windows, as pneuma-grade's recall state reads them:
    thin_rolloff, disputed_expiry, fade_every and fade_out."""
    params = dict((rs or load("decay")).params)
    return grades.windows({name: params[name][1] for name in grades.WINDOW_NAMES})


def recall_states(grade, age, ticks, matched, erased, withdrawn, w):
    """Every state recall skips a record for (section 6.2): the one its
    final grade, age and fade ticks give under the decay windows, if any;
    unmatched-paste for a paste or an import the log has not matched to a
    captured turn (matched is False; None for any other record); erased;
    and withdrawn. In the order of the set's enum."""
    out = []
    got = GRADE_STATES.get(grades.recall_state(grade, age, ticks, w))
    if got is not None:
        out.append(got)
    if matched is False:
        out.append("unmatched-paste")
    if erased:
        out.append("erased")
    if withdrawn:
        out.append("withdrawn")
    return out


def unknown_place(query, open_set):
    """Whether the query's place or mode is unknown (section 6.2): a place
    that is no category, the core, or a category not open as of the run's
    seq; or an `includes` that is no mode."""
    if query["place"] is not None:
        c = place.parse_category(query["place"])
        if c is None or c == (0,) or not place.is_open(c, place.parse_open(open_set)):
            return True
    if query["includes"] is not None:
        c = place.parse_category(query["includes"])
        if c is None or len(c) != 1 or c[0] not in MODES:
            return True
    return False


def _read_recall(batch):
    """The batch, checked (section 6.1): (read seq, now, open set, query,
    records by id). Raises BuildError with every problem, in reading order:
    the batch's members in RECALL_BATCH's order, each list in its order, and
    within each object its unknown members, then its missing ones, then
    each member's own problems in the contract's order, a problem that
    compares two members coming after both."""
    problems = []
    if not _members(problems, batch, RECALL_BATCH, (), ""):
        raise BuildError(problems)

    def member(value, name, at, read):
        return read(value[name], at + pointer(name)) if name in value else None

    def a_flag(value, at):
        if isinstance(value, bool):
            return value
        problems.append(("bad-input", at))
        return None

    def a_text(value, at):
        if isinstance(value, str):
            return value
        problems.append(("bad-input", at))
        return None

    def up_to_safe(value, at):
        """A period or a tick count: a decimal of at most 2^53 - 1, as
        pneuma-grade counts them (grades.md, section 5)."""
        return decimal_of(problems, value, at)

    def one_of(choices):
        def read_one(value, at):
            if isinstance(value, str) and value in choices:
                return value
            problems.append(("bad-input", at))
            return None
        return read_one

    read = member(batch, "read_seq", "", lambda v, at: seq_of(problems, v, at))
    now = member(batch, "now", "", up_to_safe)
    open_set = open_entries(problems, batch.get("open", []), "/open")
    query = {"place": None, "includes": None, "out_of_scope": False, "unknown_terms": False}
    q = batch.get("query")
    if "query" in batch and _members(problems, q, RECALL_QUERY[2:], RECALL_QUERY[:2], "/query"):
        for name in RECALL_QUERY:
            got = member(q, name, "/query", a_text if name in RECALL_QUERY[:2] else a_flag)
            if got is not None:
                query[name] = got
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
        kind = rec.get("kind") if isinstance(rec, dict) else None
        path = rec.get("path") if isinstance(rec, dict) else None
        if kind == "turn" and path in COPY_PATHS:
            left_out, optional = (), ()
        elif kind == "turn" and path in PATHS:
            left_out, optional = ("matched",), ()
        elif kind == "turn":
            left_out, optional = ("matched",), ("matched",)
        elif kind in MODEL_KINDS:
            left_out, optional = ("path", "matched"), ()
        else:
            left_out, optional = ("path", "matched"), ("path", "matched")
        required = tuple(m for m in RECALL_RECORD if m not in left_out)
        if not _members(problems, rec, required, optional, at):
            continue
        rid = member(rec, "id", at, new_id)
        seq = member(rec, "seq", at, new_seq)
        member(rec, "kind", at, one_of(KINDS))
        path = member(rec, "path", at, one_of(PATHS))
        matched = member(rec, "matched", at, a_flag)
        written = member(rec, "written", at, up_to_safe)
        if None not in (written, now) and written > now:
            # A negative age, which pneuma-grade refuses (reading 40).
            problems.append(("after-read", at + "/written"))
        grade = member(rec, "grade", at, one_of(grades.GRADES))
        ticks = member(rec, "ticks", at, up_to_safe)
        flags = {name: member(rec, name, at, a_flag) for name in RECALL_RECORD[8:]}
        if rid is not None:
            records[rid] = dict({"seq": seq, "path": path, "matched": matched, "written": written,
                                 "grade": grade, "ticks": ticks}, **flags)
    if problems:
        raise BuildError(problems)
    return read, now, open_set, query, records


def recall_records(batch):
    """The batch's records, read and checked as recall_facts reads them:
    {id: {seq, path, matched, written, grade, ticks, erased, withdrawn,
    in_scope, matches, verifies}}, each number an integer. Raises BuildError."""
    return _read_recall(batch)[4]


def recall_facts(batch, decay=None):
    """The facts the recall set reads for one query (section 6.2), sorted:
    each record in the caller's read scope, each state recall skips it for,
    whether the query matches it and whether it verifies, and the query's
    own reasons. Raises BuildError."""
    _, now, open_set, query, records = _read_recall(batch)
    w = decay_windows(decay)
    facts = set()
    for rid, rec in records.items():
        if rec["in_scope"]:
            facts.add(("in_scope", rid))
        for state in recall_states(rec["grade"], now - rec["written"], rec["ticks"], rec["matched"],
                                   rec["erased"], rec["withdrawn"], w):
            facts.add(("state", rid, state))
        if rec["matches"]:
            facts.add(("matches", rid))
        if rec["verifies"]:
            facts.add(("verified", rid))
    if query["out_of_scope"]:
        facts.add(("out_of_scope",))
    if unknown_place(query, open_set):
        facts.add(("unknown_place",))
    if query["unknown_terms"]:
        facts.add(("unknown_terms",))
    return [list(a) for a in sorted(facts)]


def result_of(r, rid):
    """A record's result (section 6.4): from the candidate of `eligible` for
    it, out-of-scope when the run formed none, since only `in_scope` can be
    missing from that rule's body; skipped, with every skip reason that
    matched, when it was overturned; otherwise a hit when the run holds
    hit(r), and eligible when it does not."""
    found = [c for st in r.trace for c in st["candidates"]
             if c["rule"] == "eligible" and c["head"] == ["eligible", rid]]
    if not found:
        return {"result": "out-of-scope", "by": []}
    if len(found) != 1:
        raise ValueError(f"eligible has {len(found)} candidates for {rid}")
    fate = found[0]["fate"]
    if fate == "overturned":
        return {"result": "skipped", "by": list(found[0]["overturned_by"])}
    if fate != "held":
        raise ValueError(f"the recall set left eligible({rid}) {fate}")
    return {"result": "hit" if ("hit", rid) in set(r.held()) else "eligible", "by": []}


def abstain_of(r):
    """The query's abstain reason and every reason that applied (section
    6.3): the one `abstain` atom the run holds, or None when a hit survives;
    and each reason with a candidate the run did not overturn, the held one
    first and the rest by how many rivals outrank each, so the list follows
    the set's outranking data and no order is written here."""
    held = [a[1] for a in r.held() if a[0] == "abstain"]
    if len(held) > 1:
        raise ValueError(f"the recall set held {len(held)} abstain reasons")
    live = [c for st in r.trace for c in st["candidates"]
            if c["head"][0] == "abstain" and c["fate"] in ("held", "outranked")]
    if not held:
        if live:
            raise ValueError("an abstain reason applied, yet none held")
        return None, []
    rank = {}
    for c in live:
        # A reason's candidates share their head's fate: none-verified has
        # one per eligible match.
        n = len(c.get("outranked_by", []))
        if rank.setdefault(c["head"][1], n) != n:
            raise ValueError(f"{c['head'][1]}'s candidates are ranked apart")
    ranked = sorted(rank, key=rank.get)
    if [rank[x] for x in ranked] != list(range(len(ranked))) or ranked[0] != held[0]:
        raise ValueError(f"the abstain reasons that applied are not in one order: {rank}")
    return held[0], ranked


def recall_decision(cs, batch, r):
    """What a recall run decides (section 6.3): each record's result, by
    id, and the query's abstain reason with every reason that applied."""
    records = recall_records(batch)
    abstain, reasons = abstain_of(r)
    return {"set": {"id": cs.id, "hash": cs.hash},
            "records": [dict({"record": rid}, **result_of(r, rid)) for rid in sorted(records)],
            "abstain": abstain, "reasons": reasons}


def decide_recall(batch, cs=None, why_not=()):
    """The facts, the run and why-not answers, and the decision, for one
    query of the recall set. Raises BuildError, or reason.RunError for a run
    that concludes nothing."""
    cs = cs or compiled("recall")
    facts = recall_facts(batch)
    r = reason.run(cs, facts)
    out = {"facts": facts, "run": r.to_json()}
    if why_not:
        out["why_not"] = [reason.why_not(r, rule, head) for rule, head in why_not]
    out["decision"] = recall_decision(cs, batch, r)
    return out


# ---------------------------------------------------------------------------
# 7. The links set


LINKS_BATCH = ("read_seq", "records", "links", "moves", "proposed", "uses", "joint_uses", "taints")
LINKS_RECORD = ("id", "seq", "kind", "place", "session")
# A link event's state, as the profile's `link` kind names it.
LINK_EVENTS = ("confirmed", "proposed", "retired")
# A pair's state after a links run (section 7.4), in the order of the
# contract's table.
LINK_STATES = ("confirmed", "refused", "proposed", "retired")
# The shared-category depth from which two places share a kind: their block
# and their first kind slot (design 5, "Confirming links"; design 7).
KIND_DEPTH = 2


def shared_depth(a, b):
    """The shared-category depth of two places (design 7): for two different
    paths, the number of leading slots they share, 0 or 1 or 2; for one
    path, all the slots it has. Each place is a category as place.md writes
    it, never the core."""
    x, y = place.parse_place(a), place.parse_place(b)
    if x == y:
        return len(x)
    n = 0
    for p, q in zip(x, y):
        if p != q:
            break
        n += 1
    return n


def _read_links(batch):
    """The batch, checked (section 7.1): (records by id, the latest link
    event of each pair, moves, proposed pairs, uses, joint uses, taints),
    each pair (lower, higher) by the bytes of the ids. Raises BuildError
    with every problem, in reading order: the batch's members in
    LINKS_BATCH's order, each list in its order, and within each object its
    unknown members, then its missing ones, then each member's own problems
    in the contract's order, a problem that compares two entries coming
    after both."""
    sources = tool_kinds(_evidence_set()) + [RECEIVED, FLAG]
    problems = []
    if not _members(problems, batch, LINKS_BATCH, (), ""):
        raise BuildError(problems)

    def member(value, name, at, read):
        return read(value[name], at + pointer(name)) if name in value else None

    read = member(batch, "read_seq", "", lambda v, at: seq_of(problems, v, at))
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

    def one_of(choices):
        def read_one(value, at):
            if isinstance(value, str) and value in choices:
                return value
            problems.append(("bad-input", at))
            return None
        return read_one

    records = {}
    for i, rec in enumerate(_list(problems, batch.get("records", []), "/records")):
        at = pointer("records", i)
        kind = rec.get("kind") if isinstance(rec, dict) else None
        optional = () if kind == "turn" else LINKS_RECORD[4:]
        required = tuple(m for m in LINKS_RECORD if m not in optional)
        if not _members(problems, rec, required, optional, at):
            continue
        rid = member(rec, "id", at, new_id)
        seq = member(rec, "seq", at, new_seq)
        kind = member(rec, "kind", at, one_of(KINDS))
        where = member(rec, "place", at, lambda v, w: a_place(problems, v, w))
        session = member(rec, "session", at, lambda v, w: session_key(problems, v, w))
        if rid is not None:
            records[rid] = {"seq": seq, "kind": kind, "place": where, "session": session}

    def known(value, at):
        rid = record_id(problems, value, at)
        if rid is not None and rid not in records:
            problems.append(("unknown-record", at))
            return None
        return rid

    def a_pair(value, at):
        """Two records of the batch in either order, as (lower, higher), or
        None."""
        if not isinstance(value, list) or len(value) != 2:
            problems.append(("bad-input", at))
            return None
        x, y = (known(v, at + pointer(j)) for j, v in enumerate(value))
        if None in (x, y):
            return None
        if x == y:
            problems.append(("bad-input", at + "/1"))
            return None
        return (x, y) if x < y else (y, x)

    links = {}
    for i, e in enumerate(_list(problems, batch.get("links", []), "/links")):
        at = pointer("links", i)
        if not _members(problems, e, ("records", "seq", "state"), (), at):
            continue
        pair = member(e, "records", at, a_pair)
        seq = member(e, "seq", at, new_seq)
        state = member(e, "state", at, one_of(LINK_EVENTS))
        if pair is not None and pair in links:
            problems.append(("bad-input", at + "/records"))
            continue
        if None not in (pair, seq, state):
            links[pair] = (seq, state)
    moves = []
    for i, m in enumerate(_list(problems, batch.get("moves", []), "/moves")):
        at = pointer("moves", i)
        if not _members(problems, m, ("record", "seq"), (), at):
            continue
        r = member(m, "record", at, known)
        seq = member(m, "seq", at, new_seq)
        if None not in (r, seq):
            moves.append((r, seq))
    proposed = []
    for i, p in enumerate(_list(problems, batch.get("proposed", []), "/proposed")):
        at = pointer("proposed", i)
        pair = a_pair(p, at)
        if pair is None:
            continue
        if pair in proposed or links.get(pair, (None, None))[1] == "confirmed":
            # Proposed twice, or a link in force: the builder proposes a
            # moved link in force again itself (section 7.2).
            problems.append(("bad-input", at))
            continue
        proposed.append(pair)
    uses = []
    for i, u in enumerate(_list(problems, batch.get("uses", []), "/uses")):
        at = pointer("uses", i)
        if not _members(problems, u, ("reply", "record"), (), at):
            continue
        x = member(u, "reply", at, known)
        y = member(u, "record", at, known)
        if x is not None and x == y:
            problems.append(("bad-input", at + "/record"))
            continue
        if None in (x, y):
            continue
        if (x, y) in uses:
            problems.append(("bad-input", at))
            continue
        uses.append((x, y))
    joint = []
    for i, j in enumerate(_list(problems, batch.get("joint_uses", []), "/joint_uses")):
        at = pointer("joint_uses", i)
        if not _members(problems, j, ("seq", "records"), (), at):
            continue
        member(j, "seq", at, new_seq)
        if "records" not in j:
            continue
        group = []
        for k, x in enumerate(_list(problems, j["records"], at + "/records")):
            got = known(x, at + pointer("records", k))
            if got is None:
                continue
            if got in group:
                problems.append(("bad-input", at + pointer("records", k)))
                continue
            group.append(got)
        if isinstance(j["records"], list) and len(j["records"]) < 2:
            problems.append(("bad-input", at + "/records"))
        joint.append(group)
    taints = _read_taints(problems, batch, member, new_seq, one_of(sources))
    if problems:
        raise BuildError(problems)
    return records, links, moves, proposed, uses, joint, taints


def _moved(links, moves):
    """The pairs one of whose records moved after the pair's latest link
    event, whatever its state."""
    return {pair for pair, (seq, _) in links.items() if any(r in pair and s > seq for r, s in moves)}


def _proposals(links, moves, proposed):
    """The pairs a run decides (section 7.2): those plain code proposed, and
    each link in force one of whose records moved since it was confirmed,
    proposed again with its current facts (reason.md, reading 51)."""
    again = {pair for pair in _moved(links, moves) if links[pair][1] == "confirmed"}
    return sorted(set(proposed) | again)


def links_facts(batch):
    """The facts the links set reads for one idle-pass batch (section 7.2),
    sorted, each pair with the lower record id first: the pairs proposed,
    the verified uses between records, the joint uses and shared kinds of
    the pairs proposed, the links in force and the pairs that moved, taint
    and the author. Raises BuildError."""
    records, links, moves, proposed, uses, joint, taints = _read_links(batch)
    facts = set()
    for rid, rec in records.items():
        if rec["kind"] in MODEL_KINDS:
            facts.add(("model_written", rid))
        if _session_tainted(rec, taints):
            facts.add(("tainted", rid))
    decided = _proposals(links, moves, proposed)
    for pair in decided:
        facts.add(("proposed",) + pair)
        if shared_depth(records[pair[0]]["place"], records[pair[1]]["place"]) >= KIND_DEPTH:
            facts.add(("shared_kind",) + pair)
    for pair, (_, state) in links.items():
        if state == "confirmed":
            facts.add(("in_force",) + pair)
    for pair in _moved(links, moves):
        facts.add(("moved",) + pair)
    for x, y in uses:
        facts.add(("verified_between",) + tuple(sorted((x, y))) + (x,))
    for group in map(set, joint):
        facts.update(("joint_use",) + pair for pair in decided if set(pair) <= group)
    return [list(a) for a in sorted(facts)]


def link_state(r, pair):
    """A pair's state (section 7.4): confirmed, by the rules whose
    candidates held, when the run holds confirmed(a, b); retired, by the
    rule that held, when it holds retired(a, b); else refused, by every
    overturn condition that matched, when every candidate of a confirming
    rule was overturned; else proposed, no rule having formed a
    candidate."""
    held = set(r.held())
    found = {}
    for st in r.trace:
        for c in st["candidates"]:
            if c["head"][1:] == list(pair):
                found.setdefault(c["head"][0], []).append(c)
    for head, state in (("confirmed", "confirmed"), ("retired", "retired")):
        if (head,) + tuple(pair) in held:
            return {"state": state, "by": sorted({c["rule"] for c in found[head] if c["fate"] == "held"})}
    if found.get("retired"):
        raise ValueError(f"the links set left retired{pair} unheld")
    tried = found.get("confirmed", [])
    if any(c["fate"] != "overturned" for c in tried):
        raise ValueError(f"the links set left confirmed{pair} {[c['fate'] for c in tried]}")
    if tried:
        return {"state": "refused", "by": sorted({o for c in tried for o in c["overturned_by"]})}
    return {"state": "proposed", "by": []}


def links_decision(cs, batch, r):
    """What a links run decides (section 7.3): for each pair it decides, by
    pair, its state and the ids that decided it."""
    _, links, moves, proposed, _, _, _ = _read_links(batch)
    return {"set": {"id": cs.id, "hash": cs.hash},
            "links": [dict({"pair": list(pair)}, **link_state(r, pair))
                      for pair in _proposals(links, moves, proposed)]}


def decide_links(batch, cs=None, why_not=()):
    """The facts, the run and why-not answers, and the decision, for one
    idle-pass batch of the links set. Raises BuildError, or reason.RunError
    for a run that concludes nothing."""
    cs = cs or compiled("links")
    facts = links_facts(batch)
    r = reason.run(cs, facts)
    out = {"facts": facts, "run": r.to_json()}
    if why_not:
        out["why_not"] = [reason.why_not(r, rule, head) for rule, head in why_not]
    out["decision"] = links_decision(cs, batch, r)
    return out
