"""The log folded as of a seq, in Python (docs/contracts/state.md).

Standard library only: no clock or network access, and no floating point.
The only files it reads are the six shipped sets under rules/, which
Shipped loads through tools/ref/decide.py, and the 25 schema files under
schemas/pneuma/, which tools/ref/profile.py reads each time the fold checks
or seals a record: an item it takes or an event it lists. This is the
reference that spikes/vectors/state/ comes from; pneuma-state (foundation
step F3.5b) is the second implementation, which folds the same logs and
lists the same events. It counts each record's items from logged facts
(design 5, "What each factor counts"), builds the batches
tools/ref/decide.py's builders read, runs the shipped sets through them,
and keeps each record's grade history, standing, place in force and links.
Section numbers below are the contract's.

    Shipped(root, reading)     the six shipped sets, compiled, with the decay
                               windows and question 5's sixth reading (2)
    State(shipped)             an empty fold (2)
    State.apply(item)          one log item, in seq order, or StateError (3)
    State.as_of(log, at)       a fold of a log's items up to a seq (2)
    State.record(id)           a record's view as of the fold's seq (4, 5)
    State.made()               each supersession's and contradiction's
                               state as of the fold's seq (6)
    State.due_events(now)      the events due as of the fold's seq (7)
    StateError, ERRORS         an item or a call the fold refuses (3)

A log item is {seq, received_at, id, record}: CER's seq and received_at,
the record as tools/ref/profile.py carries it, and its id from seal. Every
check is explicit, never `assert`, so `python3 -O` keeps them.
"""

import json
from collections import namedtuple

from . import ROOT, decide, grades, profile

# The kinds of record that carry a grade (section 4.1): a captured turn
# and the three a model writes.
GRADED = decide.KINDS
MODEL_KINDS = decide.MODEL_KINDS
COPY_PATHS = decide.COPY_PATHS
# A turn's provenance, all five labels for its one intact item (design 5).
PROVENANCE = ("actor", "client", "model", "prompt-origin", "turn-id")
# Each factor's items by name, in the order a view lists them (section 4.2).
LINKED = ("prompt", "previous-turn", "turn-id", "citation", "later-citation", "link")
CONSTRAINT = ("display-witness", "witness", "quoted-citation", "quote-constraint")
ADAPTATION = decide.ADAPTATION
FACTORS = {"linked": LINKED, "constraint": CONSTRAINT, "adaptation": ADAPTATION}
# A grade event's names (profile.md, the grade kind), split as section 7
# writes them: lineage events follow a change of grade, age events time.
LINEAGE = ("written", "promoted", "demoted", "marked-disputed", "restored")
AGE = ("fade-tick", "rolled-off", "expired", "faded")
# The recall states an age event is written for, by the state's name.
OUT = ("rolled-off", "expired", "faded")
# A link event's because, from the rule that decided it (decide.md,
# reading 62).
BECAUSE = {"confirm-by-quote": "verified-quote", "confirm-by-joint-use": "joint-use",
           "confirm-by-shared-kind": "shared-kind", "retire-after-move": "moved"}
# The check events that record a use, by the evidence set's `how`.
USES = {"quote-match": "quote", "id-match": "id"}
# A taint event's source for a model's flag, and the person's act that
# clears a record's taint (decide contract, section 4.1).
FLAG = decide.FLAG
CLEARED = "taint-cleared"
# The person's acts that take a record out of what is served and put it
# back (design 6, "Withdrawal and erasure"). Neither counts (reading 58).
WITHDRAW, RESTORE = "withdraw", "restore"
# The acts that count adaptation items, each once per record per UTC day.
COUNTED_ACTS = ("copy", "attach", "reuse")
# What the fold refuses (section 3.2), in the order of the contract's table.
ERRORS = ("seq-order", "bad-record", "unknown-record", "outside-batch", "refused-batch", "run-failed", "bad-period")
# The fields of each kind that name earlier records, with the kinds each
# may name (section 3.1). "subject" is the record a record-subject kind
# names; a pair subject names two.
CLAIMED = GRADED + ("place-claim", "supersession", "contradiction")
REFERENCES = {
    "next-prompt": (("subject", GRADED), ("inline.prompt", ("prompt",))),
    "witness": (("subject", ("turn",)), ("inline.copy", ("turn",))),
    "check": (("subject", GRADED), ("inline.record", GRADED)),
    "act": (("subject", GRADED), ("inline.with", GRADED)),
    "place-claim": (("subject", GRADED),),
    "retraction": (("subject", ("place-claim", "supersession", "contradiction")),),
    "contradiction": (("subject", GRADED), ("inline.note", ("note",))),
    "supersession": (("data.target", GRADED),),
    "grade": (("subject", GRADED),),
    "link": (("pair", GRADED),),
    "fold": (("subject", GRADED), ("inline.versions", GRADED), ("inline.carried", GRADED)),
    "erasure": (("subject", GRADED + ("prompt",)),),
    "erasure-reapplied": (("subject", ("erasure",)),),
    "taint": (("inline.record", GRADED),),
}
AGENT = "agent:"
ENGINE = [profile.ENGINE]

Item = namedtuple("Item", "seq time received id record batch")


class StateError(ValueError):
    """An item the fold refuses, which it then leaves out, or a call it
    refuses: code, one of ERRORS; the item's seq; and what was wrong."""

    def __init__(self, code, seq=None, detail=""):
        if code not in ERRORS:
            raise ValueError(f"{code!r} is not a state error")
        super().__init__(f"{code} at seq {seq}: {detail}" if seq is not None else f"{code}: {detail}")
        self.code, self.seq, self.detail = code, seq, detail

    def json(self):
        out = {"code": self.code}
        if self.seq is not None:
            out["seq"] = str(self.seq)
        return out


class Shipped:
    """The shipped sets the fold runs, compiled, the decay set's windows,
    and question 5's sixth reading (grades.md, section 4.4): reading 6,
    the owner's decision, unless a test names another. Runs are kept by
    their batch, so a fold that asks the same of a set twice runs it
    once."""

    def __init__(self, root=ROOT, reading="default", without=None):
        if reading not in decide.READINGS:
            raise ValueError(f"{reading!r} is not one of {decide.READINGS}")
        if without is not None and without not in LINKED + CONSTRAINT + ADAPTATION:
            raise ValueError(f"{without!r} is not an item")
        # The removal seam (section 10): an item the fold never counts.
        self.without = without
        self.sets = {name: decide.compiled(name, root) for name in decide.SETS}
        self.windows = decide.decay_windows(self.sets["decay"].rs)
        # The evidence set's day_secs is the day of "once per record per
        # day", which the fold counts by the profile's day_of: a set whose
        # day is another is refused, never read two ways (decide.md,
        # reading 69).
        day = dict(self.sets["evidence"].rs.params).get("day_secs")
        if day != ("integer", profile.DAY_SECS):
            raise ValueError(f"the evidence set's day_secs is {day!r}, not the profile's {profile.DAY_SECS}")
        self.reading = reading
        self._runs = {}

    def stamp_rules(self, names):
        """The run stamp's rules: each set's {set, hash}, in a set's order."""
        return sorted(({"set": self.sets[n].id, "hash": self.sets[n].hash} for n in names), key=profile._order_key)

    def run(self, name, batch, seq):
        """One set's run over one batch, through decide.py's builder: its
        output, {facts, run, decision}. A batch the builder refuses is
        refused-batch, a run that fails run-failed, both at seq."""
        key = (name, json.dumps(batch, sort_keys=True))
        if key not in self._runs:
            cs = self.sets[name]
            try:
                if name == "standing":
                    got = decide.decide_standing(batch, cs, reading=self.reading)
                else:
                    got = getattr(decide, f"decide_{name}")(batch, cs)
            except decide.BuildError as err:
                got = StateError("refused-batch", seq, f"the {name} set's builder: {err}")
            except decide.reason.RunError as err:
                got = StateError("run-failed", seq, f"the {name} set: {err.args[0]}")
            self._runs[key] = got
        got = self._runs[key]
        if isinstance(got, StateError):
            raise StateError(got.code, seq, got.detail)
        return got


def held_rules(run, atom):
    """The rules whose candidates held an atom in a run's trace, sorted."""
    return sorted({c["rule"] for st in run["trace"] for c in st["candidates"]
                   if c["head"] == list(atom) and c["fate"] == "held"})


def _decimal(value):
    if not isinstance(value, str) or not decide.DECIMAL.fullmatch(value) or len(value) > decide.SAFE_DIGITS:
        return None
    n = int(value)
    return n if n <= grades.SAFE_INT else None


def _field(rec, path):
    """The ids a reference field names, as a list."""
    if path == "subject":
        return [rec["subject"]["key"]]
    if path == "pair":
        return rec["subject"]["key"].split(",")
    where, name = path.split(".")
    value = (rec["content"].get("inline") or {}) if where == "inline" else rec["data"]
    value = value.get(name, [])
    return value if isinstance(value, list) else [value]


def _str(n):
    return str(n)


class State:
    """The log folded as of a seq (section 2)."""

    def __init__(self, shipped=None):
        self.shipped = shipped or Shipped()
        self.items = []
        self.by_id = {}
        self.batches = []  # [first seq, last seq, received_at text]
        self.timeline = {}  # record -> [(period, final grade)], one per change
        self.moves = []  # (record, seq): its place in force changed
        self._derived = None

    # ------------------------------------------------------------------
    # 2. Folding

    @classmethod
    def as_of(cls, log, at, shipped=None):
        """The fold of log's items with seq up to at, one at a time."""
        state = cls(shipped)
        for item in log:
            if _decimal(item.get("seq")) is not None and _decimal(item["seq"]) > at:
                break
            state.apply(item)
        return state

    @property
    def head(self):
        return self.items[-1].seq if self.items else 0

    def head_period(self):
        return profile.period_of(self.items[-1].time) if self.items else None

    # ------------------------------------------------------------------
    # 3. One item

    def apply(self, item, own=False):
        """Fold one log item, the next in seq order. Raises StateError and
        leaves the fold as it was. With own, the item opens a write batch
        whatever its received_at: only a relink's recount asks for it
        (section 7.4)."""
        item, joins = self._read(item, own)
        saved = ([list(b) for b in self.batches], {k: list(v) for k, v in self.timeline.items()},
                 list(self.moves), self._derived)
        if joins:
            self.batches[-1][1] = item.seq
        else:
            self.batches.append([item.seq, item.seq, item.received])
        self.items.append(item)
        self.by_id[item.id] = item
        try:
            self._commit(self._derive())
        except StateError:
            self.items.pop()
            del self.by_id[item.id]
            self.batches, self.timeline, self.moves, self._derived = saved
            raise

    def _read(self, item, own=False):
        """A log item, checked (section 3.1): (the Item, whether it joins
        the write batch of the item before it). Changes nothing."""
        if not isinstance(item, dict) or set(item) != {"seq", "received_at", "id", "record"}:
            raise StateError("bad-record", None, "an item is {seq, received_at, id, record}")
        seq = _decimal(item["seq"])
        # Any seq after the head: a vault's fact log skips the seqs of CER's
        # own lines, its genesis and checkpoints (reading 54).
        if seq is None or seq <= self.head:
            raise StateError("seq-order", seq, f"the seq is not after {self.head}")
        try:
            time = profile.parse_at(item["received_at"])
        except (ValueError, TypeError, profile.ProfileError):
            raise StateError("bad-record", seq, "received_at is no CER time") from None
        # A time before 1970 has a period below 0, which no profile datum
        # holds, so no event due there could be written (reading 53).
        if time < (0, 0):
            raise StateError("bad-record", seq, "received_at is before 1970")
        if self.items and time < self.items[-1].time:
            raise StateError("seq-order", seq, "received before the item before it")
        rec = item["record"]
        try:
            obj = profile.to_object(rec)
            found = profile.check(obj)
            rid, _ = profile.sealed(obj)
        except (KeyError, TypeError, AttributeError, profile.ProfileError) as err:
            raise StateError("bad-record", seq, f"not a pneuma/0 record: {err}") from None
        if found:
            raise StateError("bad-record", seq, f"the profile check finds {found}")
        if rid != item["id"] or rid in self.by_id:
            raise StateError("bad-record", seq, "the id is not the record's, or is logged already")
        for path, kinds in REFERENCES.get(rec["kind"], ()):
            for named in _field(rec, path):
                got = self.by_id.get(named)
                if got is None or got.record["kind"] not in kinds:
                    raise StateError("unknown-record", seq, f"{path} names {named}, no logged {'/'.join(kinds)}")
        if rec["kind"] == "place-claim" and rec["actor"]["kind"] != "service" and not any(
                i.record["actor"]["kind"] == "service" and i.record["subject"]["key"] == rec["subject"]["key"]
                for i in self._of("place-claim")):
            raise StateError("unknown-record", seq,
                             f"subject names {rec['subject']['key']}, whose stored default is not logged")
        joins = not own and bool(self.batches) and self.batches[-1][2] == item["received_at"]
        batch = len(self.batches) - 1 if joins else len(self.batches)
        if rec["kind"] == "check" and rec["content"]["inline"]["check"] in USES:
            if not rec["content"]["inline"]["record"]:
                raise StateError("unknown-record", seq, "a use names no used record")
            if self.by_id[rec["subject"]["key"]].batch != batch:
                raise StateError("outside-batch", seq, "a use's reply is no record of the use's write batch")
        if rec["kind"] == "witness":
            pair = {rec["subject"]["key"], rec["content"]["inline"]["copy"]}
            if len(pair) == 2 and all(self.by_id[t].batch != batch for t in pair):
                raise StateError("outside-batch", seq, "neither turn a witness joins is of its write batch")
        return Item(seq, time, item["received_at"], rid, rec, batch), joins

    # ------------------------------------------------------------------
    # The records, by kind

    def _of(self, *kinds):
        return [i for i in self.items if i.record["kind"] in kinds]

    def _info(self, i):
        """A graded record's own fields (section 4.1)."""
        rec, data = i.record, i.record["data"]
        model = rec["kind"] in MODEL_KINDS
        actor = rec["actor"]["id"]
        return {
            "id": i.id, "seq": i.seq, "kind": rec["kind"], "batch": i.batch,
            "written": profile.period_of(i.time),
            "session": actor[len(AGENT):] if model and actor.startswith(AGENT) else data.get("session"),
            "scope": data.get("scope"), "client": data.get("client"), "turn": data.get("turn"),
            "path": None if model else data["path"], "labels": data.get("labels", []),
            "prompt": data.get("prompt", []), "previous": data.get("previous", []), "target": data.get("target"),
        }

    def _batch_end(self, b):
        return self.batches[b][1]

    # ------------------------------------------------------------------
    # 4. The derived state as of the head

    def _derive(self):
        s = self.head
        recs = {i.id: self._info(i) for i in self._of(*GRADED)}
        groups = self._groups(recs)
        evidence = self._evidence(recs, groups)
        links = self._links_in_force()
        items, matched = self._items(recs, groups, evidence, links)
        places = {rid: self._place(rid, recs[rid]) for rid in recs}
        counts = {rid: self._counts(recs[rid], items[rid]) for rid in recs}
        caps = {rid: self._cap(recs[rid], items[rid]) for rid in recs}
        standing, made, standing_run = self._standing(recs, counts, caps)
        finals = {}
        for rid in recs:
            c = counts[rid]
            lv = grades.levels({"intact": c["intact"], "linked": c["linked"], "constraint": c["constraint"],
                                "adaptation": c["adaptation"]})
            flags = standing.get(rid, {"demoted": False, "disputed": False})
            finals[rid] = dict(grades.final_grade(grades.counted_grade(lv), {"cap": caps[rid], **flags}),
                               levels=lv, demoted=flags["demoted"], disputed=flags["disputed"])
        cleared = {rid for rid, _ in self._cleared()}
        tainted = {rid for rid, r in recs.items() if self._tainted(r, cleared)}
        erased = set(self._erased())
        return {"seq": s, "recs": recs, "groups": groups, "evidence": evidence, "links": links, "items": items,
                "matched": matched, "places": places, "counts": counts, "caps": caps, "finals": finals,
                "made": made, "standing_run": standing_run, "tainted": tainted, "erased": erased,
                "withdrawn": self._withdrawn()}

    def _commit(self, d):
        """Keep what folding one item at a time needs of the seq before:
        each record's grade as each change came, and each move."""
        period = profile.period_of(self.items[-1].time)
        for rid, f in d["finals"].items():
            line = self.timeline.setdefault(rid, [])
            if not line or line[-1][1] != f["grade"]:
                line.append((period, f["grade"]))
        before = self._derived["places"] if self._derived else {}
        for rid, p in d["places"].items():
            old = before.get(rid)
            if old is not None and p is not None and old["place"] != p["place"]:
                self.moves.append((rid, self.head))
        self._derived = d

    # 4.1 Taint

    def _taints(self, upto=None):
        """Every taint event up to seq upto, or all of them, as a batch
        lists them: a model's flag with `from`, the seq of the turn it
        flagged, or its own seq when it names none (decide contract,
        section 4.1)."""
        out = []
        for i in self._of("taint"):
            if upto is not None and i.seq > upto:
                continue
            inline = i.record["content"]["inline"]
            t = {"session": i.record["subject"]["key"], "seq": _str(i.seq), "source": inline["source"]}
            if inline["source"] == FLAG:
                t["from"] = _str(self.by_id[inline["record"][0]].seq if inline["record"] else i.seq)
            out.append(t)
        return out

    def _cleared(self, upto=None):
        """The person's clearings of a record's taint up to seq upto, or all
        of them: (record, seq) each."""
        return [(i.record["subject"]["key"], i.seq) for i in self._of("act")
                if i.record["content"]["inline"]["act"] == CLEARED and (upto is None or i.seq <= upto)]

    def _tainted(self, r, cleared):
        """Whether a record is tainted as of the head: its session's taint
        reaches it, from an earlier taint event or a flag of it or of an
        earlier turn, and the person has not cleared it (design 7,
        "Taint")."""
        if r["session"] is None or r["id"] in cleared:
            return False
        for t in self._taints():
            if t["session"] != r["session"]:
                continue
            if int(t["from"]) <= r["seq"] if "from" in t else int(t["seq"]) < r["seq"]:
                return True
        return False

    # 4.2 Copy groups

    def _groups(self, recs, upto=None):
        """Each turn's copy group as of the head, or of seq upto: the turns
        the witness events join, a display witness (a record's own) left
        out."""
        parent = {}

        def root(x):
            while parent.get(x, x) != x:
                x = parent[x]
            return x

        for i in self._of("witness"):
            a, b = i.record["subject"]["key"], i.record["content"]["inline"]["copy"]
            if a != b and (upto is None or i.seq <= upto):
                ra, rb = root(a), root(b)
                if ra != rb:
                    parent[max(ra, rb)] = min(ra, rb)
                parent.setdefault(a, a)
                parent.setdefault(b, b)
        out = {}
        for x in parent:
            out.setdefault(root(x), []).append(x)
        return {x: sorted(g, key=lambda v: recs[v]["seq"]) for g in out.values() for x in g}

    # 4.3 The evidence set, one batch per write batch

    def _evidence(self, recs, groups):
        """Each write batch's evidence decision, as of the head: {batch
        index: (read seq, decision)} for every batch with a use or a copy to
        decide."""
        out = {}
        counted = []
        for b, (first, last, _) in enumerate(self.batches):
            own = [rid for rid, r in recs.items() if r["batch"] == b]
            if not own:
                continue
            batch = self._evidence_batch(b, own, recs, groups, counted)
            if batch is None:
                continue
            got = self.shipped.run("evidence", batch, last)["decision"]
            out[b] = (int(batch["read_seq"]), got)
            family = self._families(last)
            for u in got["uses"]:
                if u["later_citation"]["state"] == "admitted":
                    entry = (u["record"], family(recs[u["reply"]]["session"]))
                    if entry[1] is not None and entry not in counted:
                        counted.append(entry)
        return out

    def _families(self, upto):
        """Each session's family as of seq upto (section 4.3, reading 56):
        the oldest session its chain of parents reaches, each step a session
        record's parent, the first record of each session key. The chain
        stops at a session whose record names no parent, or whose parent has
        no record; when it comes back to a session it passed, the session's
        parent is treated as not given and it is its own family."""
        known = {}
        for i in self._of("session"):
            if i.seq <= upto:
                known.setdefault(i.record["subject"]["key"], i.record["content"]["inline"])

        def family(s):
            if s is None:
                return None
            cur, passed = s, {s}
            while True:
                inline = known.get(cur)
                if inline is None or inline["how"] == "not-given" or not inline["parent"]:
                    return cur
                p = inline["parent"][0]
                if p not in known:
                    return cur
                if p in passed:
                    return s
                passed.add(p)
                cur = p
        return family

    def _erased(self):
        """Each erased record with the seq of its first erasure."""
        out = {}
        for i in self._of("erasure"):
            out.setdefault(i.record["subject"]["key"], i.seq)
        return out

    def _withdrawn(self):
        """The records withdrawn as of the head: each whose latest
        withdrawal or restore, by seq, is a withdrawal (reading 58)."""
        latest = {}
        for i in self._of("act"):
            act = i.record["content"]["inline"]["act"]
            if act in (WITHDRAW, RESTORE):
                latest[i.record["subject"]["key"]] = act
        return {rid for rid, act in latest.items() if act == WITHDRAW}

    def _evidence_batch(self, b, own, recs, groups, counted):
        first, last, _ = self.batches[b]
        here = [i for i in self.items if i.batch == b]
        gone = {rid for rid, seq in self._erased().items() if seq < first}
        uses = []
        for i in here:
            inline = i.record["content"]["inline"] if i.record["kind"] == "check" else None
            if inline and inline["check"] in USES and inline["record"][0] not in gone:
                uses.append({"reply": i.record["subject"]["key"], "record": inline["record"][0],
                             "how": USES[inline["check"]]})
        verifies = {i.record["subject"]["key"] for i in here
                    if i.record["kind"] == "check" and i.record["content"]["inline"]["check"] == "verified"}
        copies, seen = [], set()
        groups = self._groups(recs, last)
        for rid in own:
            g = [v for v in groups.get(rid, []) if v not in gone]
            if not g or g[0] in seen:
                continue
            seen.add(g[0])
            mine = [{"id": v, "seq": recs[v]["seq"], "path": recs[v]["path"]} for v in g if recs[v]["batch"] == b]
            log = [{"id": v, "seq": recs[v]["seq"], "path": recs[v]["path"]} for v in g if recs[v]["batch"] < b]
            if log or len(mine) > 1:
                copies.append(decide.copy_group(mine, log))
        if not uses and not copies:
            return None
        named = {u["record"] for u in uses} | {v for g in copies for v in g}
        family = self._families(last)

        def entry(rid):
            r = recs[rid]
            out = {"id": rid, "seq": _str(r["seq"]), "kind": r["kind"], "verifies": rid in verifies}
            if r["path"] is not None:
                out["path"] = r["path"]
            if r["session"] is not None:
                out["session"] = r["session"]
                if family(r["session"]) != r["session"]:
                    out["family"] = family(r["session"])
            return out

        records = [entry(rid) for rid in own]
        earlier = [entry(rid) for rid in sorted(named - set(own), key=lambda v: recs[v]["seq"])]
        known = set(own) | named
        return {"read_seq": _str(last), "records": records, "earlier": earlier, "uses": uses, "copies": copies,
                "counted": [{"record": y, "session": s} for y, s in counted if y in known],
                "taints": self._taints(last),
                "cleared": [{"record": x, "seq": _str(seq)} for x, seq in self._cleared(last) if x in known]}

    # 4.4 Links in force

    def _links_in_force(self):
        """Each pair's latest link event: {pair: (seq, state, id)}."""
        out = {}
        for i in self._of("link"):
            a, b = i.record["subject"]["key"].split(",")
            out[(a, b)] = (i.seq, i.record["content"]["inline"]["state"], i.id, i.record["at"])
        return out

    # 4.5 Items

    def _items(self, recs, groups, evidence, links):
        """Every record's items as of the head, each (name, seq): the seq of
        the fact that gives it (section 4.2). And each paste's or import's
        match."""
        items = {rid: {"linked": [], "constraint": [], "adaptation": []} for rid in recs}

        gone = self._erased()

        def add(rid, factor, name, seq):
            if rid in items and name != self.shipped.without and not seq > gone.get(rid, seq):
                items[rid][factor].append((name, seq))

        settings = self._of("setting")
        resolved = {}
        for i in settings:
            inline = i.record["content"]["inline"]
            if inline["applies-to"] == "chat" and inline["capture"] == "on" and inline["session"]:
                resolved.setdefault(inline["session"][0], i.seq)
        turns = [i for i in self.items if i.record["kind"] == "turn"]
        for rid, r in recs.items():
            card = r["path"] == "card"
            when = resolved.get(r["session"]) if card else None
            if r["kind"] == "turn":
                p = self.by_id.get(r["prompt"][0]) if r["prompt"] else None
                if p is not None and p.record["kind"] == "prompt" and p.seq < r["seq"]:
                    add(rid, "linked", "prompt", r["seq"])
                t = self.by_id.get(r["previous"][0]) if r["previous"] else None
                if t is not None and t.record["kind"] == "turn" and t.seq < r["seq"] and (not card or when):
                    add(rid, "linked", "previous-turn", max(r["seq"], when or 0))
                if "turn-id" in r["labels"] or (card and when):
                    clash = any(u.id != rid and (u.record["data"]["client"], u.record["data"]["session"],
                                                 u.record["data"]["turn"]) == (r["client"], r["session"], r["turn"])
                                and u.record["data"]["prompt"] != r["prompt"] for u in turns)
                    if not clash:
                        add(rid, "linked", "turn-id", max(r["seq"], when or 0))
            if card:
                if when:
                    add(rid, "adaptation", "setting", max(r["seq"], when))
            elif r["kind"] in MODEL_KINDS or r["path"] not in COPY_PATHS:
                project = [i for i in settings if i.seq < r["seq"] and i.record["subject"]["key"] == r["scope"]
                           and i.record["content"]["inline"]["applies-to"] == "project"]
                if project and project[-1].record["content"]["inline"]["capture"] == "on":
                    add(rid, "adaptation", "setting", r["seq"])
        for i in self._of("next-prompt"):
            rid = i.record["subject"]["key"]
            p = self.by_id[i.record["content"]["inline"]["prompt"]]
            if p.record["data"]["origin"] == "person" and rid in items and not any(
                    n == "next-prompt" for n, _ in items[rid]["adaptation"]):
                add(rid, "adaptation", "next-prompt", i.seq)
        for i in self._of("witness"):
            a = i.record["subject"]["key"]
            if a == i.record["content"]["inline"]["copy"] and not any(
                    n == "display-witness" for n, _ in items[a]["constraint"]):
                add(a, "constraint", "display-witness", i.seq)
        for _, (read, got) in sorted(evidence.items()):
            for u in got["uses"]:
                quote = u["how"] == "quote"
                if u["citation"]["state"] == "admitted":
                    add(u["reply"], "linked", "citation", read)
                    if quote:
                        add(u["reply"], "constraint", "quoted-citation", read)
                if u["later_citation"]["state"] == "admitted":
                    add(u["record"], "linked", "later-citation", read)
                    if quote:
                        add(u["record"], "adaptation", "quoted-later-citation", read)
                if quote and u["quote_constraint"]["state"] == "admitted":
                    add(u["record"], "constraint", "quote-constraint", read)
            for c in got["copies"]:
                if c["witness"]["state"] == "admitted":
                    add(c["reply"], "constraint", "witness", read)
        for (a, b), (seq, state, _, _) in sorted(links.items()):
            if state == "confirmed" and not any(seq > gone.get(r, seq) for r in (a, b)):
                add(a, "linked", "link", seq)
                add(b, "linked", "link", seq)
        # The person's acts, and the pastes and imports of a record: once
        # per record per UTC day (design 5).
        days = {rid: {"copy": {}, "attach": {}, "reuse": {}} for rid in recs}
        for i in self._of("act"):
            inline = i.record["content"]["inline"]
            if inline["act"] not in COUNTED_ACTS:
                continue
            for rid in [i.record["subject"]["key"]] + inline["with"]:
                days[rid][inline["act"]].setdefault(profile.day_of(i.time), i.seq)
        matched = {}
        for rid, r in recs.items():
            g = groups.get(rid, [])
            for w in g:
                if w != rid and recs[w]["path"] in COPY_PATHS:
                    wi = self.by_id[w]
                    days[rid]["copy"].setdefault(profile.day_of(wi.time), wi.seq)
            if r["path"] in COPY_PATHS:
                matched[rid] = any(recs[v]["path"] not in COPY_PATHS for v in g)
        for rid in recs:
            d = days[rid]
            for day, seq in sorted(d["copy"].items()):
                add(rid, "adaptation", "copy", seq)
            for day, seq in sorted(d["reuse"].items()):
                if day not in d["attach"]:
                    add(rid, "adaptation", "open", seq)
            for day, seq in sorted(d["attach"].items()):
                add(rid, "adaptation", "attach", seq)
        for rid in items:
            for factor, names in FACTORS.items():
                items[rid][factor].sort(key=lambda x: (names.index(x[0]), x[1]))
        return items, matched

    def _counts(self, r, its):
        """A record's counts: intact (section 4.2), then each factor's items,
        and adaptation by act."""
        provenance = r["kind"] == "turn" and all(x in r["labels"] for x in PROVENANCE)
        intact = grades.intact_count([True] * 4, provenance, r["kind"] == "turn")
        out = {"intact": intact, "linked": len(its["linked"]), "constraint": len(its["constraint"]),
               "adaptation": len(its["adaptation"])}
        for name in ADAPTATION:
            out[name] = sum(1 for n, _ in its["adaptation"] if n == name)
        return out

    def _cap(self, r, its):
        """The model-written cap: no item counted for the record after its
        write batch (design 5)."""
        if r["kind"] not in MODEL_KINDS:
            return False
        end = self._batch_end(r["batch"])
        return all(seq <= end for f in its.values() for _, seq in f)

    # 4.6 Place

    def _place(self, rid, r):
        """The place set's decision for one record as of the head, or None
        before its stored default is logged."""
        claims = [i for i in self._of("place-claim") if i.record["subject"]["key"] == rid]
        default = next((i for i in claims if i.record["actor"]["kind"] == "service"), None)
        if default is None:
            return None
        inline = default.record["content"]["inline"]
        if len(inline["address"]) != 1:
            raise StateError("refused-batch", default.seq, "a stored default names one place")
        rec = {"id": rid, "default": {"place": inline["address"][0], "also": inline["also"]}}
        if r["session"] is not None:
            rec["session"] = r["session"]
        batch_claims, seqs = [], [r["seq"], default.seq]
        for i in claims:
            kind = i.record["actor"]["kind"]
            if kind == "service":
                continue
            inline = i.record["content"]["inline"]
            c = {"id": i.id, "seq": _str(i.seq), "source": "model" if kind == "agent" else "person",
                 "record": rid, "address": inline["address"], "also": inline["also"]}
            if kind == "agent":
                c["session"] = i.record["actor"]["id"][len(AGENT):]
            batch_claims.append(c)
            seqs.append(i.seq)
        ids = {c["id"] for c in batch_claims}
        retractions = []
        for i in self._of("retraction"):
            if i.record["subject"]["key"] in ids:
                retractions.append({"seq": _str(i.seq), "of": i.record["subject"]["key"]})
                seqs.append(i.seq)
        batch = {"read_seq": _str(max(seqs)), "open": [], "records": [rec], "claims": batch_claims,
                 "retractions": retractions}
        got = self.shipped.run("place", batch, max(seqs))["decision"]
        d = got["records"][0]
        return {"place": d["place"], "also": d["also"], "source": d["source"],
                "claims": [{"claim": c["claim"], "state": c["state"]} for c in got["claims"]]}

    # 4.7 Standing

    def _standing(self, recs, counts, caps):
        """The standing set's run as of the head over every supersession and
        contradiction (section 6): ({record: {demoted, disputed}}, [{id,
        state}] in log order, the run or None)."""
        contradictions = self._of("contradiction")
        sups = [rid for rid, r in recs.items() if r["kind"] == "supersession"]
        if not sups and not contradictions:
            return {}, [], None
        involved = set(sups) | {recs[rid]["target"] for rid in sups}
        for i in contradictions:
            involved |= {i.record["subject"]["key"], i.record["content"]["inline"]["note"]}
        seqs = []
        records = []
        for rid in sorted(involved, key=lambda v: recs[v]["seq"]):
            r = recs[rid]
            e = {"id": rid, "seq": _str(r["seq"]), "kind": r["kind"],
                 "counts": {k: _str(counts[rid][k]) for k in decide.COUNTS}}
            if r["kind"] == "supersession":
                e["target"] = r["target"]
            if r["kind"] in MODEL_KINDS:
                e["cap"] = caps[rid]
            if r["session"] is not None:
                e["session"] = r["session"]
            records.append(e)
            seqs.append(r["seq"])
        cs = [{"id": i.id, "seq": _str(i.seq), "note": i.record["content"]["inline"]["note"],
               "target": i.record["subject"]["key"]} for i in contradictions]
        seqs += [i.seq for i in contradictions]
        made = set(sups) | {i.id for i in contradictions}
        retractions = [{"seq": _str(i.seq), "of": i.record["subject"]["key"]} for i in self._of("retraction")
                       if i.record["subject"]["key"] in made]
        seqs += [int(x["seq"]) for x in retractions]
        taints = self._taints()
        seqs += [int(t["seq"]) for t in taints]
        batch = {"read_seq": _str(max(seqs)), "records": records, "contradictions": cs,
                 "retractions": retractions, "taints": taints}
        got = self.shipped.run("standing", batch, self.head)
        d = got["decision"]
        flags = {x["record"]: {"demoted": x["demoted"], "disputed": x["disputed"]} for x in d["records"]}
        states = [{"made": x["supersession"], "state": x["state"]} for x in d["supersessions"]]
        states += [{"made": x["contradiction"], "state": x["state"]} for x in d["contradictions"]]
        order = {i.id: i.seq for i in self.items}
        return flags, sorted(states, key=lambda x: order[x["made"]]), got["run"]

    # ------------------------------------------------------------------
    # 5. A record's view

    def history(self, rid):
        """A record's final grade as each period starts (grades.md, reading
        2): a History from its timeline."""
        d = self._derived
        w = d["recs"][rid]["written"]
        line = self.timeline[rid]
        spans = [(0, line[0][1])]
        last = {}
        for period, grade in line:
            last[period] = grade
        for period in sorted(last):
            if last[period] != spans[-1][1]:
                spans.append((period + 1 - w, last[period]))
        return grades.History(w, spans)

    def record(self, rid, now=None):
        """A record's view as of the head, its ticks and recall state as of
        period now (the head's, unless given), or None (section 5)."""
        d = self._derived
        if d is None or rid not in d["recs"]:
            return None
        now = self.head_period() if now is None else now
        r, f, c = d["recs"][rid], d["finals"][rid], d["counts"][rid]
        h = self.history(rid)
        w = self.shipped.windows
        ticks = grades.ticks(h, now, w)
        place = d["places"][rid]
        return {
            "record": rid, "kind": r["kind"], "seq": _str(r["seq"]), "written": _str(r["written"]),
            "counts": {k: _str(c[k]) for k in ("intact", "linked", "constraint", "adaptation")},
            "items": {factor: [[n, _str(s)] for n, s in d["items"][rid][factor]] for factor in FACTORS},
            "levels": [_str(x) for x in f["levels"]], "score": _str(grades.score(f["levels"])),
            "counted": f["counted"], "capped": f["capped"], "grade": f["grade"],
            "standing": {"cap": d["caps"][rid], "demoted": f["demoted"], "disputed": f["disputed"]},
            "history": [[_str(a), g] for a, g in h.spans], "ticks": _str(ticks),
            "state": grades.recall_state(f["grade"], now - r["written"], ticks, w),
            "place": None if place is None else {"place": place["place"], "also": place["also"],
                                                 "source": place["source"]},
            "claims": [] if place is None else place["claims"],
            "links": sorted(b if a == rid else a for (a, b), (_, s, _, _) in d["links"].items()
                            if s == "confirmed" and rid in (a, b)),
            "tainted": rid in d["tainted"], "matched": d["matched"].get(rid), "erased": rid in d["erased"],
            "withdrawn": rid in d["withdrawn"],
        }

    def session_of(self, rid):
        """A graded record's session key as of the head, or None: a turn's,
        or a model's from its agent id."""
        d = self._derived
        return None if d is None or rid not in d["recs"] else d["recs"][rid]["session"]

    def records(self):
        """Every graded record's id, in log order."""
        d = self._derived
        return [] if d is None else sorted(d["recs"], key=lambda v: d["recs"][v]["seq"])

    # 6. Standing

    def made(self):
        """Each supersession's and contradiction's state as of the head, in
        log order: [{made, state}]."""
        return [] if self._derived is None else list(self._derived["made"])

    # ------------------------------------------------------------------
    # 7. Due events

    def due_events(self, now):
        """The events due as of the head, read at the head in period now,
        which must be the period of the head's received_at (section 7.1):
        each graded record's lineage and age events, in log order of the
        record, then each link event, by pair; then the events those link
        events make due once logged, a relink's recount (section 7.4). Each
        is a record as profile.py carries it, with its prev and
        deterministic at."""
        if not self.items:
            raise StateError("bad-period", None, "an empty fold has no period")
        if now != self.head_period():
            raise StateError("bad-period", self.head, f"the head's period is {self.head_period()}")
        read = self.items[-1]
        out = last = self._due(now, read)
        fold = self
        # A list that holds a link event is folded over a copy of the fold,
        # in the write batch the writer writes the list in, here at the
        # head's time, and what is due then is listed too, still read at the
        # head. A link event takes its pair out of those a links run decides,
        # so this ends.
        while any(e["kind"] == "link" for e in last):
            fold = fold._written(last, read, opens=fold is self)
            last = fold._due(now, read)
            out = out + last
        return out

    def _written(self, events, read, opens):
        """A copy of the fold with events folded after its head at the
        head's received_at, the first opening a write batch when opens;
        one it refuses is run-failed at the read item's seq, which no
        shipped set gives."""
        fold = State(self.shipped)
        fold.items, fold.by_id = list(self.items), dict(self.by_id)
        fold.batches = [list(b) for b in self.batches]
        fold.timeline = {k: list(v) for k, v in self.timeline.items()}
        fold.moves, fold._derived = list(self.moves), self._derived
        received = self.items[-1].received
        for n, e in enumerate(events):
            rid, _ = profile.seal(e)
            try:
                fold.apply({"seq": _str(fold.head + 1), "received_at": received, "id": rid, "record": e},
                           own=opens and n == 0)
            except StateError as err:
                raise StateError("run-failed", read.seq, f"a due event is refused: {err}") from None
        return fold

    def _due(self, now, read):
        """The events due as of the fold's head, each read at the log item
        read, in period now."""
        out = []
        for rid in self.records():
            out += self._grade_events(rid, now, read)
        out += self._link_events(now, read)
        return out

    def _stamp(self, sets, engine, conclusions, read):
        return {"read": _str(read.seq), "period": _str(profile.period_of(read.time)),
                "rules": self.shipped.stamp_rules(sets), "engine": engine,
                "conclusions": sorted(conclusions, key=profile._order_key), "model": []}

    def _event(self, kind, subject, prev, inline, data, read):
        ats = [profile.parse_at(p["at"]) for p in prev]
        return {"kind": kind, "subject": subject, "actor": {"kind": "service", "id": profile.SERVICE},
                "at": profile.deterministic_at(read.time, ats), "prev": [p["id"] for p in prev],
                "content": {"inline": inline}, "data": data}

    def _grade_events(self, rid, now, read):
        """A record's due lineage event, then its due age event (section 7.2)."""
        d = self._derived
        f, c = d["finals"][rid], d["counts"][rid]
        view = self.record(rid, now)
        logged = [i for i in self._of("grade") if i.record["subject"]["key"] == rid]
        last = logged[-1] if logged else None
        prev = [{"id": last.id, "at": last.record["at"]}] if last else []
        names = [i.record["content"]["inline"]["event"] for i in logged]
        out = []
        inline = {"counts": {k: _str(c[k]) for k in ("adaptation", "intact", "linked", "constraint")},
                  "product": grades.product(f["levels"]),
                  "counted": f["counted"], "capped": f["capped"], "grade": f["grade"], "ticks": view["ticks"]}
        lineage = self._lineage_name(last, f)
        if lineage is not None:
            run = d["standing_run"]
            conclusions = []
            for pred in ("demoted", "disputed"):
                if f[pred]:
                    conclusions.append({"set": self.shipped.sets["standing"].id, "atom": [pred, rid],
                                        "rules": held_rules(run, (pred, rid)), "overturns": []})
            e = self._event("grade", {"type": "record", "key": rid}, prev, dict(inline, event=lineage),
                            self._stamp(("evidence", "links", "standing", "decay"), ENGINE, conclusions, read),
                            read)
            out.append(e)
            rid_e, _ = profile.seal(e)
            prev = [{"id": rid_e, "at": e["at"]}]
            names.append(lineage)
            base_ticks = view["ticks"]
        else:
            base_ticks = last.record["content"]["inline"]["ticks"]
        since = names[max([i for i, n in enumerate(names) if n in LINEAGE] or [-1]) + 1:]
        age = None
        if view["state"] in OUT:
            if view["state"] not in since:
                age = view["state"]
        elif int(view["ticks"]) > int(base_ticks):
            age = "fade-tick"
        # An age event is keyed by its record, period and the decay set's
        # hash: one the log holds for this period holds back another until
        # the next (reading 25).
        decay = {"set": self.shipped.sets["decay"].id, "hash": self.shipped.sets["decay"].hash}
        keyed = any(i.record["content"]["inline"]["event"] in AGE and i.record["data"].get("period") == _str(now)
                    and decay in i.record["data"].get("rules", []) for i in logged)
        if age is not None and not keyed:
            out.append(self._event("grade", {"type": "record", "key": rid}, prev, dict(inline, event=age),
                                   self._stamp(("decay",), [], [], read), read))
        return out

    @staticmethod
    def _lineage_name(last, f):
        """The lineage event a record's grade now calls for after its latest
        grade event, or None (section 7.2)."""
        if last is None:
            return "written"
        was = last.record["content"]["inline"]
        if (was["counted"], was["capped"], was["grade"]) == (f["counted"], f["capped"], f["grade"]):
            return None
        was_disputed = was["grade"] == "disputed" and was["capped"] == "thin"
        was_demoted = was["grade"] != was["capped"] and not was_disputed
        if f["demoted"] and not was_demoted:
            return "demoted"
        if f["disputed"] and not was_disputed:
            return "marked-disputed"
        if (was_demoted and not f["demoted"]) or (was_disputed and not f["disputed"]):
            return "restored"
        rank = grades.GRADES.index
        if rank(f["capped"]) > rank(was["capped"]) or rank(f["grade"]) > rank(was["grade"]):
            return "promoted"
        return "demoted"

    def _link_events(self, now, read):
        """The link events due (section 7.3): each pair a proposal names,
        once the links set confirms it, and each link in force one of whose
        records moved after its latest event, confirmed again or retired."""
        d = self._derived
        links = d["links"]
        moved = {pair for pair, (seq, state, _, _) in links.items()
                 if state == "confirmed" and any(r in pair and s > seq for r, s in self.moves)}
        proposed = {pair for pair, (_, state, _, _) in links.items() if state == "proposed"}
        pairs = sorted(p for p in moved | proposed if all(d["places"].get(r) is not None for r in p))
        if not pairs:
            return []
        involved = sorted({r for p in pairs for r in p}, key=lambda v: d["recs"][v]["seq"])
        recs = d["recs"]
        records = []
        for rid in involved:
            e = {"id": rid, "seq": _str(recs[rid]["seq"]), "kind": recs[rid]["kind"],
                 "place": d["places"][rid]["place"]}
            if recs[rid]["session"] is not None:
                e["session"] = recs[rid]["session"]
            records.append(e)
        inside = set(involved)
        uses = []
        for _, (_, got) in sorted(d["evidence"].items()):
            for u in got["uses"]:
                x, y = u["reply"], u["record"]
                verified = u["how"] == "quote" or u["citation"]["state"] != "not-verified"
                if verified and x in inside and y in inside and {"reply": x, "record": y} not in uses:
                    uses.append({"reply": x, "record": y})
        joint = []
        for i in self._of("act"):
            inline = i.record["content"]["inline"]
            # Each record once: an act whose `with` names its own subject
            # names it once (reading 14).
            group = []
            for r in [i.record["subject"]["key"]] + inline["with"]:
                if r in inside and r not in group:
                    group.append(r)
            if inline["act"] == "attach" and len(group) >= 2:
                joint.append({"seq": _str(i.seq), "records": group})
        batch = {"read_seq": _str(read.seq),
                 "records": records,
                 "links": [{"records": list(p), "seq": _str(links[p][0]), "state": links[p][1]} for p in pairs],
                 "moves": [{"record": r, "seq": _str(s)} for r, s in self.moves if r in inside],
                 "proposed": [list(p) for p in pairs if p in proposed],
                 "uses": uses, "joint_uses": joint, "taints": self._taints()}
        got = self.shipped.run("links", batch, read.seq)["decision"]
        out = []
        cs = self.shipped.sets["links"]
        for entry in got["links"]:
            pair = tuple(entry["pair"])
            state = entry["state"]
            if state in ("refused", "proposed"):
                if pair in moved:
                    raise ValueError(f"the links set left a moved link in force {state}: {pair}")
                continue
            inline = {"state": state, "because": sorted({BECAUSE[r] for r in entry["by"]})}
            conclusion = {"set": cs.id, "atom": [state, pair[0], pair[1]], "rules": entry["by"], "overturns": []}
            _, _, last_id, last_at = links[pair]
            out.append(self._event("link", {"type": "pair", "key": ",".join(pair)},
                                   [{"id": last_id, "at": last_at}], inline,
                                   self._stamp(("links",), ENGINE, [conclusion], read), read))
        return out


def seal_all(records):
    """Each record's id, in order."""
    return [profile.seal(r)[0] for r in records]
