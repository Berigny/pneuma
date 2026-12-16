#!/usr/bin/env python3
"""Generate spikes/vectors/state/ from docs/contracts/state.md.

The contract is the source; tools/ref/state.py is its reference in Python,
standard library only. Each vector is a log, written here as the app's one
writer would write it: capture batches, the person's and a model's acts,
and after each batch the events the fold lists as due, in a write batch of
their own, after which none is due. Before anything is written this script
asserts, for every scripted session, the counts, grades, places, standing
and due events the contract's table names at the seqs it names; for every
log, scripted or seeded at random, at every seq: that each view's grades
follow from its counts and standing, its counts from its items, that every
due event passes the profile check and reads at the head, that writing the
due events leaves none due, that no written event reads inside its own
write batch, and that a fold from scratch at the last seq equals the fold
one item at a time; and that every refusal of the contract's table is some
case's, and leaves the fold as it was.

    python3 tools/make_state_vectors.py           write the files
    python3 tools/make_state_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract: the fold reads a log
CER wrote, and tools/make_profile_vectors.py checks ids and event times
against CER's own.
"""

import hashlib
import random
import sys

from ref import decide, grades, profile, run, state
from ref.cases import cells

ABOUT = "docs/contracts/state.md"
# Period 5198 starts here, foundation 6.1's spine; the day starts at 09:00.
START = 5198 * profile.PERIOD_SECS + 9 * 3600
SHIPPED = state.Shipped()
SCREEN = {"version": "1", "redacted": dict.fromkeys(
    ("bearer", "jwt", "private-key", "provider-key", "secret-assign", "url-userinfo"), "0")}
SCREEN["leftovers"] = dict(SCREEN["redacted"])
ALL_LABELS = list(state.PROVENANCE)
# Each log's seed for the random ones, and how many there are.
SEED = "pneuma-state"
RANDOM_LOGS = 10
# Counts beyond the envelope's decimal members (section 8).
DECIMALS = ("ticks", "written", "score", "levels", "age", "read")


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def envelope(where, cases):
    return {"about": f"{ABOUT} {where}", "contract": "state", "version": "1", "cases": cases}


def key(*parts):
    return hashlib.sha256("/".join(("state",) + parts).encode("utf-8")).hexdigest()[:32]


def blob(*parts):
    return "sha256:" + hashlib.sha256("/".join(("state-blob",) + parts).encode("utf-8")).hexdigest()


PERSON = "human:" + key("person")


# ---------------------------------------------------------------------------
# A log, written as the app's writer writes it


class Log:
    """One vector log. Each method that writes opens a batch at the next
    second of the log's clock, unless inside batch(); settle() then writes
    the due events, and each check reads the fold."""

    def __init__(self, name, shipped=SHIPPED):
        self.name = name
        self.state = state.State(shipped)
        self.items = []
        self.secs = START
        self.ids = {}
        self.queue = None
        self.written = []  # each settle's events: [(label or pair, event name)]
        self.steps = []
        self.views = {}
        self.made = []
        self.scope = key(name, "scope")

    # -- time and batches

    def now(self):
        return profile.format_millis((self.secs, 0))

    def later(self, days=0, periods=0, secs=0):
        self.secs += days * profile.DAY_SECS + periods * profile.PERIOD_SECS + secs

    def batch(self):
        log = self

        class Batch:
            def __enter__(self):
                log.secs += 1
                log.queue = []
                return log

            def __exit__(self, kind, value, tb):
                queue, log.queue = log.queue, None
                if kind is None:
                    for label, rec in queue:
                        log.append(label, rec)
                    log.settle()
                return False

        return Batch()

    def add(self, label, rec):
        """Queue a record in the open batch, or write it in one of its own."""
        rid, _ = profile.seal(rec)
        if label is not None:
            self.ids[label] = rid
        if self.queue is None:
            with self.batch():
                self.queue.append((label, rec))
        else:
            self.queue.append((label, rec))
        return rid

    def append(self, label, rec):
        rid, _ = profile.seal(rec)
        item = {"seq": str(len(self.items) + 1), "received_at": self.now(), "id": rid, "record": rec}
        self.state.apply(item)
        self.items.append(item)
        self.step()

    def step(self):
        """What the vectors carry for the seq just folded (section 8.1),
        after the invariants of section 8.2 hold for it."""
        st = self.state
        now = st.head_period()
        changed = []
        for rid in st.records():
            view = st.record(rid)
            invariants(view)
            if self.views.get(rid) != view:
                changed.append(view)
                self.views[rid] = view
        made = st.made()
        before = {m["made"]: m["state"] for m in self.made}
        made_changed = [m for m in made if before.get(m["made"]) != m["state"]]
        self.made = made
        due = st.due_events(now)
        for e in due:
            require(not profile.check(profile.to_object(e)), f"{self.name}: a due event fails the profile check")
            require(e["data"]["read"] == str(st.head) and e["data"]["period"] == str(now),
                    f"{self.name}: a due event reads at another seq or period")
        self.steps.append({"seq": str(st.head), "records": changed, "made": made_changed,
                           "due": state.seal_all(due)})

    def settle(self):
        """Write the due events in one write batch of their own, a relink's
        recount among them (question 19's default; reading 40), and check
        that a second due_events then lists nothing (foundation 5.5)."""
        names = []
        due = self.state.due_events(self.state.head_period())
        if due:
            self.secs += 1
        for e in due:
            inline = e["content"]["inline"]
            names.append((self.label(e["subject"]["key"]), inline.get("event") or inline["state"]))
            self.append(None, e)
        require(not self.state.due_events(self.state.head_period()),
                f"{self.name}: events still due after the batch of due events")
        self.written.append(names)

    def seq(self, rid):
        """The seq a record was logged at."""
        return next(int(i["seq"]) for i in self.items if i["id"] == rid)

    def label(self, rid):
        for k, v in self.ids.items():
            if v == rid:
                return k
        if "," in rid:
            return ",".join(self.label(x) for x in rid.split(","))
        return rid

    # -- the records

    def capture(self, rec):
        rec = dict(rec)
        rec.setdefault("actor", {"kind": "service", "id": profile.SERVICE})
        rec.setdefault("at", self.now())
        rec.setdefault("prev", [])
        return rec

    def event(self, kind, subject, inline):
        """A run event found while a batch is written: read at the head
        before the batch (profile.md, reading 5)."""
        head = len(self.items)
        read = profile.parse_at(self.items[head - 1]["received_at"])
        return {"kind": kind, "subject": subject, "actor": {"kind": "service", "id": profile.SERVICE},
                "at": profile.deterministic_at(read), "prev": [], "content": {"inline": inline},
                "data": {"read": str(head), "period": str(profile.period_of(read)), "rules": [], "engine": [],
                         "conclusions": [], "model": []}}

    def setting(self, capture="on", applies="project", session=None, scope=None):
        """A setting of the log's project, or of another project's scope."""
        inline = {"client": "claude-code", "applies-to": applies, "capture": capture,
                  "session": [key(self.name, session)] if session else []}
        subject = self.scope if scope is None else key(self.name, "scope", scope)
        prev = [i for i in self.items if i["record"]["kind"] == "setting"
                and i["record"]["subject"]["key"] == subject
                and i["record"]["content"]["inline"]["applies-to"] == applies]
        rec = self.capture({"kind": "setting", "subject": {"type": "scope", "key": subject},
                            "content": {"inline": inline}, "data": {}})
        if prev and applies == "project":
            rec["prev"] = [prev[-1]["id"]]
        elif applies == "chat":
            rec = dict(rec, subject={"type": "scope", "key": key(self.name, "chat", session)})
        return self.add(None, rec)

    def prompt(self, label, session, origin="person", labels=ALL_LABELS):
        return self.add(label, self.capture({
            "kind": "prompt", "subject": {"type": "self", "key": key(self.name, label)},
            "content": {"hash": blob(self.name, label)},
            "data": {"client": "claude-code", "scope": self.scope, "session": key(self.name, session),
                     "turn": key(self.name, label, "turn"), "origin": origin, "labels": list(labels),
                     "screen": SCREEN, "flags": []}}))

    def turn(self, label, session, path="hook-stop", prompt=None, previous=None, labels=None, turn=None):
        if labels is None:
            labels = [] if path in decide.COPY_PATHS or path == "card" else ALL_LABELS
        actor = {"kind": "human", "id": PERSON} if path in decide.COPY_PATHS else None
        rec = {"kind": "turn", "subject": {"type": "self", "key": key(self.name, label)},
               "content": {"hash": blob(self.name, label)},
               "data": {"client": "claude-code", "scope": self.scope, "session": key(self.name, session),
                        "turn": key(self.name, turn or label, "turn"), "path": path,
                        "prompt": [self.ids[prompt]] if prompt else [],
                        "previous": [self.ids[previous]] if previous else [], "labels": list(labels),
                        "screen": SCREEN, "flags": []}}
        if actor:
            rec["actor"] = actor
        return self.add(label, self.capture(rec))

    def witness(self, reply, copy=None):
        return self.add(None, self.event("witness", {"type": "record", "key": self.ids[reply]},
                                         {"copy": self.ids[copy or reply]}))

    def check(self, subject, check, record=None):
        return self.add(None, self.event("check", {"type": "record", "key": self.ids[subject]},
                                         {"check": check, "record": [self.ids[record]] if record else []}))

    def use(self, reply, used, how="quote", verified=True):
        self.check(reply, "quote-match" if how == "quote" else "id-match", used)
        if verified:
            self.check(used, "verified", reply)

    def place(self, label, address, also=(), by="service", session=None):
        actor = {"service": {"kind": "service", "id": profile.SERVICE},
                 "person": {"kind": "human", "id": PERSON},
                 "model": {"kind": "agent", "id": "agent:" + key(self.name, session or ""), "on_behalf_of": PERSON}}[by]
        claim = f"{label}@{by}{len([k for k in self.ids if k.startswith(f'{label}@{by}')])}"
        return self.add(claim, {"kind": "place-claim", "subject": {"type": "record", "key": self.ids[label]},
                                "actor": actor, "at": self.now(), "prev": [],
                                "content": {"inline": {"address": [address] if address else [],
                                                       "also": sorted(also, key=_category)}},
                                "data": {}})

    def next_prompt(self, label, prompt):
        return self.add(None, self.capture({"kind": "next-prompt", "subject": {"type": "record", "key": self.ids[label]},
                                            "content": {"inline": {"prompt": self.ids[prompt]}}, "data": {}}))

    def note(self, label, session, kind="note", target=None):
        data = {"client": "claude-code", "scope": self.scope, "screen": SCREEN}
        if kind == "supersession":
            data["target"] = self.ids[target]
        return self.add(label, {"kind": kind, "subject": {"type": "self", "key": key(self.name, label)},
                                "actor": {"kind": "agent", "id": "agent:" + key(self.name, session),
                                          "on_behalf_of": PERSON},
                                "at": self.now(), "prev": [], "content": {"hash": blob(self.name, label)},
                                "data": data})

    def contradiction(self, label, note, target, session):
        return self.add(label, {"kind": "contradiction", "subject": {"type": "record", "key": self.ids[target]},
                                "actor": {"kind": "agent", "id": "agent:" + key(self.name, session),
                                          "on_behalf_of": PERSON},
                                "at": self.now(), "prev": [], "content": {"inline": {"note": self.ids[note]}},
                                "data": {}})

    def act(self, act, label, *others):
        return self.add(None, {"kind": "act", "subject": {"type": "record", "key": self.ids[label]},
                               "actor": {"kind": "human", "id": PERSON}, "at": self.now(), "prev": [],
                               "content": {"inline": {"act": act, "with": sorted(self.ids[o] for o in others)}},
                               "data": {}})

    def retract(self, label):
        return self.add(None, {"kind": "retraction", "subject": {"type": "record", "key": self.ids[label]},
                               "actor": {"kind": "human", "id": PERSON}, "at": self.now(), "prev": [],
                               "content": {"inline": {}}, "data": {}})

    def session(self, session, how="not-given", parent=None, why_not=None):
        """A session's record, as capture writes it last in the batch of its
        first hook capture (capture contract, section 10): the parent the
        client reported, by its key."""
        return self.add(None, self.capture({
            "kind": "session", "subject": {"type": "session", "key": key(self.name, session)},
            "content": {"inline": {"client": "claude-code", "how": how,
                                   "parent": [key(self.name, parent)] if parent else [],
                                   "why-not": [why_not] if why_not else [], "gaps": "hidden"}}, "data": {}}))

    def taint(self, session, source="web-fetch"):
        return self.add(None, self.capture({"kind": "taint", "subject": {"type": "session", "key": key(self.name, session)},
                                            "content": {"inline": {"source": source, "record": []}}, "data": {}}))

    def flag(self, session, label):
        """A model's flag of a turn of its own session: a taint event of
        source `flag` naming the turn."""
        return self.add(None, self.capture({"kind": "taint", "subject": {"type": "session", "key": key(self.name, session)},
                                            "content": {"inline": {"source": "flag", "record": [self.ids[label]]}},
                                            "data": {}}))

    def propose(self, a, b, because="shared-use"):
        """A proposal the idle pass writes (foundation F10): a link event,
        state proposed, read at the head before its batch."""
        x, y = sorted((self.ids[a], self.ids[b]))
        prev = [i for i in self.items if i["record"]["kind"] == "link" and i["record"]["subject"]["key"] == f"{x},{y}"]
        e = self.event("link", {"type": "pair", "key": f"{x},{y}"}, {"state": "proposed", "because": [because]})
        if prev:
            e["prev"] = [prev[-1]["id"]]
            e["at"] = profile.deterministic_at(profile.parse_at(self.items[-1]["received_at"]),
                                               [profile.parse_at(prev[-1]["record"]["at"])])
        return self.add(None, e)

    def confirmed(self, a, b, because="shared-kind"):
        """A link in force that an earlier pass confirmed on a fact the log
        no longer gives, as under an earlier rule version."""
        x, y = sorted((self.ids[a], self.ids[b]))
        return self.add(None, self.event("link", {"type": "pair", "key": f"{x},{y}"},
                                         {"state": "confirmed", "because": [because]}))

    def erase(self, label):
        return self.add(None, {"kind": "erasure", "subject": {"type": "record", "key": self.ids[label]},
                               "actor": {"kind": "human", "id": PERSON}, "at": self.now(), "prev": [],
                               "content": {"inline": {"generation": "1", "remains": ["entry", "object"],
                                                      "removed": ["blob"], "copies": [], "kept": []}},
                               "data": {}})

    def idle(self, **later):
        """An idle pass later on: its started event, then what is due."""
        self.later(**later)
        self.add(None, self.event("idle-run", {"type": "run", "key": key(self.name, "run", str(len(self.items)))},
                                  {"event": "started", "reason": [], "written": "0", "left": "0"}))

    # -- a capture batch, as design 6 writes one

    def exchange(self, label, session, previous=None, path="hook-stop", display=True, place="b1", also=(),
                 closes=None, origin="person", labels=ALL_LABELS, prompt=None, close_with=None, uses=(),
                 turn=None, lineage=None):
        """One turn's batch, as design 6 writes it: its prompt if new, the
        turn, its display witness, its uses with the used records' verify
        results, its stored default place, and the next prompt that closes
        it or the turn before it."""
        copy = path in decide.COPY_PATHS or path == "card"
        with self.batch():
            if not copy and prompt is None:
                prompt = label + "p"
                self.prompt(prompt, session, origin, labels)
            if closes:
                self.next_prompt(closes, prompt)
            self.turn(label, session, path, None if copy else prompt, previous, [] if copy else labels, turn)
            if display:
                self.witness(label)
            for used, how, verified in uses:
                self.use(label, used, how, verified)
            self.place(label, place, also)
            if close_with:
                self.prompt(close_with, session, origin, labels)
                self.next_prompt(label, close_with)
            if lineage is not None:
                self.session(session, *lineage)

    def write(self, label, session, kind="note", target=None, uses=(), place="b1"):
        """A model's write tool: the record, its verified citations and its
        stored default place, in one batch (design 6, "Write tools")."""
        with self.batch():
            self.note(label, session, kind, target)
            for used, how, verified in uses:
                self.use(label, used, how, verified)
            self.place(label, place)

    # -- checks

    def view(self, label):
        got = self.state.record(self.ids[label])
        require(got is not None, f"{self.name}: no view of {label}")
        return got

    def expect(self, label, **want):
        got = self.view(label)
        for k, v in want.items():
            if k == "counts":
                have = tuple(int(got["counts"][f]) for f in ("intact", "linked", "constraint", "adaptation"))
            elif k == "place":
                have = None if got["place"] is None else got["place"]["place"]
            elif k == "source":
                have = got["place"]["source"]
            elif k == "also":
                have = tuple(got["place"]["also"])
            elif k == "score":
                have = int(got["score"])
            elif k == "ticks":
                have = int(got["ticks"])
            elif k in ("cap", "demoted", "disputed"):
                have = got["standing"][k]
            elif k in ("linked", "constraint", "adaptation"):
                have = tuple(n for n, _ in got["items"][k])
            elif k == "links":
                have = tuple(self.label(x) for x in got["links"])
            else:
                have = got[k]
            require(have == v, f"{self.name}: {label}'s {k} is {have!r}, not {v!r}")

    def expect_written(self, *want):
        """The events the last settle wrote, as (label, event) pairs."""
        got = tuple(self.written[-1]) if self.written else ()
        require(got == tuple(want), f"{self.name}: the last settle wrote {got}, not {want}")

    def expect_wrote(self, label, *want):
        """The events the last settle wrote for one record or pair."""
        got = tuple(e for x, e in (self.written[-1] if self.written else ()) if x == label)
        require(got == tuple(want), f"{self.name}: the last settle wrote {got} for {label}, not {want}")

    def expect_made(self, label, want):
        got = {m["made"]: m["state"] for m in self.state.made()}
        require(got.get(self.ids[label]) == want, f"{self.name}: {label} is {got.get(self.ids[label])}, not {want}")

    def case(self, name):
        st = self.state
        final = {"records": [st.record(r) for r in st.records()], "made": st.made(),
                 "due": state.seal_all(st.due_events(st.head_period()))}
        require(not final["due"], f"{self.name}: events still due at the end")
        # The writer cannot know a batch's received_at before it is
        # committed, so each event written reads before its own batch.
        first = {}
        for item in self.items:
            first.setdefault(item["received_at"], int(item["seq"]))
            read = item["record"]["data"].get("read") if item["record"]["kind"] in ("grade", "link") else None
            require(read is None or int(read) < first[item["received_at"]],
                    f"{self.name}: seq {item['seq']} reads inside its own write batch")
        scratch = state.State.as_of(self.items, st.head, st.shipped)
        require([scratch.record(r) for r in scratch.records()] == final["records"] and scratch.made() == final["made"],
                f"{self.name}: a fold from scratch differs from the fold one item at a time")
        return {"name": name, "input": {"log": self.items}, "expect": {"steps": self.steps, "final": final}}


def _category(address):
    return tuple(int(p[1:]) for p in address.split("-"))


def invariants(view):
    """Section 8.2: a view's grades follow from its counts and standing,
    and its counts from its items."""
    counts = {k: int(v) for k, v in view["counts"].items()}
    for factor in ("linked", "constraint", "adaptation"):
        require(counts[factor] == len(view["items"][factor]), f"{view['record']}: {factor} is not its items")
    lv = grades.levels(counts)
    require([str(x) for x in lv] == view["levels"], f"{view['record']}: levels")
    counted = grades.counted_grade(lv)
    final = grades.final_grade(counted, view["standing"])
    require((final["counted"], final["capped"], final["grade"]) == (view["counted"], view["capped"], view["grade"]),
            f"{view['record']}: grades")
    require(view["score"] == str(grades.score(lv)), f"{view['record']}: score")
    require(view["history"][0][0] == "0", f"{view['record']}: history")


# ---------------------------------------------------------------------------
# The scripted sessions (section 8.3)

Q = ("quote", True)
ID = ("id", True)
ID_UNVERIFIED = ("id", False)


def uses(*pairs):
    """(used record, how, verified) for each (label, (how, verified))."""
    return [(label, how, verified) for label, (how, verified) in pairs]


def h1_spine(L):
    L.setting()
    L.exchange("A", "s1")
    L.expect("A", grade="thin", counts=(6, 2, 1, 1), score=24)
    L.expect_written(("A", "written"))
    L.exchange("B", "s1", previous="A", closes="A", also=("b6",))
    L.expect("A", grade="thin", counts=(6, 2, 1, 2), score=60)
    L.expect_written(("B", "written"))
    L.exchange("C", "s1", previous="B", closes="B")
    L.expect("B", grade="established", counts=(6, 3, 1, 2), score=120, also=("b6",), place="b1")
    L.expect("C", grade="thin", counts=(6, 3, 1, 1), score=48)
    L.expect_written(("B", "promoted"), ("C", "written"))


def quoting_turns(L, target, sessions=("q1", "q2", "q3")):
    for n, s in enumerate(sessions):
        L.exchange(f"{target}q{n}", s, uses=uses((target, Q)))


def h2_design_example(L):
    L.setting()
    L.exchange("T", "s1")
    L.exchange("U", "s1", previous="T", closes="T")
    L.expect("U", grade="thin", counts=(6, 3, 1, 1), score=48)
    L.exchange("V", "s1", previous="U", closes="U")
    L.expect("U", grade="established", counts=(6, 3, 1, 2), score=120, linked=("prompt", "previous-turn", "turn-id"))
    L.expect_written(("U", "promoted"), ("V", "written"))
    quoting_turns(L, "U")
    L.expect("U", grade="durable", counts=(6, 6, 4, 5), score=336,
             constraint=("display-witness", "quote-constraint", "quote-constraint", "quote-constraint"),
             adaptation=("setting", "next-prompt", "quoted-later-citation", "quoted-later-citation",
                   "quoted-later-citation"))
    L.expect("Uq0", counts=(6, 3, 2, 1), linked=("prompt", "turn-id", "citation"),
             constraint=("display-witness", "quoted-citation"))


def h3_first_turn(L):
    L.setting()
    L.exchange("F", "s1")
    L.exchange("G", "s1", previous="F", closes="F")
    L.expect("F", grade="thin", counts=(6, 2, 1, 2), score=60)
    quoting_turns(L, "F")
    L.expect("F", grade="established", counts=(6, 5, 4, 5), score=192)


def h4_written_established(L):
    L.setting()
    L.exchange("T", "s1")
    L.exchange("U", "s1", previous="T", closes="T", close_with="Vp")
    L.expect("U", grade="established", counts=(6, 3, 1, 2), score=120)
    L.expect("T", grade="thin", counts=(6, 2, 1, 2), score=60)
    L.expect_written(("U", "written"))
    L.exchange("V", "s1", previous="U", prompt="Vp")
    L.expect("V", grade="thin", counts=(6, 3, 1, 1))


def h5_paste_then_capture(L):
    L.setting()
    L.exchange("P", "s1", path="paste", display=False)
    L.expect("P", grade="collapsed", counts=(5, 0, 0, 0), matched=False, state="never")
    L.later(secs=3600)
    with L.batch():
        L.prompt("Xp", "s2")
        L.turn("X", "s2", prompt="Xp")
        L.witness("X")
        L.witness("X", "P")
        L.place("X", "b1")
    L.expect("P", grade="collapsed", counts=(5, 0, 1, 0), matched=True, constraint=("witness",))
    L.expect("X", counts=(6, 2, 2, 2), constraint=("display-witness", "witness"), adaptation=("setting", "copy"))


def h6_second_paste(L):
    L.setting()
    L.exchange("X", "s1")
    L.later(secs=600)
    with L.batch():
        L.turn("P1", "s1", path="paste")
        L.witness("P1", "X")
        L.place("P1", "b1")
    L.expect("X", counts=(6, 2, 2, 2), constraint=("display-witness", "witness"), adaptation=("setting", "copy"))
    L.expect("P1", counts=(5, 0, 1, 0), matched=True, grade="collapsed", adaptation=())
    L.later(days=1)
    with L.batch():
        L.turn("P2", "s1", path="paste")
        L.witness("P2", "X")
        L.place("P2", "b1")
    L.expect("X", constraint=("display-witness", "witness"), adaptation=("setting", "copy", "copy"))
    L.expect("P2", constraint=("witness",), adaptation=("copy",))
    L.expect("P1", constraint=("witness",), adaptation=("copy",))


def h7_sibling_stops(L):
    L.setting()
    with L.batch():
        L.prompt("Xp", "s1")
        L.turn("X1", "s1", prompt="Xp", turn="x")
        L.witness("X1")
        L.place("X1", "b1")
    L.later(secs=60)
    with L.batch():
        L.turn("X2", "s1", prompt="Xp", turn="x")
        L.witness("X2", "X1")
        L.place("X2", "b1")
    L.expect("X1", constraint=("display-witness",), linked=("prompt", "turn-id"))
    L.expect("X2", constraint=(), linked=("prompt", "turn-id"), grade="collapsed")
    L.exchange("Y", "s1", turn="x")
    L.expect("X1", linked=("prompt",), grade="thin")
    L.expect("Y", linked=("prompt",))
    L.expect_written(("Y", "written"))


def h8_card(L):
    L.setting()
    with L.batch():
        L.turn("K1", "c1", path="card", labels=[], turn="1")
        L.witness("K1")
        L.place("K1", "b1")
    L.expect("K1", grade="collapsed", counts=(5, 0, 1, 0))
    L.setting(applies="chat", session="c1")
    L.expect("K1", grade="thin", counts=(5, 1, 1, 1), linked=("turn-id",), adaptation=("setting",))
    L.expect_written(("K1", "promoted"))
    with L.batch():
        L.turn("K2", "c1", path="card", labels=[], previous="K1", turn="2")
        L.place("K2", "b1")
    L.expect("K2", grade="collapsed", counts=(5, 2, 0, 1), linked=("previous-turn", "turn-id"))
    with L.batch():
        L.witness("K2")
    L.expect("K2", grade="thin", counts=(5, 2, 1, 1))


def h9_automated_next_prompt(L):
    L.setting()
    L.exchange("T", "s1")
    L.exchange("U", "s1", previous="T", closes="T", origin="automated")
    L.expect("T", counts=(6, 2, 1, 1), adaptation=("setting",))
    L.exchange("V", "s1", previous="U", closes="U")
    L.expect("U", counts=(6, 3, 1, 2), adaptation=("setting", "next-prompt"))


def h10_tainted_reply(L):
    L.setting()
    L.exchange("U", "s1")
    L.taint("s2", "web-fetch")
    L.exchange("X", "s2", uses=uses(("U", Q)))
    L.expect("X", tainted=True, linked=("prompt", "turn-id"), constraint=("display-witness",))
    L.expect("U", linked=("prompt", "turn-id"), constraint=("display-witness",), adaptation=("setting",))


def h11_received_taint(L):
    L.setting()
    L.exchange("U", "s1")
    L.exchange("W", "s3")
    L.taint("s2", "received")
    L.exchange("X", "s2", uses=uses(("U", Q)))
    L.exchange("Y", "s3", previous="W", uses=uses(("U", Q)))
    L.expect("X", tainted=True)
    L.expect("Y", tainted=False, linked=("prompt", "previous-turn", "turn-id", "citation"))
    L.expect("U", linked=("prompt", "turn-id", "later-citation"), constraint=("display-witness", "quote-constraint"),
             adaptation=("setting", "quoted-later-citation"))


def h12_quote_and_id(L):
    L.setting()
    L.exchange("U", "s1")
    L.exchange("X", "s2", uses=uses(("U", Q)))
    L.exchange("Y", "s3", uses=uses(("U", ID)))
    L.exchange("Z", "s4", uses=uses(("U", ID_UNVERIFIED)))
    L.expect("X", linked=("prompt", "turn-id", "citation"), constraint=("display-witness", "quoted-citation"))
    L.expect("Y", linked=("prompt", "turn-id", "citation"), constraint=("display-witness",))
    L.expect("Z", linked=("prompt", "turn-id"))
    L.expect("U", linked=("prompt", "turn-id", "later-citation", "later-citation"),
             constraint=("display-witness", "quote-constraint"), adaptation=("setting", "quoted-later-citation"))


def h13_already_counted(L):
    L.setting()
    L.exchange("U", "s1")
    L.exchange("X", "s2", uses=uses(("U", Q)))
    L.exchange("X2", "s2", previous="X", closes="X", uses=uses(("U", Q)))
    L.expect("U", linked=("prompt", "turn-id", "later-citation"), adaptation=("setting", "quoted-later-citation"),
             constraint=("display-witness", "quote-constraint"))
    L.expect("X2", linked=("prompt", "previous-turn", "turn-id", "citation"))


def turns(L, *labels, session="s1"):
    """Captured turns of one session, each closing the one before."""
    before = None
    for label in labels:
        L.exchange(label, session, previous=before, closes=before)
        before = label


def maker(L, label, session, kind="note", target=None, cited=("U1", "U2", "U3")):
    """A model's record whose own count is Established once the person
    copies it: three verified quoting citations."""
    L.write(label, session, kind, target, uses=uses(*((c, Q) for c in cited)))


def h14_note_cap(L):
    L.setting()
    turns(L, "U1", "U2", "U3")
    maker(L, "N", "m1")
    L.expect("N", counts=(4, 3, 3, 1), counted="established", capped="thin", grade="thin", cap=True,
             linked=("citation", "citation", "citation"))
    L.expect("U1", linked=("prompt", "turn-id"))
    L.later(days=1)
    L.act("copy", "N")
    L.expect("N", counts=(4, 3, 3, 2), grade="established", cap=False, adaptation=("setting", "copy"))
    L.expect_written(("N", "promoted"))


def h15_supersession(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "T", "V")
    L.expect("T", grade="established")
    maker(L, "S", "m1", "supersession", "T")
    L.expect_made("S", "not-established")
    L.expect("T", grade="established", demoted=False)
    L.later(days=1)
    L.act("copy", "S")
    L.expect_made("S", "stands")
    L.expect("T", grade="disputed", demoted=True, counted="established")
    L.expect_written(("T", "demoted"), ("S", "promoted"))


def h16_two_supersessions(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "T", "V")
    maker(L, "S1", "m1", "supersession", "T")
    maker(L, "S2", "m2", "supersession", "T")
    L.later(days=1)
    with L.batch():
        L.act("copy", "S1")
        L.act("copy", "S2")
    L.expect("T", grade="disputed", demoted=True)
    L.retract("S1")
    L.expect_made("S1", "refused")
    L.expect("T", grade="disputed", demoted=True)
    L.expect_wrote("T")
    L.retract("S2")
    L.expect("T", grade="established", demoted=False)
    L.expect_written(("T", "restored"))


def h17_chain(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "C", "V")
    maker(L, "B", "m1", "supersession", "C")
    maker(L, "A", "m2", "supersession", "B")
    L.later(days=1)
    with L.batch():
        L.act("copy", "B")
        L.act("copy", "A")
    L.expect("C", grade="disputed", demoted=True)
    L.expect("B", grade="disputed", demoted=True, counted="established")
    L.retract("A")
    L.expect("B", grade="established", demoted=False)
    L.expect("C", grade="disputed", demoted=True)
    L.expect_written(("B", "restored"))


def h18_tainted_maker(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "T", "V")
    L.taint("m1", "web-search")
    maker(L, "S", "m1", "supersession", "T")
    L.expect("S", tainted=True, linked=())
    L.expect("U1", linked=("prompt", "turn-id"))
    # Capture would write a received taint for each session that quotes a
    # tainted record (design 7). These three carry none, so S is
    # established and the taint refusal is reached at the state level.
    for label, session in (("Q1", "s2"), ("Q2", "s3"), ("Q3", "s4")):
        L.exchange(label, session, uses=uses(("S", Q)))
    L.expect("S", linked=("later-citation", "later-citation", "later-citation"))
    L.later(days=1)
    L.act("copy", "S")
    L.expect_made("S", "refused")
    L.expect("S", tainted=True)
    L.expect("T", grade="established", demoted=False)


def h19_contradiction(L):
    L.setting()
    turns(L, "U1", "U2", "U3")
    L.exchange("T", "s2")
    L.expect("T", grade="thin")
    maker(L, "N", "m1")
    L.contradiction("X", "N", "T", "m1")
    L.expect_made("X", "not-established")
    L.later(days=1)
    L.act("copy", "N")
    L.expect_made("X", "stands")
    L.expect("T", grade="disputed", disputed=True)
    L.expect_wrote("T", "marked-disputed")
    L.retract("X")
    L.expect("T", grade="thin", disputed=False)
    L.expect_written(("T", "restored"))


def h20_contradiction_established(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "T", "V")
    maker(L, "N", "m1")
    L.contradiction("X", "N", "T", "m1")
    L.later(days=1)
    L.act("copy", "N")
    L.expect_made("X", "stands")
    L.expect("T", grade="established", disputed=False)
    L.expect_wrote("T")


def h21_capped_marked(L):
    L.setting()
    turns(L, "U1", "U2", "U3")
    maker(L, "N", "m1")
    maker(L, "N2", "m2")
    L.contradiction("X", "N", "N2", "m1")
    L.later(days=1)
    L.act("copy", "N")
    L.expect_made("X", "stands")
    L.expect("N2", counted="established", capped="thin", cap=True, grade="disputed", disputed=True)
    L.expect_written(("N", "promoted"), ("N2", "marked-disputed"))


def h22_place(L):
    L.setting()
    L.exchange("T", "s1")
    L.expect("T", place="b1", source="default")
    L.place("T", "b2", by="model", session="s1")
    L.expect("T", place="b2", source="model")
    L.place("T", "b3", by="person")
    L.expect("T", place="b3", source="person")
    L.retract("T@person0")
    L.expect("T", place="b2", source="model")


def h23_refused_claims(L):
    L.setting()
    L.exchange("T", "s1")
    L.place("T", "b2", by="model", session="s9")
    L.expect("T", place="b1", source="default")
    L.place("T", "b1", by="model", session="s1")
    L.expect("T", place="b1", source="default")
    L.place("T", "b7", by="person")
    L.expect("T", place="b1", source="default")
    got = [c["state"] for c in L.view("T")["claims"]]
    require(got == ["refused", "same_as_default", "refused"], f"{L.name}: claim states {got}")


def h24_also(L):
    L.setting()
    L.exchange("T", "s1", also=("b6",))
    L.expect("T", place="b1", also=("b6",))
    L.place("T", None, also=("b2",), by="person")
    L.expect("T", place="b1", also=("b2",))


def h25_link_moved(L):
    L.setting()
    L.exchange("U", "s1")
    L.exchange("X", "s2", uses=uses(("U", Q)))
    L.propose("U", "X")
    L.expect("U", links=("X",), linked=("prompt", "turn-id", "later-citation", "link"))
    L.place("U", "b3", by="person")
    L.expect("U", links=("X",), place="b3")
    pair = ",".join(L.label(x) for x in sorted((L.ids["U"], L.ids["X"])))
    L.expect_wrote(pair, "confirmed")


def h26_link_retired(L):
    L.setting()
    turns(L, "A", "A2")
    L.exchange("B", "s2")
    L.confirmed("A", "B")
    L.expect("A", links=("B",), grade="established", counts=(6, 3, 1, 2))
    L.place("A", "b3", by="person")
    L.expect("A", links=(), grade="thin", counts=(6, 2, 1, 2))
    pair = ",".join(L.label(x) for x in sorted((L.ids["A"], L.ids["B"])))
    require(L.written[-1][0] == (pair, "retired"), f"{L.name}: wrote {L.written[-1]}")
    L.expect_wrote("A", "demoted")


def h27_joint_use(L):
    L.setting()
    L.exchange("A", "s1")
    L.exchange("B", "s2")
    L.act("attach", "A", "B")
    L.expect("A", adaptation=("setting", "attach"))
    L.expect("B", adaptation=("setting", "attach"))
    L.propose("A", "B")
    L.expect("A", links=("B",))


def h28_fade(L):
    L.setting()
    turns(L, "T", "E", "V")
    L.expect("E", grade="established", ticks=0)
    L.idle(periods=7)
    L.expect("E", ticks=1, state="in")
    L.expect_wrote("E", "fade-tick")
    L.idle(periods=7)
    L.expect("E", ticks=2)
    L.expect_wrote("E", "fade-tick")
    L.idle(periods=7)
    L.expect("E", ticks=3, state="faded")
    L.expect_wrote("E", "faded")
    L.idle(periods=7)
    L.expect("E", ticks=4, state="faded")
    L.expect_wrote("E")


def h29_roll_off(L):
    L.setting()
    L.exchange("T", "s1")
    L.idle(periods=1)
    L.expect("T", state="rolled-off")
    L.expect_wrote("T", "rolled-off")
    L.idle(periods=1)
    L.expect_wrote("T")


def h30_expiry(L):
    L.setting()
    turns(L, "U1", "U2", "U3")
    L.exchange("T", "s2")
    maker(L, "N", "m1")
    L.contradiction("X", "N", "T", "m1")
    L.act("copy", "N")
    L.expect("T", grade="disputed")
    L.idle(periods=1)
    L.expect("T", state="in")
    L.expect_wrote("T")
    L.idle(periods=1)
    L.expect("T", state="expired")
    L.expect_wrote("T", "expired")


def h31_lift_back(L):
    L.setting()
    turns(L, "T", "U")
    L.idle(periods=1)
    L.expect("U", state="rolled-off", grade="thin")
    L.later(days=1)
    L.act("reuse", "U")
    L.expect("U", grade="established", state="in", adaptation=("setting", "open"))
    L.expect_written(("U", "promoted"))


def h32_demoted_out(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "E", "V")
    L.idle(periods=2)
    L.expect("E", grade="established", state="in")
    maker(L, "S", "m1", "supersession", "E")
    L.act("copy", "S")
    L.expect("E", grade="disputed", state="expired")
    L.expect_wrote("E", "demoted", "expired")


def h33_erasure(L):
    L.setting()
    turns(L, "T", "U")
    L.erase("T")
    L.expect("T", erased=True, grade="thin")
    L.expect_written()


def h36_erased_then_cited(L):
    L.setting()
    turns(L, "T", "U")
    L.exchange("X", "s2", uses=uses(("T", Q)))
    L.expect("T", linked=("prompt", "turn-id", "later-citation"))
    L.later(days=1)
    L.erase("T")
    L.exchange("Y", "s3", uses=uses(("T", Q)))
    L.act("copy", "T")
    L.expect("T", erased=True, linked=("prompt", "turn-id", "later-citation"), adaptation=("setting", "next-prompt",
                                                                                     "quoted-later-citation"))
    L.expect("Y", linked=("prompt", "turn-id"), constraint=("display-witness",))
    L.expect("X", linked=("prompt", "turn-id", "citation"))


def h34_import(L):
    L.setting()
    L.exchange("X", "s1", path="transcript", display=False)
    L.later(days=2)
    with L.batch():
        L.turn("I", "s1", path="import")
        L.witness("I", "X")
        L.place("I", "b1")
    L.exchange("J", "s1", path="import", display=False)
    L.expect("X", constraint=("witness",), adaptation=("setting", "copy"))
    L.expect("I", constraint=("witness",), matched=True)
    L.expect("J", grade="collapsed", matched=False)


def h35_quote_of_paste(L):
    L.setting()
    L.exchange("P", "s1", path="paste", display=False)
    L.exchange("X", "s2", uses=uses(("P", Q)))
    L.expect("X", linked=("prompt", "turn-id", "citation"), constraint=("display-witness", "quoted-citation"))
    L.expect("P", linked=("later-citation",), constraint=(), adaptation=("quoted-later-citation",), grade="collapsed")


def h37_later_witness(L):
    L.setting()
    L.exchange("P", "s1", path="paste", display=False)
    L.exchange("Y", "s2")
    L.later(secs=600)
    with L.batch():
        L.prompt("Dp", "s3")
        L.turn("D", "s3", prompt="Dp")
        L.witness("D")
        L.witness("D", "P")
        L.witness("D", "Y")
        L.place("D", "b1")
    L.expect("P", matched=True)


def h38_closed_twice(L):
    L.setting()
    L.exchange("T", "s1", close_with="Up")
    with L.batch():
        L.prompt("Vp", "s1")
        L.next_prompt("T", "Vp")
        L.witness("T")
    L.expect("T", constraint=("display-witness",), adaptation=("setting", "next-prompt"))


def h39_paste_in_batch(L):
    L.setting()
    with L.batch():
        L.prompt("Ap", "s1")
        L.turn("A", "s1", prompt="Ap")
        L.witness("A")
        L.turn("B", "s1", path="paste")
        L.witness("B", "A")
        L.place("A", "b1")
        L.place("B", "b1")
    L.expect("B", matched=True)


def h40_erased_then_pasted(L):
    L.setting()
    L.exchange("X", "s1")
    L.erase("X")
    L.later(secs=600)
    with L.batch():
        L.turn("P", "s1", path="paste")
        L.witness("P", "X")
        L.place("P", "b1")
    L.expect("P", constraint=(), matched=True)
    L.expect("X", erased=True, constraint=("display-witness",))


def h41_erased_in_batch(L):
    L.setting()
    L.exchange("U", "s1")
    L.exchange("V", "s2")
    L.later(secs=600)
    with L.batch():
        L.erase("U")
        L.prompt("Xp", "s3")
        L.turn("X", "s3", prompt="Xp")
        L.witness("X")
        L.use("X", "U")
        L.place("X", "b1")
    L.expect("X", linked=("prompt", "turn-id", "citation"))
    L.expect("U", erased=True, linked=("prompt", "turn-id"))
    L.later(secs=600)
    with L.batch():
        L.prompt("Yp", "s4")
        L.turn("Y", "s4", prompt="Yp")
        L.witness("Y")
        L.use("Y", "V")
        L.place("Y", "b1")
        L.erase("V")
    L.expect("V", erased=True, linked=("prompt", "turn-id", "later-citation"))


def h42_linked_then_erased(L):
    L.setting()
    turns(L, "A", "A2")
    L.exchange("B", "s2")
    L.confirmed("A", "B")
    L.erase("A")
    L.expect("A", erased=True, links=("B",))
    L.expect("B", links=("A",), linked=("prompt", "turn-id", "link"))


def h43_card_chat_off(L):
    L.setting()
    with L.batch():
        L.turn("K1", "c1", path="card", labels=[], turn="1")
        L.witness("K1")
        L.place("K1", "b1")
    L.setting(capture="off", applies="chat", session="c1")
    L.expect("K1", grade="collapsed", counts=(5, 0, 1, 0))
    L.setting(applies="chat", session="c1")
    L.expect("K1", grade="thin", counts=(5, 1, 1, 1), linked=("turn-id",), adaptation=("setting",))


def h44_misnamed_links(L):
    L.setting()
    L.exchange("A", "s1")
    with L.batch():
        L.turn("B", "s1", prompt="A", previous="Ap", labels=[x for x in ALL_LABELS if x != "turn-id"])
        L.witness("B")
        L.place("B", "b1")
    L.expect("B", linked=(), counts=(5, 0, 1, 1))


def h45_other_scope(L):
    L.setting()
    L.setting(capture="off", scope="other")
    L.exchange("T", "s1")
    L.setting(capture="off", scope="other")
    L.expect("T", adaptation=("setting",))


def h46_self_attach(L):
    L.setting()
    L.exchange("A", "s1")
    L.exchange("B", "s2")
    L.act("attach", "A", "A")
    L.expect("A", adaptation=("setting", "attach"))
    L.propose("A", "B")
    L.expect("A", links=())
    L.expect_written()
    L.act("attach", "A", "B")
    L.expect("A", links=("B",), adaptation=("setting", "attach"))
    L.expect("B", links=("A",), adaptation=("setting", "attach"))


def h47_demoted_twice(L):
    L.setting()
    turns(L, "U1", "U2", "U3", "E", "V")
    L.idle(periods=2)
    maker(L, "S", "m1", "supersession", "E")
    L.act("copy", "S")
    L.expect("E", grade="disputed", state="expired")
    L.expect_wrote("E", "demoted", "expired")
    L.retract("S")
    L.expect("E", grade="established", demoted=False)
    L.expect_wrote("E", "restored")
    maker(L, "S2", "m2", "supersession", "E")
    L.act("copy", "S2")
    L.expect("E", grade="disputed", state="expired")
    L.expect_wrote("E", "demoted")
    L.idle(periods=1)
    L.expect("E", grade="disputed", state="expired")
    L.expect_wrote("E", "expired")


def h48_disputed_then_quoted(L):
    L.setting()
    turns(L, "U1", "U2", "U3")
    L.exchange("T", "s2")
    L.exchange("T2", "s2", previous="T", closes="T")
    maker(L, "N", "m1")
    L.contradiction("X", "N", "T", "m1")
    L.later(days=1)
    L.act("copy", "N")
    L.expect_made("X", "stands")
    L.expect("T", counted="thin", grade="disputed", disputed=True)
    L.exchange("Tq", "q1", uses=uses(("T", Q)))
    L.expect_made("X", "stands")
    L.expect("T", counted="established", grade="established", disputed=False)
    L.expect_wrote("T", "restored")


def h49_note_linked_in_its_batch(L):
    L.setting()
    turns(L, "U1", "U2", "U3")
    # A model's note, and in its own write batch the person's attach of it
    # with U1 and plain code's proposal of the pair: the link the list
    # confirms is logged after the batch, so it lifts the note's cap, and
    # its recount is one list with it (sections 4.5 and 7.4).
    with L.batch():
        L.note("N", "m1")
        for cited in ("U1", "U2", "U3"):
            L.use("N", cited)
        L.place("N", "b1")
        L.act("attach", "N", "U1")
        L.propose("N", "U1")
    pair = ",".join(L.label(x) for x in sorted((L.ids["N"], L.ids["U1"])))
    L.expect_written(("N", "written"), (pair, "confirmed"), ("U1", "promoted"), ("N", "promoted"))
    L.expect("N", counts=(4, 4, 3, 2), counted="established", capped="established", grade="established",
             cap=False, links=("U1",), adaptation=("setting", "attach"))
    L.expect("U1", links=("N",), grade="established")
    own_batch_recount(L, "N", "U1", pair)


def h50_card_erased_before_chat(L):
    # A card erased before the chat setting that resolves its session: its
    # previous turn, turn id and setting would count from the setting's
    # seq, after its erasure, so none counts and nothing is due for it,
    # while the card left unerased gains them (readings 15 and 30).
    L.setting()
    with L.batch():
        L.turn("K1", "c1", path="card", labels=[], turn="1")
        L.witness("K1")
        L.place("K1", "b1")
    with L.batch():
        L.turn("K2", "c1", path="card", labels=[], previous="K1", turn="2")
        L.witness("K2")
        L.place("K2", "b1")
    L.erase("K2")
    L.expect_written()
    L.setting(applies="chat", session="c1")
    L.expect("K2", erased=True, grade="collapsed", counts=(5, 0, 1, 0), linked=(), adaptation=())
    L.expect("K1", grade="thin", counts=(5, 1, 1, 1), linked=("turn-id",), adaptation=("setting",))
    L.expect_written(("K1", "promoted"))


def h51_copied_both_sides_of_erasure(L):
    # The person copies a record, it is erased, and they copy it again the
    # same UTC day: the day's copy counts from its first seq, before the
    # erasure, so it stays (design 5; reading 30).
    L.setting()
    turns(L, "T", "U")
    first = L.seq(L.act("copy", "T"))
    L.erase("T")
    L.act("copy", "T")
    L.expect("T", erased=True, adaptation=("setting", "next-prompt", "copy"))
    require(L.view("T")["items"]["adaptation"][-1] == ["copy", str(first)], f"{L.name}: the copy counts from {first}")


def h52_also_of_a_linked_record(L):
    # A record whose link is confirmed gains only an "also" entry: its place
    # in force is the same, so it is no move and no link event is due
    # (reading 20).
    L.setting()
    L.exchange("U", "s1")
    L.exchange("X", "s2", uses=uses(("U", Q)))
    L.propose("U", "X")
    pair = ",".join(L.label(x) for x in sorted((L.ids["U"], L.ids["X"])))
    L.expect_wrote(pair, "confirmed")
    L.place("U", None, also=("b2",), by="person")
    L.expect("U", links=("X",), place="b1", also=("b2",))
    L.expect_written()


def h53_erased_twice(L):
    # A record erased, copied a day later and erased again: erasure counts
    # from its first seq, so the copy between the two never counts
    # (reading 30).
    L.setting()
    turns(L, "T", "U")
    L.erase("T")
    L.later(days=1)
    L.act("copy", "T")
    L.erase("T")
    L.expect("T", erased=True, adaptation=("setting", "next-prompt"))
    L.expect_written()


def h54_flagged_turn(L):
    # A model's flag of the second of three turns taints its session from
    # that turn on: the flagged turn and the third, not the first, nor
    # another session's later turn (reading 55).
    L.setting()
    L.exchange("A", "s1")
    L.exchange("B", "s1", previous="A")
    L.exchange("C", "s1", previous="B")
    L.flag("s1", "B")
    L.exchange("D", "s1", previous="C")
    L.exchange("E", "s2")
    for label, tainted in (("A", False), ("B", True), ("C", True), ("D", True), ("E", False)):
        L.expect(label, tainted=tainted)


def h55_cleared_turn(L):
    # The person clears the first of two turns a read tainted: that turn
    # is untainted, the second stays tainted, and so does a later one. The
    # cleared turn's quote, refused at its batch, stays refused: a batch's
    # decision is whole once the batch is (reading 55).
    L.setting()
    L.exchange("U", "s0")
    L.exchange("A", "s1")
    L.taint("s1", "web-fetch")
    L.exchange("B", "s1", previous="A", uses=uses(("U", Q)))
    L.exchange("C", "s1", previous="B")
    L.act("taint-cleared", "B")
    L.exchange("D", "s1", previous="C")
    for label, tainted in (("A", False), ("B", False), ("C", True), ("D", True)):
        L.expect(label, tainted=tainted)
    L.expect("B", linked=("prompt", "previous-turn", "turn-id"))


def lineage_case(L, how="forked", parent="s1", why_not=None, quoted=("U", Q)):
    """U in s0; X in s1 quotes it; s2's first turn F quotes it again, s2's
    record naming its parent as given (reading 56)."""
    L.setting()
    L.exchange("U", "s0", lineage=())
    L.exchange("X", "s1", uses=uses(quoted), lineage=())
    L.exchange("F", "s2", uses=uses(quoted), lineage=(how, parent, why_not))


def h56_fork_counts_once(L):
    # A fork's copied history quotes U again: the use counted in its parent
    # counts once, and the fork's reply still cites U (reading 56).
    lineage_case(L)
    L.expect("U", linked=("prompt", "turn-id", "later-citation"), adaptation=("setting", "quoted-later-citation"),
             constraint=("display-witness", "quote-constraint"))
    L.expect("F", linked=("prompt", "turn-id", "citation"), constraint=("display-witness", "quoted-citation"))


def h57_no_parent_counts_twice(L):
    # A fork whose client named no parent: its record says not-given, and
    # its quote counts again, a session alone (reading 56).
    lineage_case(L, "not-given", None)
    L.expect("U", linked=("prompt", "turn-id", "later-citation", "later-citation"),
             adaptation=("setting", "quoted-later-citation", "quoted-later-citation"),
             constraint=("display-witness", "quote-constraint", "quote-constraint"))


def h58_resume_counts_with_parent(L):
    # A resumed session counts with its parent, and so does a session
    # continued from it: one family across three sessions (reading 56).
    lineage_case(L, "resumed")
    L.exchange("G", "s3", uses=uses(("U", ID)), lineage=("continued", "s2"))
    L.expect("U", linked=("prompt", "turn-id", "later-citation"), adaptation=("setting", "quoted-later-citation"),
             constraint=("display-witness", "quote-constraint"))
    L.expect("G", linked=("prompt", "turn-id", "citation"), constraint=("display-witness",))


def h59_unknown_parent(L):
    # A parent never captured, as capture writes it, with no key and its
    # reason; and a parent key of no session record, as a hand-made log
    # could hold: each session counts alone (reading 56).
    lineage_case(L, "forked", None, "never-captured")
    L.exchange("G", "s3", uses=uses(("U", Q)), lineage=("forked", "s9"))
    L.expect("U", linked=("prompt", "turn-id", "later-citation", "later-citation", "later-citation"),
             adaptation=("setting", "quoted-later-citation", "quoted-later-citation", "quoted-later-citation"),
             constraint=("display-witness", "quote-constraint", "quote-constraint", "quote-constraint"))


def h60_looping_parent(L):
    # A chain that comes back to a session it passed, as a hand-made log
    # could hold: s2 names s3 and s3 names s2, so each counts alone; s4,
    # whose parent s2 is in the loop, counts alone too (reading 56).
    L.setting()
    L.exchange("U", "s0", lineage=())
    L.session("s3", "forked", "s2")
    L.exchange("X", "s2", uses=uses(("U", Q)), lineage=("forked", "s3"))
    L.exchange("F", "s3", uses=uses(("U", Q)))
    L.exchange("G", "s4", uses=uses(("U", Q)), lineage=("forked", "s2"))
    L.expect("U", linked=("prompt", "turn-id", "later-citation", "later-citation", "later-citation"),
             adaptation=("setting", "quoted-later-citation", "quoted-later-citation", "quoted-later-citation"),
             constraint=("display-witness", "quote-constraint", "quote-constraint", "quote-constraint"))


def h61_withdrawn_turn(L):
    # The person withdraws U, which A quoted, restores it and withdraws it
    # again: U's view says so each time, and its grade, its items and the
    # items its use gave A stay as they were. Nothing is due at any of the
    # three acts, so no grade or link event follows them (reading 58).
    L.setting()
    L.exchange("U", "s0")
    L.exchange("A", "s1", uses=uses(("U", Q)))
    before = {x: {k: v for k, v in L.view(x).items() if k != "withdrawn"} for x in ("U", "A")}
    for act, withdrawn in (("withdraw", True), ("restore", False), ("withdraw", True)):
        L.act(act, "U")
        L.expect_written()
        L.expect("U", withdrawn=withdrawn)
        L.expect("A", withdrawn=False)
        for x in ("U", "A"):
            got = {k: v for k, v in L.view(x).items() if k != "withdrawn"}
            require(got == before[x], f"{L.name}: a {act} changed {x}'s view")


def own_batch_recount(L, label, other, pair):
    """The last write batch with the events due before its proposal, the
    record's `written`, logged in it ahead of the proposal, as the writer
    never writes them: the list due at the proposal, folded in a write
    batch of its own, still lifts the cap, so once it is written in one
    write batch nothing is due (section 7.4)."""
    at = len(L.items) - len(L.written[-1])
    proposal, items = L.items[at - 1], L.items[:at - 1]
    st = state.State.as_of(items, len(items), L.state.shipped)
    for rec in st.due_events(st.head_period()) + [proposal["record"]]:
        item = {"seq": str(len(items) + 1), "received_at": proposal["received_at"], "id": profile.seal(rec)[0],
                "record": rec}
        st.apply(item)
        items.append(item)
    due = st.due_events(st.head_period())
    got = [(L.label(e["subject"]["key"]), e["content"]["inline"].get("event") or e["content"]["inline"]["state"])
           for e in due]
    require(got == [(pair, "confirmed"), (other, "promoted"), (label, "promoted")],
            f"{L.name}: in its own write batch the list due is {got}")
    later = profile.format_millis((profile.parse_at(proposal["received_at"])[0] + 1, 0))
    for rec in due:
        st.apply({"seq": str(st.head + 1), "received_at": later, "id": profile.seal(rec)[0], "record": rec})
    require(not st.due_events(st.head_period()), f"{L.name}: events still due after its own batch's list")


SCRIPTED = sorted(((name, fn) for name, fn in globals().items() if name[0] == "h" and name[1:].split("_")[0].isdigit()),
                  key=lambda x: int(x[0][1:].split("_")[0]))


def case_name(fn_name):
    n, slug = fn_name.split("_", 1)
    return f"H{n[1:]}-{slug.replace('_', '-')}"


# ---------------------------------------------------------------------------
# The seeded random logs (section 8.4)

MODES = ("b1", "b2", "b3", "b4", "b5", "b6")
COPY = decide.COPY_PATHS


def random_log(n):
    """A log of random writes and acts over three sessions and two model
    sessions, from the seed SEED-n, that no builder refuses."""
    rng = random.Random(f"{SEED}-{n}")
    L = Log(f"random-{n}")
    L.setting()
    last, graded, turns_, notes, claims, made, pairs = {}, [], [], [], [], [], set()
    retracted, erased = set(), set()

    def pick(seq):
        return seq[rng.randrange(len(seq))]

    for step in range(rng.randrange(18, 27)):
        r = rng.randrange(100)
        label = f"r{step}"
        if r < 35 or not graded:
            s = pick(("s1", "s2", "s3"))
            used = []
            if graded and rng.randrange(3) == 0:
                used = [(pick(graded), pick((Q, ID, ID_UNVERIFIED)))]
            path = pick(("hook-stop", "hook-stop", "transcript"))
            L.exchange(label, s, previous=last.get(s), closes=last.get(s) if rng.randrange(5) else None,
                       path=path, display=path == "hook-stop", place=pick(MODES), uses=uses(*used),
                       origin=pick(("person", "person", "automated")))
            last[s] = label
            graded.append(label)
            turns_.append(label)
        elif r < 45:
            with L.batch():
                L.turn(label, pick(("s1", "s2")), path=pick(COPY))
                if turns_ and rng.randrange(3):
                    L.witness(label, pick(turns_))
                L.place(label, "b1")
            graded.append(label)
            turns_.append(label)
        elif r < 55:
            cited = rng.sample(graded, min(len(graded), rng.randrange(1, 4)))
            L.write(label, pick(("m1", "m2")), uses=uses(*((c, Q) for c in cited)), place=pick(MODES))
            graded.append(label)
            notes.append(label)
        elif r < 60:
            L.write(label, pick(("m1", "m2")), "supersession", pick(graded),
                    uses=uses(*((c, Q) for c in rng.sample(graded, min(len(graded), 3)))))
            graded.append(label)
            made.append(label)
        elif r < 65 and notes:
            note, target = pick(notes), pick(graded)
            if note != target and (note, target) not in pairs:
                pairs.add((note, target))
                L.contradiction(label, note, target, pick(("m1", "m2")))
                made.append(label)
        elif r < 75:
            act = pick(("copy", "attach", "reuse"))
            others = rng.sample(graded, min(len(graded), rng.randrange(0, 3))) if act == "attach" else []
            x = pick(graded)
            L.act(act, x, *[o for o in others if o != x])
        elif r < 82:
            x = pick(graded)
            by = pick(("person", "model"))
            address = pick(MODES + ("b7",))
            also = [a for a in rng.sample(MODES, rng.randrange(0, 2)) if a != address]
            L.place(x, None if by == "person" and rng.randrange(4) == 0 else address, also, by,
                    session=pick(("s1", "s2", "m1")))
            claims.append(f"{x}@{by}{len([k for k in L.ids if k.startswith(f'{x}@{by}')]) - 1}")
        elif r < 85 and (claims or made):
            x = pick(claims + made)
            if x not in retracted:
                retracted.add(x)
                L.retract(x)
        elif r < 88:
            L.taint(pick(("s1", "s2", "s3", "m1", "m2")), pick(("web-fetch", "received", "outside-tool")))
        elif r < 92 and len(graded) >= 2:
            a, b = rng.sample(graded, 2)
            x, y = sorted((L.ids[a], L.ids[b]))
            latest = [i for i in L.items if i["record"]["kind"] == "link" and i["record"]["subject"]["key"] == f"{x},{y}"]
            if not latest or latest[-1]["record"]["content"]["inline"]["state"] != "confirmed":
                L.propose(a, b, pick(("shared-use", "joint-use")))
        elif r < 96:
            L.idle(periods=rng.randrange(1, 9))
        elif r < 98:
            x = pick(graded)
            if x not in erased:
                erased.add(x)
                L.erase(x)
        else:
            L.later(days=rng.randrange(1, 4))
    return L



# ---------------------------------------------------------------------------
# The refusals (section 3.2)


def refused_cases():
    """Each refusal of section 3.2's table, as a log whose last item the
    fold refuses, or a call it refuses; the fold is left as it was."""
    out = []

    def base(name):
        L = Log(name)
        L.setting()
        turns(L, "T", "U")
        return L

    def refuse(name, L, item, code):
        before = [L.state.record(r) for r in L.state.records()]
        head = L.state.head
        try:
            L.state.apply(item)
        except state.StateError as err:
            require(err.code == code, f"{name}: refused {err.code}, not {code}")
        else:
            raise Failed(f"{name}: the fold took the item")
        require(L.state.head == head and [L.state.record(r) for r in L.state.records()] == before,
                f"{name}: a refusal changed the fold")
        out.append({"name": name, "input": {"log": L.items + [item]}, "error": code})

    def item(L, rec, seq=None, received=None, rid=None):
        return {"seq": str(seq or len(L.items) + 1), "received_at": received or L.now(),
                "id": rid or profile.seal(rec)[0], "record": rec}

    def queued(L, build):
        """The record a builder would queue, unwritten."""
        L.queue = []
        build()
        (_, rec), = L.queue
        L.queue = None
        return rec

    L = base("Q1-seq-repeat")
    L.later(secs=5)
    rec = queued(L, lambda: L.taint("s1"))
    refuse("Q1-seq-repeat", L, item(L, rec, seq=len(L.items)), "seq-order")
    L = base("Q1-received-earlier")
    rec = queued(L, lambda: L.taint("s1"))
    refuse("Q1-received-earlier", L, item(L, rec, received=profile.format_millis((START, 0))), "seq-order")
    L = base("Q2-id")
    L.later(secs=5)
    rec = queued(L, lambda: L.taint("s1"))
    refuse("Q2-id", L, item(L, rec, rid=blob("not", "this")), "bad-record")
    L = base("Q2-profile")
    L.later(secs=5)
    rec = queued(L, lambda: L.taint("s1"))
    rec["content"]["inline"]["source"] = "radio"
    refuse("Q2-profile", L, item(L, rec), "bad-record")
    L = base("Q2-before-1970")
    rec = queued(L, lambda: L.taint("s1"))
    refuse("Q2-before-1970", L, item(L, rec, received=profile.format_millis((-1, 0))), "bad-record")
    L = base("Q2-repeated")
    L.later(secs=5)
    rec = L.items[-1]["record"]
    refuse("Q2-repeated", L, item(L, rec), "bad-record")
    L = base("Q3-unknown")
    L.later(secs=5)
    rec = queued(L, lambda: L.place("T", "b2", by="person"))
    rec["subject"]["key"] = blob("never", "logged")
    refuse("Q3-unknown", L, item(L, rec), "unknown-record")
    L = base("Q3-kind")
    L.later(secs=5)
    rec = queued(L, lambda: L.next_prompt("T", "Up"))
    rec["content"]["inline"]["prompt"] = L.ids["U"]
    refuse("Q3-kind", L, item(L, rec), "unknown-record")

    def bare(L):
        """A capture batch with no stored default: W, logged with no place."""
        L.later(secs=5)
        with L.batch():
            L.prompt("Wp", "s1")
            L.turn("W", "s1", prompt="Wp")
            L.witness("W")
        L.later(secs=5)

    L = base("Q3-claim-before-default")
    bare(L)
    rec = queued(L, lambda: L.place("W", "b2", by="person"))
    refuse("Q3-claim-before-default", L, item(L, rec), "unknown-record")
    L = base("Q4-use")
    L.later(secs=5)
    L.secs += 1
    L.queue = []
    L.use("U", "T")
    (_, rec), _ = L.queue
    L.queue = None
    refuse("Q4-use", L, item(L, rec), "outside-batch")
    L = base("Q4-witness")
    L.later(secs=5)
    rec = queued(L, lambda: L.witness("U", "T"))
    refuse("Q4-witness", L, item(L, rec), "outside-batch")
    L = base("Q5-contradiction")
    L.exchange("U2", "s1", previous="U", closes="U")
    L.exchange("U3", "s1", previous="U2", closes="U2")
    L.write("N", "m1", uses=uses(("T", Q), ("U", Q), ("U2", Q)))
    L.contradiction("X", "N", "U3", "m1")
    L.later(secs=5)
    rec = queued(L, lambda: L.contradiction("X2", "N", "U3", "m1"))
    refuse("Q5-contradiction", L, item(L, rec), "refused-batch")
    L = base("Q5-model-claim")
    L.later(secs=5)
    rec = queued(L, lambda: L.place("T", None, by="model", session="s1"))
    refuse("Q5-model-claim", L, item(L, rec), "refused-batch")
    L = base("Q5-claim-also")
    L.later(secs=5)
    rec = queued(L, lambda: L.place("T", "b2", also=("b2",), by="person"))
    refuse("Q5-claim-also", L, item(L, rec), "refused-batch")
    L = base("Q5-default-also")
    bare(L)
    rec = queued(L, lambda: L.place("W", "b1", also=("b1",)))
    refuse("Q5-default-also", L, item(L, rec), "refused-batch")
    L = base("Q6-period")
    now = L.state.head_period() + 1
    try:
        L.state.due_events(now)
    except state.StateError as err:
        require(err.code == "bad-period", f"Q6-period: refused {err.code}")
    else:
        raise Failed("Q6-period: due_events took another period")
    out.append({"name": "Q6-period", "input": {"log": L.items, "now": str(now)}, "error": "bad-period"})
    return out


# ---------------------------------------------------------------------------
# Question 5's sixth reading (section 9)


def stricter(case):
    """Each record whose final grade the stricter readings change, folding
    the case's log under each: (record id, default, lowest-level,
    cap-wins)."""
    finals = {}
    for reading in decide.READINGS:
        st = state.State.as_of(case["input"]["log"], len(case["input"]["log"]), state.Shipped(reading=reading))
        finals[reading] = {r: st.record(r)["grade"] for r in st.records()}
    return [(r,) + tuple(finals[x][r] for x in decide.READINGS) for r in finals["default"]
            if len({finals[x][r] for x in decide.READINGS}) > 1]


def build_all():
    """The three files' cases, and for each scripted session its records'
    labels by id."""
    sessions, labels = [], {}
    for fn_name, fn in SCRIPTED:
        L = Log(fn_name)
        fn(L)
        sessions.append(L.case(case_name(fn_name)))
        labels[case_name(fn_name)] = {v: k for k, v in L.ids.items()}
    randoms = [random_log(n).case(f"R{n}") for n in range(1, RANDOM_LOGS + 1)]
    require(len(sessions) >= 25, f"{len(sessions)} scripted sessions; foundation 5.5 asks for 25 or more")
    return sessions, randoms, refused_cases(), labels


def readings_rows(sessions, labels):
    """Section 9's table as the folds give it: [case, record, grade under
    each reading]."""
    return [[case["name"], labels[case["name"]][rid]] + list(got)
            for case in sessions for rid, *got in stricter(case)]


def ablation(sessions):
    """Section 10's removal: for each item, the first scripted session whose
    final views count it, folded again with the item never counted, which
    must change the session's final views: [item, case]."""
    rows = []
    for factor, names in state.FACTORS.items():
        for n in names:
            case = next((c for c in sessions if any(x == n for v in c["expect"]["final"]["records"]
                                                     for x, _ in v["items"][factor])), None)
            require(case is not None, f"no scripted session counts the {factor} item {n}")
            log = case["input"]["log"]
            st = state.State.as_of(log, len(log), state.Shipped(without=n))
            require([st.record(r) for r in st.records()] != case["expect"]["final"]["records"],
                    f"removing {n} changes nothing in {case['name']}")
            rows.append([f"{factor}: {n}", case["name"]])
    return rows


def table_rows(markdown, first):
    """The rows of the contract's table whose header's first cell is
    first, as lists of cells, or None."""
    lines = markdown.splitlines()
    for i, line in enumerate(lines):
        if line.startswith("|") and cells(line)[0] == first:
            rows = []
            for row in lines[i + 2:]:
                if not row.startswith("|"):
                    break
                rows.append(cells(row))
            return rows
    return None


def code(cell):
    return cell.strip("`")


BUILT = {}


def contract_problems(markdown, files):
    """What in the contract the build does not match (section 10): the
    Refusal table against ERRORS and the cases, the Item table against the
    reference's item names, the session table against every case, and
    section 9's table against the folds under the three readings."""
    out = []
    every = {c["name"]: c for f in files.values() for c in f["cases"]}
    rows = table_rows(markdown, "Refusal")
    if rows is None:
        out.append("no table headed Refusal")
    else:
        if [code(r[0]) for r in rows] != list(state.ERRORS):
            out.append(f"the Refusal table lists {[code(r[0]) for r in rows]}; ERRORS is {list(state.ERRORS)}")
        for r in rows:
            names = [code(x) for x in r[2].split(", ")] if len(r) > 2 else []
            if names != ["none"] and not all(every.get(n, {}).get("error") == code(r[0]) for n in names):
                out.append(f"the Refusal table's {r[0]}: {r[2] if len(r) > 2 else '?'} do not give it")
    rows = table_rows(markdown, "Item")
    want = [f"{f}: {n}" for f, names in state.FACTORS.items() for n in names]
    if rows is None:
        out.append("no table headed Item")
    elif [f"{r[1]}: {code(r[0])}" for r in rows] != want:
        out.append(f"the Item table lists {[(r[1], code(r[0])) for r in rows]}; the reference counts {want}")
    rows = table_rows(markdown, "Case")
    listed = [r[0] for r in rows] if rows else []
    for name in every:
        if name.split("-")[0] not in listed:
            out.append(f"case {name} is in no row of the session table")
    rows = table_rows(markdown, "Part")
    if rows is None:
        out.append("no table headed Part")
    elif [[code(x) for x in r[:2]] for r in rows] != BUILT["ablation"]:
        out.append(f"the Part table is {[[code(x) for x in r[:2]] for r in rows]}; removal gives {BUILT['ablation']}")
    rows = table_rows(markdown, "Vector case")
    if rows is None:
        out.append("no table headed Vector case")
    else:
        got = [[code(x) for x in r] for r in rows]
        if got != BUILT["readings"]:
            out.append(f"section 9's table is {got}; the folds give {BUILT['readings']}")
    return out


def build():
    try:
        sessions, randoms, refused, labels = build_all()
        BUILT["readings"] = readings_rows(sessions, labels)
        BUILT["ablation"] = ablation(sessions)
        files = {"sessions.json": envelope("section 8.3", sessions),
                 "random.json": envelope("section 8.4", randoms),
                 "refused.json": envelope("section 3.2", refused)}
        return files
    except Failed as err:
        raise SystemExit(f"state: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "state", build, errors=state.ERRORS, decimal_members=DECIMALS,
                      contract_checks=contract_problems))
