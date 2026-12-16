"""Capture in Python (docs/contracts/capture.md).

Standard library only: no clock, file or network access beyond the shipped
sets and schemas the other references read, and no floating point. This is
the first implementation of the capture contract: the stored parts layout
(section 2), the screen counts (section 3), the capturer's turns, keys and
draws (section 4), the batch of a closed turn (section 5) and the
adaptation events: automated prompts, pastes, capture cards and the
person's acts (section 8). pneuma-capture (foundation steps F4.4, F8.1a
and F8.1b) is the second, and spikes/vectors/capture/turns.json comes from
here.

    encode_body(parts)         the stored parts, as a blob's redacted bytes (2)
    decode_body(body)          the parts again, or CaptureError bad-body (2)
    screen_streams(streams)    each stream redacted, and the counts (3)
    Capturer(...)              hook events to batches over a modelled vault (4)
    build_batch(t)             a closed turn's records in batch order (5)
    CaptureError, ERRORS       a refusal (10)

A part or a stream is (kind, form, bytes): kind one of PART_KINDS, form
"text" or "json". Records are dicts, as tools/ref/profile.py carries them.
Every check is explicit, never `assert`, so `python3 -O` keeps them.
"""

from . import decide, match, profile, screen, state, vault

ERRORS = ("unknown-tool", "record", "bad-body", "vault", "fold", "copy-group", "not-own-session", "erased",
          "already-withdrawn", "not-withdrawn")
PART_KINDS = {"text": 1, "tool-use": 2, "tool-result": 3}
FORMS = {"text": 1, "json": 2}
PATHS = ("hook-stop", "display-hook", "paste", "card")
LABELS = ("actor", "client", "model", "prompt-origin", "turn-id")
ORIGINS = ("person", "automated")
CLIENTS = ("claude-code", "codex-cli", "cursor", "desktop", "other")
# The events of a turn a capturer takes, beside a tick (section 1).
EVENTS = ("prompt", "stop", "edit", "display", "tool", "end")
# The adaptation events (section 8): a paste, a chat's capture mode, a
# capture card's call and its shown hash, and the person's act. None closes
# a turn or settles a waiting prompt.
ADAPTATION_EVENTS = ("paste", "mode", "card", "shown", "act")
# The person's acts, the act kind's names.
ACTS = ("attach", "copy", "restore", "reuse", "taint-cleared", "withdraw")
# Section 9.3: the act that clears a record's taint, the person's alone.
CLEARED = "taint-cleared"
# Section 8.4: the person's withdrawal of a record and its restore.
WITHDRAW, RESTORE = "withdraw", "restore"
# The acts that name their record alone, with none with it.
ALONE = (CLEARED, WITHDRAW, RESTORE)
# Section 9.2: a model's flag of a turn of its own session.
FLAG = "flag"
# Section 10: a session's start, with the parent its client names, and the
# session record's names: how a session was made from its parent, and why a
# parent the client named is treated as not given.
START = "start"
HOWS = ("continued", "forked", "resumed")
NOT_GIVEN = ("loop", "never-captured")
# Section 11: the person's switch of capture on or off, for the project's
# hooks or a chat, and a gap's likely causes, in the order of GapCause::ALL.
SWITCH = "switch"
CAUSES = ("app-not-running", "capture-off", "hook-lost", "unknown")
# Section 9.4: the six tool kinds, the evidence set's enum `tool`; each
# client's hook tool names and their kinds; an MCP server's tool's prefix,
# and pneuma's own server, whose tools are of no kind.
TOOL_KINDS = ("web-fetch", "web-search", "outside-tool", "shell", "file-read", "file-edit")
HOOK_TOOLS = (
    ("claude-code", "WebFetch", "web-fetch"),
    ("claude-code", "WebSearch", "web-search"),
    ("claude-code", "Bash", "shell"),
    ("claude-code", "BashOutput", "shell"),
    ("claude-code", "KillShell", "shell"),
    ("claude-code", "Read", "file-read"),
    ("claude-code", "Grep", "file-read"),
    ("claude-code", "Glob", "file-read"),
    ("claude-code", "LS", "file-read"),
    ("claude-code", "NotebookRead", "file-read"),
    ("claude-code", "Edit", "file-edit"),
    ("claude-code", "MultiEdit", "file-edit"),
    ("claude-code", "Write", "file-edit"),
    ("claude-code", "NotebookEdit", "file-edit"),
    ("codex-cli", "web_search", "web-search"),
    ("codex-cli", "shell", "shell"),
    ("codex-cli", "local_shell", "shell"),
    ("codex-cli", "view_image", "file-read"),
    ("codex-cli", "apply_patch", "file-edit"),
    ("cursor", "web_search", "web-search"),
    ("cursor", "run_terminal_cmd", "shell"),
    ("cursor", "read_file", "file-read"),
    ("cursor", "list_dir", "file-read"),
    ("cursor", "grep_search", "file-read"),
    ("cursor", "file_search", "file-read"),
    ("cursor", "codebase_search", "file-read"),
    ("cursor", "edit_file", "file-edit"),
    ("cursor", "search_replace", "file-edit"),
    ("cursor", "delete_file", "file-edit"),
    ("desktop", "web_fetch", "web-fetch"),
    ("desktop", "web_search", "web-search"),
    ("desktop", "repl", "shell"),
)
MCP_PREFIX = "mcp__"
OWN_SERVER = "pneuma"


def tool_kind(client, name):
    """Section 9.4: the kind of a client's hook tool name, or
    `unknown-tool`."""
    for c, n, kind in HOOK_TOOLS:
        if c == client and n == name:
            return kind
    if name.startswith(MCP_PREFIX):
        server, sep, rest = name[len(MCP_PREFIX):].partition("__")
        if sep and server and rest and server != OWN_SERVER:
            return "outside-tool"
        raise CaptureError("unknown-tool")
    if client == "other" and name in TOOL_KINDS:
        return name
    raise CaptureError("unknown-tool")
# The parts of capture a removal test leaves out, in the order of
# CaptureRule::ALL (section 8.7).
CAPTURE_RULES = ("automated", "paste-match", "paste-repeat", "card-chain", "card-witness", "lineage",
                 "taint-read", "flag", "clear", "parent", "gap", "capture-off")
# What closes a turn, in the order of CloseCause::ALL (section 4.6): the
# next prompt or another event of a new turn id, the session's end, the
# idle timeout, and a delivery for a turn already closed, written at once.
CLOSE_CAUSES = ("next-prompt", "session-end", "idle-timeout", "late")
# A key a capturer draws, in bytes: 32 lowercase hex.
KEY_BYTES = 16
# CER's genesis entry and its attestation, then the six shipped sets'
# records: the log's lines before the setting.
GENESIS_LINES = 2
SHIPPED_SETS = 6
PART_HEADER = 6
# How many clock readings a batch waits for (vault contract, section 8.3).
CLOCK_READS = 100


class CaptureError(ValueError):
    """A refusal with one of ERRORS as its code."""

    def __init__(self, code, why=""):
        if code not in ERRORS:
            raise ValueError(f"{code!r} is not a capture code")
        super().__init__(f"{code}: {why}" if why else code)
        self.code = code
        self.why = why


# -- 2. Stored parts ---------------------------------------------------------

def encode_body(parts):
    """Each part as its kind byte, its form byte, its length in four bytes,
    big-endian, and its bytes."""
    out = bytearray()
    for kind, form, data in parts:
        if kind not in PART_KINDS or form not in FORMS:
            raise CaptureError("record", f"part {kind!r} {form!r}")
        if len(data) >= 1 << 32:
            raise CaptureError("record", "part too long")
        out += bytes((PART_KINDS[kind], FORMS[form])) + len(data).to_bytes(4, "big") + data
    return bytes(out)


def decode_body(body):
    by_kind = {v: k for k, v in PART_KINDS.items()}
    by_form = {v: k for k, v in FORMS.items()}
    out, at = [], 0
    while at < len(body):
        if len(body) - at < PART_HEADER:
            raise CaptureError("bad-body", "a part's header is cut short")
        kind, form = by_kind.get(body[at]), by_form.get(body[at + 1])
        if kind is None or form is None:
            raise CaptureError("bad-body", "unknown kind or form")
        n = int.from_bytes(body[at + 2:at + 6], "big")
        start = at + PART_HEADER
        if len(body) - start < n:
            raise CaptureError("bad-body", "a part is cut short")
        out.append((kind, form, bytes(body[start:start + n])))
        at = start + n
    return out


# -- 3. Screen counts --------------------------------------------------------

def zero_counts():
    return {c: 0 for c in screen.Class.ALL}


def screen_streams(streams):
    """Each stream redacted to a fixed point, then scanned for leftovers:
    the stored parts, and the counts summed over them."""
    redacted, left = zero_counts(), zero_counts()
    parts = []
    for kind, form, data in streams:
        r = screen.redact(data)
        for c, n in r["counts"].items():
            redacted[c] += n
        for c, n in screen.leftovers(r["bytes"]).items():
            left[c] += n
        parts.append((kind, form, r["bytes"]))
    return parts, {"redacted": redacted, "leftovers": left}


def screen_data(counts):
    """The profile data's `screen`."""
    by_name = lambda cs: {c.value: str(n) for c, n in cs.items()}  # noqa: E731
    return {"version": str(screen.VERSION), "redacted": by_name(counts["redacted"]),
            "leftovers": by_name(counts["leftovers"])}


# -- 5. The batch ------------------------------------------------------------

def _service(kind, subject, content, data, at):
    return {"kind": kind, "subject": subject, "actor": {"kind": "service", "id": profile.SERVICE},
            "at": at, "prev": [], "content": content, "data": data}


def _record(key):
    return {"type": "record", "key": key}


def _labels(labels):
    return [x for x in LABELS if x in labels]


def _flags(captured):
    return ["late"] if captured.get("late") else []


def build_batch(t, place_set=None):
    """A closed turn's records (section 5.2). t is a dict: client, scope,
    session, at, head {seq, received_at}, prompt, versions, copies,
    witnesses, carried, previous, closing, and lineage when the batch holds
    the session's first hook capture (section 10). A prompt is None, {"held": id}
    or {"new": captured, "origin"}; a version or a copy is {captured...,
    "path", "parts"}, a version also "person", the person's id for an edit;
    captured is {key, hash, turn, labels, screen, late}, screen the profile
    data's. A ref is {"in": i}, the batch's own version i, or {"held": id}.
    witnesses lists [subject, copy] refs; carried is the version carried
    forward, the subject of a copy's check and of the next-prompt event."""
    rs = place_set or decide.load("place")
    out = []

    def push(rec):
        try:
            rid, _ = profile.seal(rec)
        except (profile.ProfileError, ValueError) as e:
            raise CaptureError("record", str(e)) from None
        out.append(rec)
        return rid

    def prompt_id(p):
        if "held" in p:
            return p["held"]
        c = p["new"]
        return push(_service("prompt", {"type": "self", "key": c["key"]}, {"hash": c["hash"]}, {
            "client": t["client"], "scope": t["scope"], "session": t["session"], "turn": c["turn"],
            "origin": p["origin"], "labels": _labels(c["labels"]), "screen": c["screen"], "flags": _flags(c)},
            t["at"]))

    def turn_record(reply, prompt):
        rec = _service("turn", {"type": "self", "key": reply["key"]}, {"hash": reply["hash"]}, {
            "client": t["client"], "scope": t["scope"], "session": t["session"], "turn": reply["turn"],
            "path": reply["path"], "prompt": [prompt] if prompt else [],
            "previous": [t["previous"]] if t["previous"] else [], "labels": _labels(reply["labels"]),
            "screen": reply["screen"], "flags": _flags(reply)}, t["at"])
        if reply.get("person"):
            rec["actor"] = {"kind": "human", "id": reply["person"]}
        return rec

    def place_claim(reply, rid):
        got = decide.stored_default(rs, [{"kind": k} for k in reply["parts"]], [])
        return _service("place-claim", _record(rid),
                        {"inline": {"address": [got["place"]], "also": got["also"]}}, {}, t["at"])

    def derived(kind, subject, inline):
        read = profile.parse_at(t["head"]["received_at"])
        return _service(kind, _record(subject), {"inline": inline}, {
            "read": t["head"]["seq"], "period": str(profile.period_of(read)), "rules": [], "engine": [],
            "conclusions": [], "model": []}, profile.deterministic_at(read))

    ids = []

    def resolve(ref):
        if "held" in ref:
            return ref["held"]
        if ref["in"] >= len(ids):
            raise CaptureError("record", "a ref to a version not yet in the batch")
        return ids[ref["in"]]

    def witness(w):
        push(derived("witness", resolve(w[0]), {"copy": resolve(w[1])}))

    gap = t.get("gap")
    if gap is not None:
        # Section 11: the gap the turn showed, before everything of the turn.
        push(_service("not-captured", {"type": "session", "key": t["session"]}, {"inline": {
            "client": t["client"], "cause": gap["cause"], "after": gap["after"], "before": gap["before"]}}, {},
            t["at"]))
    prompt = prompt_id(t["prompt"]) if t["prompt"] else None
    for i, v in enumerate(t["versions"]):
        ids.append(push(turn_record(v, prompt)))
        for w in t["witnesses"]:
            if w[0] == {"in": i}:
                witness(w)
        push(place_claim(v, ids[i]))
    for w in t["witnesses"]:
        if "held" in w[0]:
            witness(w)
    for copy in t["copies"]:
        if t["carried"] is None:
            raise CaptureError("record", "a copy with no reply")
        cid = push(turn_record(copy, prompt))
        push(place_claim(copy, cid))
        push(derived("check", resolve(t["carried"]), {"check": "display-differs", "record": [cid]}))
    if t["closing"]:
        if t["carried"] is None or "in" not in t["carried"]:
            raise CaptureError("record", "a next prompt with no reply in the batch")
        closing = prompt_id(t["closing"])
        push(_service("next-prompt", _record(resolve(t["carried"])), {"inline": {"prompt": closing}}, {},
                      t["at"]))
    lineage = t.get("lineage")
    if lineage is not None:
        # Section 10: the session's record, with its first hook capture.
        push(_service("session", {"type": "session", "key": t["session"]}, {"inline": {
            "client": t["client"], "how": lineage["how"], "parent": lineage["parent"],
            "why-not": lineage["why-not"], "gaps": lineage["gaps"]}}, {}, t["at"]))
    return out


# -- 6. Copy groups ----------------------------------------------------------

def copy_groups(items, batch):
    """The copy groups of the batch whose record ids are `batch`, from the
    log `items` ({seq, id, record}) through the batch's last item (section
    6; decide contract, reading 74): the turns the witness events join, a
    display witness (a turn's own) left out and a turn erased before the
    batch left out, each group that holds a turn of the batch and another
    turn, in the order of the batch's first turn in each. Each is listed by
    decide.copy_group, so a group past 128 turns is cut; CaptureError
    copy-group when the batch's own turns and the two earliest of the log's
    of each capture path pass 128."""
    mine = set(batch)
    seqs = {i["id"]: int(i["seq"]) for i in items}
    first, last = min(seqs[r] for r in batch), max(seqs[r] for r in batch)
    turns = {i["id"]: i["record"] for i in items if i["record"]["kind"] == "turn"}
    gone = {i["record"]["subject"]["key"] for i in items
            if i["record"]["kind"] == "erasure" and int(i["seq"]) < first}
    label = {}
    for i in items:
        rec = i["record"]
        if rec["kind"] != "witness" or int(i["seq"]) > last:
            continue
        a, b = rec["subject"]["key"], rec["content"]["inline"]["copy"]
        if a == b:
            continue
        la, lb = label.setdefault(a, a), label.setdefault(b, b)
        for x in label:
            if label[x] == lb:
                label[x] = la
    out, done = [], set()
    for rid in batch:
        if rid not in turns or rid not in label or label[rid] in done:
            continue
        done.add(label[rid])
        group = sorted((x for x in label if label[x] == label[rid] and x in turns and x not in gone),
                       key=lambda x: seqs[x])
        own = [{"id": x, "seq": seqs[x], "path": turns[x]["data"]["path"]} for x in group if x in mine]
        # A batch is one run of the log, so a turn of the group that is not
        # the batch's own is before it.
        log = [{"id": x, "seq": seqs[x], "path": turns[x]["data"]["path"]} for x in group if x not in mine]
        if len(own) + len(log) < 2:
            continue
        try:
            out.append(decide.copy_group(own, log))
        except ValueError as e:
            raise CaptureError("copy-group", str(e)) from None
    return out


# -- 4. The capturer over a modelled vault -----------------------------------

class Vault:
    """What a capturer reads of the vault: its witness and id keys, drawn
    from its seed at init (the key-encryption key first, then the witness
    and id keys), its idempotency map, the receipts of each batch and its
    fact log's head. Init writes the genesis (two lines) at the first
    received time, the six shipped sets at the second and the setting at
    the third; each capture batch takes the next past the last batch's,
    reading at most CLOCK_READS times and refused with vault clock-behind
    when none is past it (vault contract, section 8.3)."""

    def __init__(self, seed, received, setting):
        draw = vault.Seeded(seed).draw
        draw(32)
        self.witness_key, self.id_key = draw(32), draw(32)
        self.received = list(received)
        self.map, self.batches = {}, {}
        # Each blob record's keyed witness hash, by its plaintext's content
        # hash before it is written and by its id after (vault contract,
        # section 15.2's map rows).
        self.witness_of, self.witness = {}, {}
        self.items = []
        self.seq = GENESIS_LINES + SHIPPED_SETS
        self._log([setting], self.received[2])
        self.next = 3

    def _log(self, records, received_at):
        ids = []
        for rec in records:
            rid, _ = profile.seal(rec)
            self.seq += 1
            self.items.append({"seq": str(self.seq), "received_at": received_at, "id": rid, "record": rec})
            ids.append(rid)
        self.last = received_at
        return ids

    def head(self):
        """The log's head: its seq and the last batch's received_at, a
        checkpoint's too (vault contract, section 14.1)."""
        return {"seq": str(self.seq), "received_at": self.last}

    def reading(self):
        """The received_at the next batch opens at: the clock's next reading
        past the last batch's, read at most CLOCK_READS times; vault
        clock-behind when none is past it (vault contract, section 8.3)."""
        for _ in range(CLOCK_READS):
            received_at = self.received[self.next]
            self.next += 1
            if received_at > self.last:
                return received_at
        raise CaptureError("vault", "clock-behind")

    def checkpoint(self):
        """A checkpoint over every entry so far, as a batch of its own: its
        object and attestation take the next two seqs, which no fact holds
        (vault contract, section 14.1). Gives the size it covers."""
        size = self.seq
        self.last = self.reading()
        self.seq += 2
        return size

    def facts(self):
        """The setting and the captures, numbered from 1: the fold the
        capturer keeps, without the shipped sets, which give no record a
        count."""
        return [dict(item, seq=str(n)) for n, item in enumerate(self.items, 1)]

    def idem_key(self, fields):
        return profile.idem_key(self.id_key, profile.idem_message(fields))

    def witness_hash(self, data):
        return vault.witness_hash(self.witness_key, data)

    def write(self, records, keys):
        """keys: each blob record's idempotency key, by its content hash."""
        ids = self._log(records, self.reading())
        for rec, rid in zip(records, ids):
            if rec["content"].get("hash") in self.witness_of:
                self.witness[rid] = self.witness_of[rec["content"]["hash"]]
            key = keys.get(rec["content"].get("hash"))
            if key is not None and key not in self.map:
                self.map[key] = rid
                self.batches[key] = ids
        return ids

    def matching_copies(self, rid):
        """A record's matching copies (vault contract, section 15.2): the
        turns of its client, session, turn key and prompt; the records a
        witness event joins to it, either way; the versions a fold names
        with it; and the records whose keyed witness hash is its own. Never
        the record itself; this vault erases nothing."""
        rec = next(i["record"] for i in self.items if i["id"] == rid)
        out = {other for other, h in self.witness.items() if rid in self.witness and h == self.witness[rid]}
        for item in self.items:
            other, oid = item["record"], item["id"]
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
        return out - {rid}


class Capturer:
    """Section 4: each session's open turn, closed by the next prompt or
    another event of a new turn id, the session's end or an idle timeout,
    then written through the vault's idempotency map; and each turn already
    closed, whose later deliveries are written at once (section 4.4). Keys
    and salts come from the capture seed: a session's key, then a turn's
    key, each the first time the capturer meets it; and for each new blob
    record of a batch, its own key and then its salt, in batch order. The
    clock is read once per written batch. `idle` is the idle timeout in
    milliseconds, a setting (None: none); `person` the person's id, for
    edits, pastes and acts; `without` a close cause the capturer leaves out
    (section 4.7), and `rule_off` a capture rule (section 8.7)."""

    def __init__(self, v, scope, seed, clock, idle=None, person=None, without=None, rule_off=None):
        if without is not None and without not in CLOSE_CAUSES:
            raise ValueError(f"no close cause {without!r}")
        if rule_off is not None and rule_off not in CAPTURE_RULES:
            raise ValueError(f"no capture rule {rule_off!r}")
        self.rule_off = rule_off
        # Section 8: each text's latest paste and latest capture by
        # another path, by text hash; each act's receipts by its session
        # and id; the lineage events that followed a batch, by its first
        # record; and the fold of the log with its own seqs.
        self.copies = {}
        self.acts = {}
        self.follows = {}
        # Section 9: each taint source's tool use's receipts by its session
        # and keyed hash, and each flag's by its session and record.
        self.reads = {}
        self.flags = {}
        # Section 10: each session's first start, with the parent its client
        # named or None, kept until its first hook capture writes it.
        self.starts = {}
        # Section 11: the project's latest setting of the scope, whether
        # capture is on by it, the offs while the capturer ran (a start
        # while off is one), and whether the log held a capture at start.
        self.project = {"setting": None, "on": True, "offs": 0}
        self.scanned = 0
        self.st = None
        self.folded = 0
        self.vault = v
        self.scope = scope
        self.draw = vault.Seeded(seed).draw
        self.clock = list(clock)
        self.idle = idle
        self.person = person
        self.without = without
        self.sessions = {}
        ev = decide.load("evidence")
        self.tools = set(decide.tool_kinds(ev))
        self.taint = set(decide.taint_sources(ev))
        self._switches()
        self.project["offs"] = 0 if self.project["on"] else 1
        self.project["before"] = any(i["record"]["kind"] in ("prompt", "turn") for i in v.items)

    def key(self):
        return self.draw(KEY_BYTES).hex()

    def on_event(self, e):
        """One event: None, ("new", ids) or ("already", ids); or
        CaptureError. A closing prompt whose close the vault or the fold
        refused waits: the session's next event of a turn, or its end,
        first closes the open turn again with it (section 4.2), and the
        event returns that close's outcome: what it closes itself is the
        waiting prompt's turn, whose prompt that batch already holds."""
        self._switches()
        kind = e["event"]
        if kind == SWITCH:
            return self._switch(e)
        if kind in ADAPTATION_EVENTS:
            return getattr(self, "_" + kind)(e)
        if kind == FLAG:
            return self._flag(e)
        if kind == START:
            self.starts.setdefault((e.get("client", "claude-code"), e["session"]), e.get("parent"))
            return None
        if kind == "tick":
            return self.tick(profile.parse_at(e["time"]))
        if kind not in EVENTS:
            raise ValueError(f"unknown event {kind!r}")
        if kind == "tool":
            if "hook" in e:
                e = dict(e, kind=tool_kind(e.get("client", "claude-code"), e["hook"]))
            if e["kind"] not in self.tools:
                raise CaptureError("unknown-tool")
        if kind == "edit" and self.person is None:
            raise CaptureError("record", "an edit with no person")
        if kind != "end" and not self.project["on"] and self.rule_off != "capture-off":
            # Section 11: while the project's capture is off, a hook event of
            # a turn writes nothing and is not met.
            return None
        sref = (e.get("client", "claude-code"), e["session"])
        settled = self.settle(sref)
        got = self.take(e, kind, sref)
        if sref in self.sessions:
            self.sessions[sref]["heard"] = None
        got = settled if settled is not None else got
        return self.read_taint(sref, e, got) if kind == "tool" else got

    # 9. Taint sources

    def read_taint(self, sref, e, got):
        """Section 9.1: after a tool use's arrival, which `got` reports, a
        taint source's `taint` event of the session, written at once. A
        second delivery of an equal tool use writes nothing, and returns
        the first's receipts when the arrival closed nothing."""
        if e["kind"] not in self.taint or self.rule_off == "taint-read":
            return got
        held = (sref, self.tool_hash(e))
        if held in self.reads:
            return ("already", self.reads[held]) if got is None else got
        more = self.vault.write([self.taint_event(self.sessions[sref]["key"], e["kind"], None)], {})
        self.reads[held] = more
        return ("new", (list(got[1]) if got is not None else []) + more)

    def _flag(self, e):
        """Section 9.2: a model's flag of a turn of its own session, a
        `taint` event naming the turn, written at once; `record` when the
        fold grades no such record, `not-own-session` when it is not the
        session's own. A second flag of the turn writes nothing and
        returns the first's receipts. A flag clears no taint and writes no
        grade."""
        if self.rule_off == "flag":
            return None
        sref = (e.get("client", "claude-code"), e["session"])
        held = (sref, e["record"])
        if held in self.flags:
            return ("already", self.flags[held])
        self.fold()
        if self.st.record(e["record"]) is None:
            raise CaptureError("record", "a flag of a record the fold does not grade")
        s = self.sessions.get(sref)
        if s is None or self.st.session_of(e["record"]) != s["key"]:
            raise CaptureError("not-own-session")
        ids = self.vault.write([self.taint_event(s["key"], FLAG, e["record"])], {})
        self.flags[held] = ids
        return ("new", ids)

    def taint_event(self, session, source, record):
        """A `taint` event of the session keyed `session`, by the service,
        at the capture clock."""
        return {"kind": "taint", "subject": {"type": "session", "key": session},
                "actor": {"kind": "service", "id": profile.SERVICE}, "at": self.clock.pop(0), "prev": [],
                "content": {"inline": {"source": source, "record": [record] if record else []}}, "data": {}}

    def tool_hash(self, e):
        """The keyed witness hash of a tool use's turn id, kind, input and
        output, each with its length: what the capturer keeps to know a
        second delivery."""
        out = b"t"
        for b in [e["turn"].encode(), e["kind"].encode(), e["input"]["form"].encode(), _bytes(e["input"]),
                  e["output"]["form"].encode(), _bytes(e["output"])]:
            out += len(b).to_bytes(8, "big") + b
        return self.vault.witness_hash(out)

    def settle(self, sref):
        s = self.sessions.get(sref)
        if s is None or s["waiting"] is None:
            return None
        p, s["waiting"] = s["waiting"], None
        return self.close_by(sref, p)

    def close_by(self, sref, p):
        try:
            return self.close(sref, p, "next-prompt")
        except CaptureError as err:
            if err.code in ("vault", "fold"):
                self.sessions[sref]["waiting"] = p
            raise

    # 4.1 Events of a turn

    def take(self, e, kind, sref):
        if kind == "end":
            if sref not in self.sessions or self.without == "session-end":
                return None
            return self.close(sref, None, "session-end")
        self.notice(sref, e["turn"], e.get("prior") if kind != "tool" else None)
        s = self.sessions[sref]
        open_id = self.open_id(sref)
        tid = e["turn"]
        if kind == "prompt":
            return self.prompt(sref, e, open_id)
        if open_id != tid and tid in s["seen"]:
            return self.late(sref, e, kind)
        if open_id not in (None, tid):
            # Another event of a new turn id closes the open turn as a
            # prompt would, with no closing prompt.
            if self.without == "next-prompt":
                return None
            got = self.close(sref, None, "next-prompt")
            self.arrive(sref, e, kind)
            return got
        self.arrive(sref, e, kind)
        return None

    def prompt(self, sref, e, open_id):
        s = self.sessions[sref]
        o = s["open"]
        tid = e["turn"]
        if open_id == tid:
            if o["prompt"] is None:
                o["prompt"] = e
            return None
        seen = s["seen"].get(tid)
        if seen is not None and seen["prompt"] is None:
            return self.late(sref, e, "prompt")
        if open_id is None:
            self.opened_by(sref, e)
            return None
        if self.without == "next-prompt":
            return None
        return self.close_by(sref, e)

    def arrive(self, sref, e, kind):
        """A stop, edit, display copy or tool use of the open turn: a second
        delivery of a stop, edit or tool use changes nothing. Display copies
        are kept, and the close keeps one per text."""
        o = self.sessions[sref]["open"]
        same = {"stop": ("stop", "edit"), "edit": ("stop", "edit"), "display": (), "tool": ("tool",)}[kind]
        if any(k in same and _bare(x) == _bare(e) for k, x in o["arrivals"]):
            return
        o["arrivals"].append((kind, e))

    def opened_by(self, sref, p):
        """A prompt opens the next turn; the last turn closed, when it has
        no reply, keeps it as its closing prompt. When that turn was closed
        by a prompt, this is that prompt."""
        s = self.sessions[sref]
        s["open"] = _empty()
        s["open"]["prompt"] = p
        last = s["seen"].get(s["last"]) if s["last"] is not None else None
        if p is not None and last is not None and last["carried"] is None:
            last["closing"] = p

    def open_id(self, sref):
        s = self.sessions.get(sref)
        if s is None:
            return None
        o = s["open"]
        if o["prompt"] is not None:
            return o["prompt"]["turn"]
        return o["arrivals"][0][1]["turn"] if o["arrivals"] else None

    def meet(self, sref, turn):
        if sref not in self.sessions:
            self.sessions[sref] = _session(self.key())
        s = self.sessions[sref]
        if turn not in s["turns"]:
            s["turns"][turn] = self.key()

    # 4.3 Keys

    def prompt_key(self, p):
        prompt = p.get("event_id", p["turn"])
        return self.vault.idem_key(profile.prompt_fields(p.get("client", "claude-code"),
                                                         p["session"].encode(), prompt.encode()))

    def turn_key(self, r, path):
        if "event_id" in r:
            delivery = ("event", r["event_id"].encode())
        else:
            delivery = ("witness", self.vault.witness_hash(_bytes(r)))
        return self.vault.idem_key(profile.turn_fields(r.get("client", "claude-code"), r["session"].encode(),
                                                       r["turn"].encode(), path, delivery))

    def text_hash(self, data):
        """What the capturer keeps of a reply's text to compare it later:
        the keyed witness hash of its witness normalisation, so two texts
        share a text hash just when same_text holds, and no text is kept."""
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            return self.vault.witness_hash(b"b" + data)
        return self.vault.witness_hash(b"u" + match.normalise(text, "witness").encode("utf-8"))

    # 4.2 Closing a turn

    def close(self, sref, closing, cause):
        s = self.sessions[sref]
        o = s["open"]
        tid = self.open_id(sref)
        if tid is None:
            self.opened_by(sref, closing)
            return None
        seen = s["seen"].get(tid) or _seen()
        stops = [(k, e) for k, e in o["arrivals"] if k in ("stop", "edit")]
        displays, hashes = [], []
        for k, e in o["arrivals"]:
            if k == "display" and self.text_hash(_bytes(e)) not in hashes:
                displays.append(e)
                hashes.append(self.text_hash(_bytes(e)))
        if stops:
            versions = [(e, "hook-stop", k == "edit") for k, e in stops]
            copies = displays
        else:
            versions = [(e, "display-hook", False) for e in displays]
            copies = []
        tools, left = _tools(o["arrivals"], [v[0] for v in versions])
        prompt_key = self.prompt_key(o["prompt"]) if o["prompt"] else None
        if not versions:
            return self.close_alone(sref, tid, seen, o, prompt_key, closing, cause, left)
        keys = [self.turn_key(e, path) for e, path, _ in versions]
        held = [self.vault.map.get(k) for k in keys]
        vprints = [self.text_hash(_bytes(e)) for e, _, _ in versions]
        # Display copies: each one equal to a version is its witness, the
        # last such version to arrive before it, else the first after it;
        # the others are kept as their own captures.
        pos = {id(e): n for n, (_, e) in enumerate(o["arrivals"])}
        shown, kept = [], []
        for d, dp in zip(copies, hashes):
            equal = [i for i, vp in enumerate(vprints) if vp == dp]
            before = [i for i in equal if pos[id(versions[i][0])] < pos[id(d)]]
            if equal:
                shown.append(before[-1] if before else equal[0])
            else:
                kept.append(d)
        ckeys = [self.turn_key(d, "display-hook") for d in kept]
        new_copies = [(d, k) for d, k in zip(kept, ckeys) if k not in self.vault.map]
        carried = len(versions) - 1
        witnessed = [held[i] for i in shown if held[i] is not None]
        if all(h is not None for h in held) and not new_copies:
            self.closed_turn(sref, tid, seen, cause, o, held, vprints, kept, witnessed, closing)
            return self.already(self.vault.batches[keys[carried]])
        sealed = {}
        prompt = self.new_prompt(sref, o["prompt"], prompt_key, sealed)
        index, new = {}, []
        for i, ((e, path, edit), key) in enumerate(zip(versions, keys)):
            if held[i] is None:
                index[i] = len(new)
                new.append(self.new_reply(sref, e, path, tools[i], key, sealed, edit=edit))

        def ref(i):
            return {"in": index[i]} if i in index else {"held": held[i]}

        witnesses, joined, fresh = [], [], set()
        earlier = list(seen["versions"])
        for i in range(len(versions)):
            if i in index:
                if i in shown:
                    witnesses.append([ref(i), ref(i)])
                twin = next((r for r, p in earlier if p == vprints[i]), None)
                if twin is not None:
                    witnesses.append([ref(i), twin])
                paste = self.paste_of(vprints[i], fresh)
                if paste is not None:
                    witnesses.append([ref(i), {"held": paste}])
                    joined.append(paste)
                fresh.add(vprints[i])
            earlier.append((ref(i), vprints[i]))
        copy_refs = [self.new_reply(sref, d, "display-hook", [], k, sealed) for d, k in new_copies]
        closing_ref = None
        if closing is not None and carried in index:
            closing_ref = self.new_prompt(sref, closing, self.prompt_key(closing), sealed)
        t = self.hooked(sref, prompt, new, copy_refs, witnesses, ref(carried), s["previous"], closing_ref,
                        gap=self.gap_of(sref, tid))
        records = build_batch(t)
        ids = self.write_turn(sref, t, records, sealed)
        written = _turn_ids(records, ids)
        got = [held[i] if held[i] is not None else written[index[i]] for i in range(len(versions))]
        for i in sorted(index):
            self.captured(vprints[i], got[i])
        self.closed_turn(sref, tid, seen, cause, o, got, vprints, kept, [got[i] for i in shown], closing)
        return self.followed(ids, joined)

    def close_alone(self, sref, tid, seen, o, prompt_key, closing, cause, left):
        """A turn with no reply: its prompt alone, if new, else nothing
        (reading 18). Its tools wait with it for a late reply."""
        s = self.sessions[sref]
        out = None
        prompt = seen["prompt"]
        if prompt_key is not None:
            if prompt_key in self.vault.map:
                prompt = self.vault.map[prompt_key]
                out = self.already(self.vault.batches[prompt_key])
            else:
                sealed = {}
                p = self.new_prompt(sref, o["prompt"], prompt_key, sealed)
                t = self.hooked(sref, p, [], [], [], None, s["previous"], None, gap=self.gap_of(sref, tid))
                records = build_batch(t)
                ids = self.write_turn(sref, t, records, sealed)
                prompt = _turn_ids(records, ids, "prompt")[0]
                out = ("new", ids)
        seen.update(cause=cause, prompt=prompt, previous=s["previous"], closing=closing,
                    tools=seen["tools"] + left)
        s["seen"][tid] = seen
        s["last"] = tid
        self.opened_by(sref, closing)
        return out

    def closed_turn(self, sref, tid, seen, cause, o, ids, hashes, kept, shown, closing):
        """After a close with a reply: what the capturer keeps of the turn,
        and the version carried forward."""
        s = self.sessions[sref]
        prompt = seen["prompt"]
        if o["prompt"] is not None:
            prompt = self.vault.map.get(self.prompt_key(o["prompt"]), prompt)
        # A turn closed again lists its held versions again: a repeat
        # changes no lookup, which finds by text hash.
        seen["versions"] += [({"held": rid}, p) for rid, p in zip(ids, hashes)]
        seen["copies"] += [self.text_hash(_bytes(d)) for d in kept]
        seen["shown"].update(shown)
        seen.update(cause=cause, prompt=prompt, previous=s["previous"], closing=None, carried=ids[-1], tools=[])
        s["seen"][tid] = seen
        s["last"] = tid
        s["previous"] = ids[-1]
        self.opened_by(sref, closing)

    # 4.4 Late deliveries

    def late(self, sref, e, kind):
        """A delivery for a turn already closed: written at once as its own
        capture, never into the batch that closed the turn. Flagged late
        when the session's end or the idle timeout closed it."""
        if self.without == "late":
            return None
        s = self.sessions[sref]
        tid = e["turn"]
        seen = s["seen"][tid]
        late = seen["cause"] in ("session-end", "idle-timeout")
        if kind == "tool":
            if e not in seen["tools"]:
                seen["tools"].append(e)
            return None
        if kind == "prompt":
            key = self.prompt_key(e)
            if key in self.vault.map:
                seen["prompt"] = self.vault.map[key]
                return self.already(self.vault.batches[key])
            sealed = {}
            p = self.new_prompt(sref, e, key, sealed, late=late)
            t = self.hooked(sref, p, [], [], [], None, seen["previous"], None)
            ids = self.write_turn(sref, t, build_batch(t), sealed)
            seen["prompt"] = ids[0]
            return ("new", ids)
        path = "display-hook" if kind == "display" else "hook-stop"
        key = self.turn_key(e, path)
        if key in self.vault.map:
            return self.already(self.vault.batches[key])
        p = self.text_hash(_bytes(e))
        prompt = {"held": seen["prompt"]} if seen["prompt"] else None
        if kind == "display" and seen["carried"] is not None:
            twins = [r for r, q in seen["versions"] if q == p]
            if twins:
                if twins[-1]["held"] in seen["shown"]:
                    return None
                t = self.closed(sref, None, [], [], [[twins[-1], twins[-1]]], None, seen["previous"], None)
                ids = self.vault.write(build_batch(t), {})
                seen["shown"].add(twins[-1]["held"])
                return ("new", ids)
            if p in seen["copies"]:
                return None
            sealed = {}
            copy = self.new_reply(sref, e, path, [], key, sealed, late=late)
            t = self.hooked(sref, prompt, [], [copy], [], {"held": seen["carried"]}, seen["previous"], None)
            ids = self.write_turn(sref, t, build_batch(t), sealed)
            seen["copies"].append(p)
            return ("new", ids)
        # A reply: the turn's first, which the closing prompt follows, or a
        # sibling of the reply written before.
        first = seen["carried"] is None
        sealed = {}
        reply = self.new_reply(sref, e, path, seen["tools"], key, sealed, edit=kind == "edit", late=late)
        twin = next((r for r, q in seen["versions"] if q == p), None)
        witnesses = [[{"in": 0}, twin]] if twin is not None else []
        paste = self.paste_of(p, ())
        if paste is not None:
            witnesses.append([{"in": 0}, {"held": paste}])
        closing = None
        if first and seen["closing"] is not None:
            closing = self.new_prompt(sref, seen["closing"], self.prompt_key(seen["closing"]), sealed)
        t = self.hooked(sref, prompt, [reply], [], witnesses, {"in": 0}, seen["previous"], closing)
        records = build_batch(t)
        ids = self.write_turn(sref, t, records, sealed)
        rid = _turn_ids(records, ids)[0]
        self.captured(p, rid)
        seen["versions"].append(({"held": rid}, p))
        seen["tools"] = []
        if first:
            seen["carried"], seen["closing"] = rid, None
            if s["last"] == tid:
                s["previous"] = rid
        return self.followed(ids, [paste] if paste is not None else [])

    # 4.5 The idle timeout

    def tick(self, now):
        """Time passed. The first tick after a session's last event marks
        when it was last heard; a session whose open turn was last heard
        the idle timeout or more before `now` is closed by it, in session
        order. Gives the receipts of every batch written or found held."""
        outs = []
        for sref in sorted(self.sessions, key=_session_order):
            s = self.sessions[sref]
            if s["heard"] is None:
                s["heard"] = now
            if self.idle is None or self.without == "idle-timeout":
                continue
            if self.open_id(sref) is None and s["waiting"] is None:
                continue
            if _elapsed_ms(s["heard"], now) < self.idle:
                continue
            got = self.settle(sref)
            if got is not None:
                outs.append(got)
            got = self.close(sref, None, "idle-timeout")
            if got is not None:
                outs.append(got)
        if not outs:
            return None
        outcome = "new" if any(o[0] == "new" for o in outs) else "already"
        return (outcome, [rid for o in outs for rid in o[1]])

    # 8. Adaptation events

    def _paste(self, e):
        """A paste (section 8.2): written at once as a turn of the paste
        path by the person, with no prompt, previous turn or provenance
        item, saved and not yet in recall. Equal to a capture by another
        path written before it, it joins the latest such capture by a
        witness: the match, a witness and the person's copy. Else, equal
        to an earlier paste, it joins the latest, which the fold counts as
        the person's copy and never as a witness."""
        if self.person is None:
            raise CaptureError("record", "a paste with no person")
        sref = (e.get("client", "claude-code"), e["session"])
        self.meet(sref, e["id"])
        data = _bytes(e)
        key = self.vault.idem_key(profile.turn_fields(sref[0], sref[1].encode(), e["id"].encode(), "paste",
                                                      ("witness", self.vault.witness_hash(data))))
        if key in self.vault.map:
            return self.already(self.vault.batches[key])
        h = self.text_hash(data)
        sealed = {}
        captured = self.sealing(sref, e, [("text", "text", data)], key, sealed,
                                turn=self.sessions[sref]["turns"][e["id"]], labels=[])
        captured["late"] = False
        reply = dict(captured, path="paste", parts=["text"], person=self.person)
        entry = self.copies.get(h, {"paste": None, "capture": None})
        joined = []
        if entry["capture"] is not None:
            if self.rule_off != "paste-match":
                joined.append(entry["capture"])
        elif entry["paste"] is not None and self.rule_off != "paste-repeat":
            joined.append(entry["paste"])
        t = self.closed(sref, None, [reply], [], [[{"in": 0}, {"held": j}] for j in joined], {"in": 0}, None,
                        None)
        records = build_batch(t)
        ids = self.vault.write(records, sealed)
        self.copies.setdefault(h, {"paste": None, "capture": None})["paste"] = _turn_ids(records, ids)[0]
        return self.followed(ids, joined)

    def _mode(self, e):
        """A chat's capture mode turned on (section 8.3): the chat's new
        session id, minted here, and its setting naming it, which resolves
        the session of the cards written under it. The cards are numbered
        again from the first."""
        sref = (e.get("client", "claude-code"), e["session"])
        k = self.key()
        if sref in self.sessions:
            self.sessions[sref].update(key=k, cards=[], recorded=False)
        else:
            self.sessions[sref] = _session(k)
        rec = {"kind": "setting", "subject": {"type": "scope", "key": k},
               "actor": {"kind": "service", "id": profile.SERVICE}, "at": self.clock.pop(0), "prev": [],
               "content": {"inline": {"client": sref[0], "applies-to": "chat", "capture": "on", "session": [k]}},
               "data": {}}
        ids = self.vault.write([rec], {})
        # Section 11: the chat's off replaces this setting.
        self.sessions[sref].update(chat=ids[0], off=False)
        return ("new", ids)

    def _card(self, e):
        """A capture card's call (section 8.3): the card written at once as
        the next turn of its chat's session, numbered under it, by the card
        path with no prompt or provenance item, its previous turn the
        session's card before it. It joins an equal paste no capture has
        matched, as a capture by another path does."""
        sref = (e.get("client", "claude-code"), e["session"])
        if sref in self.sessions and self.sessions[sref]["off"] and self.rule_off != "capture-off":
            # Section 11: a chat whose capture mode is off writes no card.
            return None
        if sref not in self.sessions:
            self.sessions[sref] = _session(self.key())
        s = self.sessions[sref]
        data = _bytes(e)
        number = str(len(s["cards"]) + 1)
        key = self.vault.idem_key(profile.turn_fields(sref[0], sref[1].encode(), number.encode(), "card",
                                                      ("witness", self.vault.witness_hash(data))))
        if key in self.vault.map:
            return self.already(self.vault.batches[key])
        turn = self.key()
        h = self.text_hash(data)
        sealed = {}
        captured = self.sealing(sref, e, [("text", "text", data)], key, sealed, turn=turn, labels=[])
        captured["late"] = False
        reply = dict(captured, path="card", parts=["text"])
        previous = s["cards"][-1]["id"] if s["cards"] and self.rule_off != "card-chain" else None
        paste = self.paste_of(h, ())
        witnesses = [[{"in": 0}, {"held": paste}]] if paste is not None else []
        t = self.closed(sref, None, [reply], [], witnesses, {"in": 0}, previous, None)
        records = build_batch(t)
        ids = self.vault.write(records, sealed)
        rid = _turn_ids(records, ids)[0]
        self.captured(h, rid)
        s["cards"].append({"id": rid, "shown": self.card_hash(vault.content_hash(data)), "witnessed": False})
        return self.followed(ids, [paste] if paste is not None else [])

    def card_hash(self, digest):
        """What the capturer keeps of a card's text to match its shown
        hash: the keyed witness hash of the content hash of its bytes."""
        return self.vault.witness_hash(b"c" + digest.encode())

    def _shown(self, e):
        """A card's shown hash (section 8.3): the content hash of the text
        it rendered. Equal to its own text's, its witness, written alone;
        any other, a second one, or one of a card not met, writes
        nothing."""
        sref = (e.get("client", "claude-code"), e["session"])
        s = self.sessions.get(sref)
        n = int(e["card"])
        if s is None or not 1 <= n <= len(s["cards"]) or self.rule_off == "card-witness":
            return None
        card = s["cards"][n - 1]
        if card["witnessed"] or card["shown"] != self.card_hash(e["hash"]):
            return None
        t = self.closed(sref, None, [], [], [[{"held": card["id"]}, {"held": card["id"]}]], None, None, None)
        ids = self.vault.write(build_batch(t), {})
        card["witnessed"] = True
        return ("new", ids)

    def _act(self, e):
        """The person's copy, reuse or attach, or their withdrawal or
        restore of a record (section 8.4), or their clearing of a record's
        taint (section 9.3): an act by the person, naming graded records
        only, written at once and followed by the lineage events due for
        the records it names, but a withdrawal or a restore, which is written
        alone. A clearing, a withdrawal and a restore name one record, with
        none `with` it. A withdrawal or a restore of an
        erased record is `erased`, a withdrawal of a withdrawn record
        `already-withdrawn` and a restore of one not withdrawn
        `not-withdrawn`. The app's id for the act keeps a second delivery
        from writing it again. A withdrawal, new or held, gives a third
        member: its record's matching copies the fold still serves, neither
        withdrawn nor erased, in byte order, for the app to offer to
        withdraw each (reading 58); nothing withdraws them with it."""
        if self.person is None:
            raise CaptureError("record", "an act with no person")
        if e["act"] not in ACTS:
            raise ValueError(f"unknown act {e['act']!r}")
        if e["act"] in ALONE and e.get("with"):
            raise CaptureError("record", "a clearing, withdrawal or restore with records with it")
        if e["act"] == CLEARED and self.rule_off == "clear":
            return None
        sref = (e.get("client", "claude-code"), e["session"])
        held = self.acts.get((sref, e["event_id"]))
        if held is not None:
            return self._with_copies(e, ("already", held))
        self.fold()
        named = [e["record"]] + list(e.get("with", []))
        if any(self.st.record(rid) is None for rid in named):
            raise CaptureError("record", "an act of a record the fold does not grade")
        view = self.st.record(e["record"])
        if e["act"] in (WITHDRAW, RESTORE) and view["erased"]:
            raise CaptureError("erased", "a withdrawal or restore of an erased record")
        if e["act"] == WITHDRAW and view["withdrawn"]:
            raise CaptureError("already-withdrawn", "a withdrawal of a withdrawn record")
        if e["act"] == RESTORE and not view["withdrawn"]:
            raise CaptureError("not-withdrawn", "a restore of a record not withdrawn")
        rec = {"kind": "act", "subject": {"type": "record", "key": e["record"]},
               "actor": {"kind": "human", "id": self.person}, "at": self.clock.pop(0), "prev": [],
               "content": {"inline": {"act": e["act"], "with": sorted(set(e.get("with", [])))}}, "data": {}}
        ids = self.vault.write([rec], {})
        # A withdrawal or a restore changes what is served, never a grade,
        # so it is written alone, with no lineage event after it.
        out = list(ids) if e["act"] in (WITHDRAW, RESTORE) else self.followed(ids, named)[1]
        self.acts[(sref, e["event_id"])] = out
        return self._with_copies(e, ("new", out))

    def _with_copies(self, e, got):
        """A withdrawal's outcome with its record's matching copies the
        fold still serves (reading 58); any other act's as it is."""
        if e["act"] != WITHDRAW:
            return got
        self.fold()
        served = [r for r in self.vault.matching_copies(e["record"])
                  if self.st.record(r) is not None and not self.st.record(r)["withdrawn"]
                  and not self.st.record(r)["erased"]]
        return got + (sorted(served, key=lambda r: r.encode("utf-8")),)

    # 8.5 Copies and lineage

    def paste_of(self, h, fresh):
        """The paste a new capture of text hash h joins: the latest paste of
        its text, when no capture of it came before, here or in `fresh`,
        the batch's own."""
        entry = self.copies.get(h)
        if entry is None or entry["paste"] is None or entry["capture"] is not None or h in fresh:
            return None
        return None if self.rule_off == "paste-match" else entry["paste"]

    def captured(self, h, rid):
        self.copies.setdefault(h, {"paste": None, "capture": None})["capture"] = rid

    def already(self, ids):
        """A batch found held: its receipts, then those of the lineage
        events written after it."""
        return ("already", list(ids) + self.follows.get(ids[0], []))

    def followed(self, ids, named):
        """A written batch, then the lineage events due for the records of
        earlier batches it named, in a batch of their own."""
        more = self.lineage(named)
        if more:
            self.follows[ids[0]] = more
        return ("new", list(ids) + more)

    def lineage(self, named):
        """The lineage events the fold lists as due at the head for the
        records named, written as one batch (section 8.5)."""
        if self.rule_off == "lineage" or not named:
            return []
        self.fold()
        due = self.st.due_events(self.st.head_period())
        events = [e for e in due if e["kind"] == "grade" and e["content"]["inline"]["event"] in state.LINEAGE
                  and e["subject"]["key"] in named]
        return self.vault.write(events, {}) if events else []

    def fold(self):
        """The fold of the vault's log, with its own seqs, caught up."""
        if self.st is None:
            self.st = state.State(_shipped())
        for item in self.vault.items[self.folded:]:
            self.st.apply(item)
        self.folded = len(self.vault.items)

    # Sealing

    def new_prompt(self, sref, p, key, sealed, late=False):
        if p is None:
            return None
        if key in self.vault.map:
            return {"held": self.vault.map[key]}
        captured = self.sealing(sref, p, [("text", "text", _bytes(p))], key, sealed)
        captured["late"] = late
        origin = p.get("origin", "person")
        if self.rule_off == "automated":
            origin = "person"
        return {"new": captured, "origin": origin}

    def new_reply(self, sref, r, path, tools, key, sealed, edit=False, late=False):
        streams = [("text", "text", _bytes(r))]
        for t in tools:
            streams.append(("tool-use", t["input"]["form"], _bytes(t["input"])))
            streams.append(("tool-result", t["output"]["form"], _bytes(t["output"])))
        captured = self.sealing(sref, r, streams, key, sealed)
        captured["late"] = late
        out = dict(captured, path=path, parts=[k for k, _, _ in streams])
        if edit:
            out["person"] = self.person
        return out

    def sealing(self, sref, t, streams, key, keys, turn=None, labels=None):
        """A blob record's fields: its own key and salt drawn, its streams
        screened, its plaintext's content hash. `turn` is the turn key,
        the session's for the event's turn id unless given; `labels` the
        provenance items, the event's unless given."""
        parts, counts = screen_streams(streams)
        body = encode_body(parts)
        own = self.key()
        salt = self.draw(vault.SALT_LEN)
        witness = self.vault.witness_hash(_bytes(t))
        plain = vault.blob_plain(salt, witness, [bytes.fromhex(key)], body)
        h = vault.content_hash(plain)
        keys[h] = key
        self.vault.witness_of[h] = witness
        if turn is None:
            turn = self.sessions[sref]["turns"][t["turn"]]
        if labels is None:
            labels = t.get("labels", list(LABELS))
        return {"key": own, "hash": h, "turn": turn, "labels": labels, "screen": screen_data(counts)}

    def closed(self, sref, prompt, versions, copies, witnesses, carried, previous, closing):
        s = self.sessions[sref]
        at = self.clock.pop(0)
        return {"client": sref[0], "scope": self.scope, "session": s["key"], "at": at,
                "head": self.vault.head(), "prompt": prompt, "versions": versions, "copies": copies,
                "witnesses": witnesses, "carried": carried, "previous": previous, "closing": closing,
                "lineage": None, "gap": None}

    # 10. Session lineage

    def hooked(self, sref, prompt, versions, copies, witnesses, carried, previous, closing, gap=None):
        """The closed turn of a hook capture: with the session's record
        when the batch writes the session's first hook capture, and the gap
        the turn showed, if any (section 11)."""
        t = self.closed(sref, prompt, versions, copies, witnesses, carried, previous, closing)
        t["gap"] = gap
        new = (prompt is not None and "new" in prompt) or versions or copies
        if new and not self.sessions[sref]["recorded"]:
            t["lineage"] = self.lineage_of(sref)
        return t

    def write_turn(self, sref, t, records, sealed):
        ids = self.vault.write(records, sealed)
        if t["lineage"] is not None:
            self.sessions[sref]["recorded"] = True
        return ids

    def lineage_of(self, sref):
        """The session's record: the relation its first start reported, and
        the parent's key when the capturer wrote that session's record
        before. A parent is treated as not given, with the reason, when the
        chain of parents the starts report comes back to a session it
        passed, or when the capturer wrote no record of it."""
        gaps = "visible" if self.sessions[sref]["ids"] else "hidden"
        first = None if self.rule_off == "parent" else self.starts.get(sref)
        if first is None:
            return {"how": "not-given", "parent": [], "why-not": [], "gaps": gaps}

        def of(p):
            return (sref[0], p["id"])

        passed, nxt = {sref}, first
        while nxt is not None:
            r = of(nxt)
            if r in passed:
                return {"how": first["how"], "parent": [], "why-not": ["loop"], "gaps": gaps}
            passed.add(r)
            nxt = self.starts.get(r)
        parent = self.sessions.get(of(first))
        if parent is not None and parent["recorded"]:
            return {"how": first["how"], "parent": [parent["key"]], "why-not": [], "gaps": gaps}
        return {"how": first["how"], "parent": [], "why-not": ["never-captured"], "gaps": gaps}

    # 11. Capture settings and recorded gaps

    def _switches(self):
        """The project's settings of the scope the log gained: the latest
        decides whether capture is on, and each off counts."""
        for item in self.vault.items[self.scanned:]:
            rec = item["record"]
            if rec["kind"] != "setting" or rec["subject"]["key"] != self.scope:
                continue
            inline = rec["content"]["inline"]
            if inline["applies-to"] != "project":
                continue
            self.project["setting"] = item["id"]
            self.project["on"] = inline["capture"] == "on"
            if not self.project["on"]:
                self.project["offs"] += 1
        self.scanned = len(self.vault.items)

    def setting(self, client, scope, applies, on, session, prev):
        return {"kind": "setting", "subject": {"type": "scope", "key": scope},
                "actor": {"kind": "service", "id": profile.SERVICE}, "at": self.clock.pop(0),
                "prev": [prev] if prev else [],
                "content": {"inline": {"client": client, "applies-to": applies, "capture": "on" if on else "off",
                                       "session": [session] if session else []}}, "data": {}}

    def _switch(self, e):
        """The person's switch (section 11): for the project's hooks, a
        setting of the scope replacing the one before; for a chat, on is
        its capture mode and off a setting of the chat's scope replacing
        the one that minted its session id. A switch to the state in force,
        or a chat's off before its capture mode, writes nothing."""
        on = e["capture"] == "on"
        client = e.get("client", "claude-code")
        if e["applies-to"] == "chat":
            if on:
                return self._mode(e)
            s = self.sessions.get((client, e["session"]))
            if s is None or s["chat"] is None or s["off"]:
                return None
            rec = self.setting(client, s["key"], "chat", False, s["key"], s["chat"])
            ids = self.vault.write([rec], {})
            s["chat"], s["off"] = ids[0], True
            return ("new", ids)
        if on == self.project["on"]:
            return None
        rec = self.setting(client, self.scope, "project", on, None, self.project["setting"])
        return ("new", self.vault.write([rec], {}))

    def notice(self, sref, turn, prior):
        """Meet a turn id, and keep what its first meeting gives for a gap
        before it: the session's turn met before it and the likely cause.
        The first event of the turn that gives the turn before decides it.
        `prior` is None when not given, [] for the session's first turn, or
        [id] of the turn before."""
        fresh = sref not in self.sessions
        new = fresh or turn not in self.sessions[sref]["turns"]
        self.meet(sref, turn)
        s = self.sessions[sref]
        offs = self.project["offs"]
        if prior is not None:
            s["ids"] = True
        if new:
            if offs > s["offs"]:
                cause = "capture-off"
            elif not fresh:
                cause = "hook-lost"
            else:
                cause = "unknown" if self.project["before"] else "app-not-running"
            s["met"][turn] = {"prior": prior, "after": s["newest"], "cause": cause}
            s["newest"], s["offs"] = turn, offs
        elif turn in s["met"] and s["met"][turn]["prior"] is None:
            s["met"][turn]["prior"] = prior

    def gap_of(self, sref, turn):
        """The gap a turn's ids show before it, at its first close: the turn
        before it, as its client gave it, is one the capturer never met."""
        if self.rule_off == "gap":
            return None
        s = self.sessions[sref]
        m = s["met"].get(turn)
        if turn in s["seen"] or m is None or not m["prior"] or m["prior"][0] in s["turns"]:
            return None
        return {"cause": m["cause"], "after": [s["turns"][m["after"]]] if m["after"] is not None else [],
                "before": s["turns"][turn]}


_SHIPPED = []


def _shipped():
    """The fold's shipped sets, loaded once."""
    if not _SHIPPED:
        _SHIPPED.append(state.Shipped())
    return _SHIPPED[0]


def _session(key):
    """What the capturer keeps of a session (section 4.1): its key, its
    turns' keys, its open turn, the reply carried forward, a waiting
    closing prompt, when it was last heard, its closed turns and the last
    of them, its capture cards (section 8.3), and whether its record is
    written (section 10)."""
    return {"key": key, "turns": {}, "open": _empty(), "previous": None, "waiting": None, "heard": None,
            "seen": {}, "last": None, "cards": [], "recorded": False,
            "met": {}, "newest": None, "offs": 0, "ids": False, "chat": None, "off": False}


def _bare(e):
    """An event without its name: a stop and an edit with the same bytes
    and ids are one delivery (reading 26), since they share a key."""
    return {k: v for k, v in e.items() if k != "event"}


def _empty():
    return {"prompt": None, "arrivals": []}


def _seen():
    """What the capturer keeps of a closed turn: what closed it, its
    prompt's id, the record carried before it, the prompt that closed it
    while it has no reply, its reply carried forward, its versions' ids
    and hashes, its kept copies' hashes, the versions a display copy
    witnessed later, and the tool uses waiting for a late reply."""
    return {"cause": None, "prompt": None, "previous": None, "closing": None, "carried": None,
            "versions": [], "copies": [], "shown": set(), "tools": []}


def _tools(arrivals, versions):
    """Each version's tool uses, those that arrived after the version
    before it and before it; the last version also takes those after it.
    With no version, they are left over. Versions are matched by identity."""
    out = [[] for _ in versions]
    pending = []
    for kind, e in arrivals:
        if kind == "tool":
            pending.append(e)
            continue
        for i, v in enumerate(versions):
            if v is e:
                out[i], pending = pending, []
    if versions:
        out[-1] += pending
        pending = []
    return out, pending


def _turn_ids(records, ids, kind="turn"):
    """The ids of a batch's records of a kind, turns unless given, in batch
    order."""
    return [rid for rec, rid in zip(records, ids) if rec["kind"] == kind]


def _session_order(sref):
    return (CLIENTS.index(sref[0]), sref[1].encode())


def _elapsed_ms(a, b):
    """Whole milliseconds from a to b, each (secs, nanos), rounded down."""
    return ((b[0] - a[0]) * 1_000_000_000 + b[1] - a[1]) // 1_000_000


def _bytes(e):
    """An event's bytes: its `text`, as UTF-8, or its utf8_hex carrier's."""
    text = e["text"]
    return bytes.fromhex(text["utf8_hex"]) if isinstance(text, dict) else text.encode()


def same_text(reply, copy):
    """Section 4.2: equal after the witness normalisation when both are
    UTF-8, else equal bytes."""
    try:
        a, b = reply.decode("utf-8"), copy.decode("utf-8")
    except UnicodeDecodeError:
        return reply == copy
    return match.witness_equal(a, b)
