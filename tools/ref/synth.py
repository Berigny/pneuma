"""Scenarios in Python (docs/contracts/synth.md).

Standard library only, no floating point, no clock, file or network access
beyond the shipped sets and schemas the other references read. This is the
first implementation of the scenario format `pneuma-scenario/0`, its
pseudo-word generator and its runner; pneuma-synth (foundation step F4.7)
is the second, and the expectations in crates/pneuma-synth/scenarios/ come
from here, never from the Rust under test.

    Words(seed)               xorshift64* over 64-bit integers (section 2.1)
    words(seed, count)        that many pseudo-words, one space apart (2.2)
    text(spec)                a text's bytes: ASCII, utf8_hex, words or a
                              list of those (2.3)
    check(scenario)           the first problem with a scenario's form, as
                              ScenarioError (3)
    Run(scenario, codes)      a scenario's steps over the modelled vault of
                              tools/ref/capture.py, the fold, the exact
                              index and the recall set; each step's outcome
                              (sections 4 and 5)

A scenario is a dict as JSON carries it; every count, seq, seed and clock
step is a decimal string. Every check is explicit, never `assert`, so
`python3 -O` keeps them.
"""

import copy
import re

from . import capture, profile, recall, state, vault

FORMAT = "pneuma-scenario/0"
TABLE = "pneuma-syllables/0"
# Section 2.2: eight consonants, none a hex digit, times four vowels, so no
# pseudo-word is all hex digits.
CONSONANTS = "gklmnrvz"
VOWELS = "aiou"
SYLLABLES = tuple(c + v for c in CONSONANTS for v in VOWELS)
MULTIPLIER = 0x2545F4914F6CDD1D
MASK = (1 << 64) - 1
MIN_SYLLABLES = 2
MORE_SYLLABLES = 3

STEPS = ("capture", "paste", "idle", "recall", "clock", "export", "verify", "expect", "checkpoint", "erase",
         "backup", "anchor", "restore")
# Which anchor file a restore step opens the vault with (section 4.10).
RESTORE_ANCHORS = ("last", "none")
# The foundation's other steps, which the runner refuses with later-step
# (reading 3).
LATER = ("card", "get", "brief", "reply", "act", "place", "retract", "supersede", "contradict", "taint")
PLANTS = ("blob-byte", "object-row")
TARGETS = ("vault", "export")
EVENTS = ("prompt", "stop", "display", "tool", "end")
ERRORS = ("bad-format", "bad-member", "bad-text", "bad-decimal", "bad-step", "later-step", "bad-plant")
SETUP = ("name", "client", "scope", "caller", "vault_seed", "capture_seed", "signer_seed",
         "recovery", "setting_at", "vault_clock", "capture_clock", "clock")
# The person's id, for pastes: optional (reading 16).
PERSON = re.compile(r"human:[0-9a-f]{32}")
TOP = ("format", "name", "about", "setup", "names", "steps", "plants")
HEX = re.compile(r"(?:[0-9a-f]{2})+")
RECORD_ID = re.compile(r"sha256:[0-9a-f]{64}")
KEY = re.compile(r"[0-9a-f]{32}")
DECIMAL = re.compile(r"0|[1-9][0-9]*")
U64 = 1 << 64
SHIPPED = state.Shipped()


class ScenarioError(ValueError):
    """A scenario out of form, with one of ERRORS as its code."""

    def __init__(self, code, where=""):
        if code not in ERRORS:
            raise ValueError(f"{code!r} is not a scenario code")
        super().__init__(f"{code}: {where}" if where else code)
        self.code = code
        self.where = where


# -- 2. Text -----------------------------------------------------------------

class Words:
    """xorshift64* (Vigna 2016): x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
    the output is x times 0x2545F4914F6CDD1D, both mod 2^64. The seed is
    the first state and is never 0."""

    def __init__(self, seed):
        if not 0 < seed < U64:
            raise ScenarioError("bad-decimal", "a seed is 1 to 2^64 - 1")
        self.x = seed

    def next(self):
        x = self.x
        x ^= x >> 12
        x ^= (x << 25) & MASK
        x ^= x >> 27
        self.x = x
        return (x * MULTIPLIER) & MASK

    def word(self):
        """One pseudo-word: 2 + (the next output's top 32 bits mod 3)
        syllables, each the syllable at the next output's top five bits."""
        n = MIN_SYLLABLES + (self.next() >> 32) % MORE_SYLLABLES
        return "".join(SYLLABLES[self.next() >> 59] for _ in range(n))


def words(seed, count):
    """`count` pseudo-words from `seed`, one space apart."""
    w = Words(seed)
    return " ".join(w.word() for _ in range(count))


def decimal(value, where, below=U64):
    """A decimal string's value, below `below`; bad-decimal otherwise."""
    if not isinstance(value, str) or not DECIMAL.fullmatch(value) or int(value) >= below:
        raise ScenarioError("bad-decimal", where)
    return int(value)


def _piece(spec, where):
    if isinstance(spec, str):
        if not spec.isascii() or not spec.isprintable():
            raise ScenarioError("bad-text", where)
        return spec.encode()
    if isinstance(spec, dict) and set(spec) == {"words"}:
        w = spec["words"]
        if not isinstance(w, dict) or set(w) != {"seed", "count"}:
            raise ScenarioError("bad-text", where)
        return words(decimal(w["seed"], where), decimal(w["count"], where, 1 << 16)).encode()
    if isinstance(spec, dict) and "utf8_hex" in spec and set(spec) <= {"utf8_hex", "note"}:
        h = spec["utf8_hex"]
        if not isinstance(h, str) or not (h == "" or HEX.fullmatch(h)) or not isinstance(spec.get("note", ""), str):
            raise ScenarioError("bad-text", where)
        try:
            bytes.fromhex(h).decode("utf-8")
        except UnicodeDecodeError:
            raise ScenarioError("bad-text", where) from None
        return bytes.fromhex(h)
    raise ScenarioError("bad-text", where)


def text(spec, where="text"):
    """A text's bytes: a printable ASCII string, a utf8_hex carrier, a
    words spec, or a list of those joined with nothing between."""
    if isinstance(spec, list):
        return b"".join(_piece(p, f"{where}[{i}]") for i, p in enumerate(spec))
    return _piece(spec, where)


# -- 3. Form -----------------------------------------------------------------

def _members(value, required, optional, where):
    if not isinstance(value, dict):
        raise ScenarioError("bad-member", where)
    missing = [m for m in required if m not in value]
    extra = [m for m in value if m not in required and m not in optional]
    if missing or extra:
        raise ScenarioError("bad-member", where)


def _event(e, where):
    if not isinstance(e, dict) or e.get("event") not in EVENTS:
        raise ScenarioError("bad-member", f"{where}.event")
    kind = e["event"]
    if kind == "end":
        _members(e, ("event", "session"), ("client",), where)
    elif kind == "tool":
        _members(e, ("event", "session", "turn", "kind", "input", "output"), ("client",), where)
        for part in ("input", "output"):
            _members(e[part], ("form", "text"), (), f"{where}.{part}")
            if e[part]["form"] not in ("text", "json"):
                raise ScenarioError("bad-member", f"{where}.{part}.form")
            text(e[part]["text"], f"{where}.{part}.text")
    else:
        _members(e, ("event", "session", "turn", "text"), ("client", "event_id", "labels", "origin"), where)
        text(e["text"], f"{where}.text")
    for m in ("session", "turn", "kind", "event_id", "client", "origin"):
        if m in e and not isinstance(e[m], str):
            raise ScenarioError("bad-member", f"{where}.{m}")


def _step(s, where):
    if not isinstance(s, dict) or not isinstance(s.get("step"), str):
        raise ScenarioError("bad-step", where)
    name = s["step"]
    if name in LATER:
        raise ScenarioError("later-step", f"{where}: {name}")
    if name not in STEPS:
        raise ScenarioError("bad-step", f"{where}: {name}")
    more = {"capture": ("event",), "paste": ("session", "id", "text"), "recall": ("query",),
            "clock": ("advance",), "verify": ("of",), "erase": ("record", "by"),
            "restore": ("secret", "anchor_file")}.get(name, ())
    _members(s, ("step",) + more, ("expect",), where)
    if name == "capture":
        _event(s["event"], f"{where}.event")
    elif name == "paste":
        for m in ("session", "id"):
            if not isinstance(s[m], str):
                raise ScenarioError("bad-member", f"{where}.{m}")
        text(s["text"], f"{where}.text")
    elif name == "recall":
        q = s["query"]
        _members(q, ("text",), ("place", "includes", "cites", "limit"), f"{where}.query")
        text(q["text"], f"{where}.query.text")
        for m in ("place", "includes", "cites"):
            if m in q and not isinstance(q[m], str):
                raise ScenarioError("bad-member", f"{where}.query.{m}")
        if "limit" in q:
            decimal(q["limit"], f"{where}.query.limit", 1 << 32)
    elif name == "clock":
        decimal(s["advance"], f"{where}.advance", 1 << 53)
    elif name == "verify" and s["of"] not in TARGETS:
        raise ScenarioError("bad-member", f"{where}.of")
    elif name == "erase":
        if not (isinstance(s["record"], str) and RECORD_ID.fullmatch(s["record"])):
            raise ScenarioError("bad-member", f"{where}.record")
        if not (isinstance(s["by"], str) and PERSON.fullmatch(s["by"])):
            raise ScenarioError("bad-member", f"{where}.by")
    elif name == "restore":
        if not (isinstance(s["secret"], str) and len(s["secret"]) == 64 and HEX.fullmatch(s["secret"])):
            raise ScenarioError("bad-member", f"{where}.secret")
        if s["anchor_file"] not in RESTORE_ANCHORS:
            raise ScenarioError("bad-member", f"{where}.anchor_file")


def check(scenario):
    """Raise ScenarioError for the first problem with a scenario's form, in
    document order: its members, its setup, each step, each plant."""
    _members(scenario, ("format", "name", "setup", "steps"), ("about", "names", "plants"), "$")
    if scenario["format"] != FORMAT:
        raise ScenarioError("bad-format", "$.format")
    setup = scenario["setup"]
    _members(setup, SETUP, ("person",), "$.setup")
    if "person" in setup and not (isinstance(setup["person"], str) and PERSON.fullmatch(setup["person"])):
        raise ScenarioError("bad-member", "$.setup.person")
    for m in ("vault_seed", "capture_seed", "signer_seed", "recovery"):
        if not isinstance(setup[m], str) or not HEX.fullmatch(setup[m]):
            raise ScenarioError("bad-member", f"$.setup.{m}")
    for m in ("signer_seed", "recovery"):
        if len(setup[m]) != 64:
            raise ScenarioError("bad-member", f"$.setup.{m}")
    for m in ("scope", "caller"):
        if not isinstance(setup[m], str) or not KEY.fullmatch(setup[m]):
            raise ScenarioError("bad-member", f"$.setup.{m}")
    for m in ("setting_at", "clock"):
        _time(setup[m], f"$.setup.{m}")
    for m in ("vault_clock", "capture_clock"):
        if not isinstance(setup[m], list):
            raise ScenarioError("bad-member", f"$.setup.{m}")
        for i, t in enumerate(setup[m]):
            _time(t, f"$.setup.{m}[{i}]")
    if not isinstance(scenario["steps"], list) or not scenario["steps"]:
        raise ScenarioError("bad-step", "$.steps")
    for i, s in enumerate(scenario["steps"]):
        _step(s, f"$.steps[{i}]")
    plants = scenario.get("plants", [])
    if not isinstance(plants, list):
        raise ScenarioError("bad-plant", "$.plants")
    for i, p in enumerate(plants):
        where = f"$.plants[{i}]"
        _members(p, ("plant", "record", "after", "steps"), (), where)
        if p["plant"] not in PLANTS:
            raise ScenarioError("bad-plant", f"{where}.plant")
        if decimal(p["after"], f"{where}.after") > len(scenario["steps"]):
            raise ScenarioError("bad-plant", f"{where}.after")
        if not isinstance(p["steps"], list):
            raise ScenarioError("bad-plant", f"{where}.steps")
        for j, s in enumerate(p["steps"]):
            _step(s, f"{where}.steps[{j}]")


def _time(t, where):
    try:
        profile.parse_at(t)
    except (ValueError, TypeError, profile.ProfileError):
        raise ScenarioError("bad-member", where) from None


# -- 4. The run --------------------------------------------------------------

def setting(setup):
    """The project setting that turns capture on (foundation 6.1, care "by
    your setting"), written before any capture."""
    return {"kind": "setting", "subject": {"type": "scope", "key": setup["scope"]},
            "actor": {"kind": "service", "id": profile.SERVICE}, "at": setup["setting_at"], "prev": [],
            "content": {"inline": {"client": setup["client"], "applies-to": "project", "capture": "on",
                                   "session": []}}, "data": {}}


def term_key(seed):
    """The vault's term key: its fourth draw of 32 bytes, after the
    key-encryption key and the witness and id keys (vault.md, section 2.2)."""
    draw = vault.Seeded(seed).draw
    for _ in range(3):
        draw(32)
    return draw(32)


def _hexed(spec, where):
    return {"utf8_hex": text(spec, where).hex()}


def capture_event(e):
    """A scenario event as tools/ref/capture.py takes one: each text as its
    bytes in a utf8_hex carrier."""
    out = dict(e)
    if "text" in e:
        out["text"] = _hexed(e["text"], "text")
    for part in ("input", "output"):
        if part in e:
            out[part] = {"form": e[part]["form"], "text": _hexed(e[part]["text"], part)}
    return out


class _Capturer(capture.Capturer):
    """The reference capturer, drawing from the run's one stream and clock,
    and keeping each sealed blob's stored parts by its content hash."""

    def __init__(self, run):
        super().__init__(run.v, run.setup["scope"], bytes.fromhex(run.setup["capture_seed"]), [],
                         person=run.setup.get("person"))
        self.draw = run.capture_draw
        self.clock = run.capture_clock
        self.bodies = run.bodies
        self.witnesses = run.witnesses

    def sealing(self, sref, t, streams, key, keys, **more):
        got = super().sealing(sref, t, streams, key, keys, **more)
        parts, _ = capture.screen_streams(streams)
        self.bodies[got["hash"]] = [(form, data.decode("utf-8")) for _, form, data in parts]
        self.witnesses[got["hash"]] = self.vault.witness_hash(capture._bytes(t))
        return got


class Run:
    """A scenario's steps over the modelled vault (tools/ref/capture.py),
    the fold (tools/ref/state.py), the exact index and the recall set
    (tools/ref/recall.py). `codes(place, citations, constraint, adaptation,
    also)` gives a record's codes by name; the generator passes the
    codes-and-walks reference's walk rule. `fails` names the records whose
    check through the vault fails (a plant)."""

    def __init__(self, scenario, codes):
        check(scenario)
        self.setup = s = scenario["setup"]
        self.codes_of = codes
        self.v = capture.Vault(bytes.fromhex(s["vault_seed"]), s["vault_clock"], setting(s))
        self.capture_draw = vault.Seeded(bytes.fromhex(s["capture_seed"])).draw
        self.capture_clock = list(s["capture_clock"])
        self.bodies = {}
        self.witnesses = {}
        self.capturer = None
        # The key file's generation, 1 at init and one more at each erasure,
        # and the size each checkpoint covers (vault contract, sections 14
        # and 15).
        self.generation = 1
        self.checkpoints = []
        # Each backup's vault, generation and checkpoints, and each anchor
        # file's size, listed tombstones and the records it covers
        # (section 4.10).
        self.backups = []
        self.anchors = []
        self.st = state.State(SHIPPED)
        self.ix = recall.Index(term_key(bytes.fromhex(s["vault_seed"])))
        self.applied = 0
        self.plant = None
        self.now = profile.parse_at(s["clock"])
        self.fails = set()
        self.catch_up()

    # Keeping the fold and the index in step with the log.

    def catch_up(self):
        for item in self.v.items[self.applied:]:
            self.st.apply(item)
            rec = item["record"]
            blob = rec["content"].get("hash")
            self.ix.apply({"seq": item["seq"], "id": item["id"], "kind": rec["kind"], "data": rec["data"],
                           "blob": blob is not None, "parts": self.bodies.get(blob),
                           "erases": rec["subject"]["key"] if rec["kind"] == "erasure" else None})
        self.applied = len(self.v.items)

    def append(self, records):
        """Events appended as one batch: the batch takes the vault clock's
        next reading, and a record the log holds already is CER's
        duplicate, which adds no line (vault.md, section 8.2)."""
        held = {i["id"] for i in self.v.items}
        fresh = [r for r in records if profile.seal(r)[0] not in held]
        if len(fresh) != len(records):
            if fresh:
                raise ScenarioError("bad-step", "a batch both held and new")
            self.v.next += 1
            return [profile.seal(r)[0] for r in records]
        ids = self.v.write(records, {})
        self.catch_up()
        return ids

    def kind_of(self, rid):
        return next(i["record"]["kind"] for i in self.v.items if i["id"] == rid)

    def step(self, s):
        """One step's outcome, as the scenario's `expect` holds it."""
        return getattr(self, "_" + s["step"])(s)

    def _capture(self, s):
        return self._deliver(capture_event(s["event"]))

    def _paste(self, s):
        """The person's paste, delivered to the run's capturer as a
        capture is (contract section 4.2)."""
        return self._deliver({"event": "paste", "session": s["session"], "id": s["id"],
                              "text": _hexed(s["text"], "text")})

    def _deliver(self, e):
        if self.capturer is None:
            self.capturer = _Capturer(self)
        got = self.capturer.on_event(e)
        self.catch_up()
        if got is None:
            return {"outcome": "none"}
        outcome, ids = got
        out = {"outcome": outcome, "records": list(ids)}
        turns = [rid for rid in ids if self.kind_of(rid) == "turn"]
        if outcome == "new" and turns:
            view = self.st.record(turns[0])
            out["turn"] = {"record": turns[0], "grade": view["grade"], "score": view["score"]}
        return out

    def _idle(self, s):
        due = self.st.due_events(self.st.head_period())
        ids = self.append(due) if due else []
        return {"records": ids}

    def _recall(self, s):
        q = s["query"]
        limit = decimal(q.get("limit", str(recall.LIMIT)), "limit", 1 << 32)
        query = {"limit": str(limit)}
        if "cites" in q:
            query["cites"] = q["cites"]
        refused = recall.refusals(query)
        if refused:
            return {"refused": refused}
        words_ = text(q["text"]).decode("utf-8")
        scope = (self.setup["client"], self.setup["scope"])
        found = recall.recall_terms(self.ix, scope, words_)
        held, unknown = {}, 0
        for _, ids in found:
            if ids is None:
                unknown += 1
                continue
            for rid in ids:
                held[rid] = held.get(rid, 0) + 1
        period = profile.period_of(self.now)
        cands = []
        for rid in sorted(held):
            view = self.st.record(rid, period)
            if view is None or rid not in self.ix.docs:
                continue
            c = {"record": rid, "seq": view["seq"], "kind": view["kind"], "written": view["written"],
                 "grade": view["grade"], "score": view["score"], "ticks": view["ticks"],
                 "erased": view["erased"], "withdrawn": view["withdrawn"],
                 "also": [] if view["place"] is None else list(view["place"]["also"]),
                 "citations": str(sum(1 for f in view["items"].values() for n, _ in f if n == "citation")),
                 "terms": str(held[rid])}
            path = self.ix.docs[rid]["path"]
            if path is not None:
                c["path"] = path
            if view["matched"] is not None:
                c["matched"] = view["matched"]
            if view["place"] is not None:
                c["place"] = view["place"]["place"]
            cands.append(c)
        search = {"read": str(self.st.head), "now": str(period), "limit": str(limit), "of": str(len(found)),
                  "unknown": str(unknown)}
        for m in ("place", "includes", "cites"):
            if m in q:
                search[m] = q[m]
        a = recall.answer(search, cands, self.fails)
        caller = {"client": self.setup["client"], "scope": self.setup["scope"], "session": self.setup["caller"]}
        now = profile.format_millis(self.now)
        record = recall.use_record(caller, now, [h["record"] for h in a["hits"]])
        rid, canonical = profile.seal(record)
        for t in set(recall.terms(words_)):
            if t in canonical.lower():
                raise ScenarioError("bad-step", f"a use fact holds the query word {t!r}")
        self.append([record])
        return {"hits": [{"record": h["record"], "why": "; ".join(h["why"])} for h in a["hits"]],
                "abstain": a["abstain"], "why_not": a["why_not"], "unknown": a["unknown"],
                "checked": a["checked"], "use": rid}

    def _clock(self, s):
        ms = decimal(s["advance"], "advance", 1 << 53)
        secs, nanos = self.now
        total = nanos + (ms % 1000) * 1_000_000
        self.now = (secs + ms // 1000 + total // 1_000_000_000, total % 1_000_000_000)
        return {"now": profile.format_millis(self.now), "period": str(profile.period_of(self.now))}

    def codes(self):
        """Each placed record's codes by name, in record-id order."""
        out = []
        for rid in sorted(self.st.records()):
            view = self.st.record(rid)
            if view["place"] is None:
                continue
            citations = sum(1 for f in view["items"].values() for n, _ in f if n == "citation")
            got = self.codes_of(view["place"]["place"], citations, int(view["counts"]["constraint"]) > 0,
                                int(view["counts"]["adaptation"]) > 0, view["place"]["also"])
            out.append({"codes": got, "record": rid})
        return out

    def _export(self, s):
        return {"size": str(self.v.seq), "codes": self.codes()}

    def _checkpoint(self, s):
        """A checkpoint over every entry so far (vault contract, section
        14.1): the seq of its object and the size it covers."""
        size = self.v.checkpoint()
        self.checkpoints.append(size)
        return {"seq": str(size + 1), "size": str(size)}

    def erased(self):
        """The records a tombstone names, in byte order."""
        return sorted({i["record"]["subject"]["key"] for i in self.v.items if i["record"]["kind"] == "erasure"},
                      key=lambda r: r.encode("utf-8"))

    def matching_copies(self, rid):
        """A record's matching copies (vault contract, section 15.2): the
        turns of its client, session, turn key and prompt; the records a
        witness event joins to it, either way; the versions a fold names
        with it; and the records whose keyed witness hash is its own. Never
        the record itself or one erased already."""
        by_id = {i["id"]: i["record"] for i in self.v.items}
        rec = by_id[rid]
        out = set()
        mine = self.witnesses.get(rec["content"].get("hash"))
        for oid, other in by_id.items():
            inline = other["content"].get("inline", {})
            if other["kind"] == "turn" and all(rec["data"].get(f) == other["data"].get(f)
                                               for f in ("client", "session", "turn", "prompt")):
                out.add(oid)
            elif other["kind"] == "witness":
                copy = inline.get("copy")
                if other["subject"]["key"] == rid and isinstance(copy, str):
                    out.add(copy)
                elif copy == rid:
                    out.add(other["subject"]["key"])
            elif other["kind"] == "fold" and rid in inline.get("versions", []):
                out.update(inline["versions"])
            h = other["content"].get("hash")
            if mine is not None and h is not None and self.witnesses.get(h) == mine:
                out.add(oid)
        return out - {rid} - set(self.erased())

    def _erase(self, s):
        """The person's erasure of a blob record (vault contract, section
        15): its tombstone, appended as a batch of its own at the clock's
        next reading, lists what remains of it: its entry, object and
        exports; checkpoints when one covers its entry; events when another
        record names it; and its matching copies. The key file moves to the
        next generation. No key is kept (reading 31)."""
        rid = s["record"]
        item = next((i for i in self.v.items if i["id"] == rid), None)
        if item is None or "hash" not in item["record"]["content"] or rid in self.erased():
            raise ScenarioError("bad-step", f"{rid} is no blob record to erase")
        found = []
        if any(size >= int(item["seq"]) for size in self.checkpoints):
            found.append("checkpoints")
        if any(i["id"] != rid and _names(i["record"], rid) for i in self.v.items):
            found.append("events")
        copies = self.matching_copies(rid)
        self.generation += 1
        at = self.v.reading()
        rec = vault.tombstone(rid, s["by"], at, self.generation, found, copies, None)
        [tid] = self.v._log([rec], at)
        self.catch_up()
        inline = rec["content"]["inline"]
        return {"record": rid, "tombstone": tid, "at": at, "generation": inline["generation"],
                "remains": inline["remains"], "removed": inline["removed"], "copies": inline["copies"]}

    def _backup(self, s):
        """A backup of the vault folder (contract section 4.10): the vault
        closed, copied and opened again, a restart, so the capturer starts
        afresh; the head and the key file's generation."""
        self.capturer = None
        self.backups.append((copy.deepcopy(self.v), self.generation, list(self.checkpoints)))
        return {"head": str(self.v.seq), "generation": str(self.generation)}

    def _anchor(self, s):
        """The anchor file of the newest checkpoint (vault contract, section
        14): the size it covers and every tombstone among those entries, by
        seq and id."""
        if not self.checkpoints:
            raise ScenarioError("bad-step", "an anchor file needs a checkpoint")
        size = self.checkpoints[-1]
        covered = [i for i in self.v.items if int(i["seq"]) <= size]
        listed = [i for i in covered if i["record"]["kind"] == "erasure"]
        self.anchors.append({"size": size, "listed": listed, "covered": [i["id"] for i in covered]})
        return {"size": str(size), "tombstones": [{"seq": i["seq"], "id": i["id"]} for i in listed]}

    def _restore(self, s):
        """The last backup restored from the recovery secret and opened
        with the last anchor file or none (vault contract, section 17). The
        vault clock reads on from where it was. With the file: the log is
        behind when it ends before the file's size or lacks a listed
        tombstone, and then each listed tombstone it lacks whose record it
        holds as a blob record no tombstone names is re-applied, in seq
        order, as one batch of the tombstone and its erasure-reapplied event
        at the clock's next reading, the key file one generation on;
        otherwise unchecked as older when the file holds against the log
        and its last tombstone lies past the file's size, else checked.
        With none: unchecked. The fold and the index are built again and
        the capturer starts afresh."""
        if not self.backups:
            raise ScenarioError("bad-step", "a restore needs a backup")
        if s["anchor_file"] == "last" and not self.anchors:
            raise ScenarioError("bad-step", "a restore with the last anchor file needs one")
        restored, generation, checkpoints = copy.deepcopy(self.backups[-1])
        restored.next = self.v.next
        self.v, self.generation, self.checkpoints = restored, generation, checkpoints
        self.capturer = None
        out = {"check": "unchecked", "reapplied": []}
        if s["anchor_file"] == "none":
            out["why"] = "no-anchor"
        else:
            out.update(self._compare(self.anchors[-1]))
        self.st = state.State(SHIPPED)
        self.ix = recall.Index(term_key(bytes.fromhex(self.setup["vault_seed"])))
        self.applied = 0
        self.catch_up()
        out["head"] = str(self.v.seq)
        out["generation"] = str(self.generation)
        return out

    def _compare(self, a):
        held = {i["id"] for i in self.v.items}
        erased = set(self.erased())
        behind = self.v.seq < a["size"]
        todo = []
        for t in a["listed"]:
            if t["id"] in held:
                continue
            behind = True
            target = t["record"]["subject"]["key"]
            item = next((i for i in self.v.items if i["id"] == target), None)
            if item is not None and "hash" in item["record"]["content"] and target not in erased:
                erased.add(target)
                todo.append(t)
        if not behind:
            holds = a["size"] in self.checkpoints and \
                [i["id"] for i in self.v.items if int(i["seq"]) <= a["size"]] == a["covered"]
            last = max((int(i["seq"]) for i in self.v.items if i["record"]["kind"] == "erasure"), default=0)
            if holds and last > a["size"]:
                return {"check": "unchecked", "why": "older"}
            return {"check": "checked"}
        done = []
        for t in todo:
            self.generation += 1
            at = self.v.reading()
            event = vault.reapplied_event(t["id"], int(t["seq"]), a["size"], at)
            tid, eid = self.v._log([t["record"], event], at)
            done.append({"tombstone": tid, "record": t["record"]["subject"]["key"], "anchored": t["seq"],
                         "seq": str(self.v.seq - 1), "event": eid})
        return {"check": "behind", "reapplied": done}

    def _verify(self, s):
        """The verifier's report (contract section 4.6). With no plant it
        passes. After a blob-byte plant it is `blob-altered` for the record
        and nothing else (foundation 6.1, check 9). After an object-row
        plant it is the edited report (section 5.2)."""
        if self.plant is None:
            return self._report(self.st, [])
        kind, rid = self.plant
        if kind == "blob-byte":
            return self._report(self.st, [{"finding": "blob-altered", "record": rid}])
        return self._edited(rid)

    def _report(self, st, findings):
        return {"passed": not findings, "as_of": str(self.v.seq), "findings": findings, "erased": self.erased(),
                "grades": [{"record": rid, "grade": st.record(rid)["grade"]} for rid in sorted(st.records())]}

    def _edited(self, rid):
        """The report after one object row of `rid` is edited (contract
        section 5.2): CER's check fails the line, so the record leaves the
        fact log, and so does every record whose subject it is. The findings
        are `log-invalid` for the projection, naming no record, and for the
        line; `profile-invalid` for each record left out for its subject;
        and `grade-mismatch` for each grade event whose inline values the
        fold without them does not give, naming its subject. The grades are
        that fold's."""
        dropped = {rid} | {i["id"] for i in self.v.items if i["record"]["subject"]["key"] == rid}
        st = state.State(SHIPPED)
        mismatch = []
        for item in self.v.items:
            if item["id"] in dropped:
                continue
            rec = item["record"]
            if rec["kind"] == "grade":
                key = rec["subject"]["key"]
                due = [e["content"] for e in st.due_events(st.head_period()) if e["subject"]["key"] == key]
                if due != [rec["content"]]:
                    mismatch.append(key)
            st.apply(item)
        findings = [{"finding": "log-invalid"}, {"finding": "log-invalid", "record": rid}]
        findings += [{"finding": "profile-invalid", "record": i["id"]}
                     for i in self.v.items if i["id"] in dropped and i["id"] != rid]
        findings += [{"finding": "grade-mismatch", "record": key} for key in mismatch]
        return self._report(st, findings)

    def _expect(self, s):
        codes = {c["record"]: c["codes"] for c in self.codes()}
        out = []
        for rid in self.st.records():
            view = self.st.record(rid)
            rec = next(i["record"] for i in self.v.items if i["id"] == rid)
            out.append({"record": rid, "grade": view["grade"], "score": view["score"],
                        "product": _product(view["levels"]), "levels": view["levels"], "counts": view["counts"],
                        "place": None if view["place"] is None else view["place"]["place"],
                        "also": [] if view["place"] is None else view["place"]["also"],
                        "codes": codes.get(rid, {}), "screen": rec["data"].get("screen")})
        return {"head": str(self.v.seq), "records": out}


def _names(rec, rid):
    """Whether a record names an id: as its subject or one half of a pair,
    or as a string anywhere in its content or profile data."""
    def holds(d):
        if isinstance(d, str):
            return d == rid
        if isinstance(d, list):
            return any(holds(x) for x in d)
        if isinstance(d, dict):
            return any(holds(x) for x in d.values())
        return False
    return rid in rec["subject"]["key"].split(",") or holds(rec["content"].get("inline", {})) or holds(rec["data"])


def _product(levels):
    from . import grades
    return grades.product([int(x) for x in levels])


def outcomes(scenario, codes, steps=None, fails=(), plant=None):
    """Each step's outcome, in order: the scenario's steps, or the first
    `after` of them and then `steps` with `fails` failing their check and
    `plant`, (kind, record), made."""
    run = Run(scenario, codes)
    out = []
    for s in scenario["steps"] if steps is None else steps[0]:
        out.append(run.step(s))
    if steps is not None:
        run.fails = set(fails)
        run.plant = plant
        out = [run.step(s) for s in steps[1]]
    return out
