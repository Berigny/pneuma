"""Thin capture in Python (docs/contracts/capture.md).

Standard library only: no clock, file or network access beyond the shipped
sets and schemas the other references read, and no floating point. This is
the first implementation of the capture contract: the stored parts layout
(section 2), the screen counts (section 3), the capturer's turns, keys and
draws (section 4) and the batch of a closed turn (section 5).
pneuma-capture (foundation step F4.4) is the second, and
spikes/vectors/capture/turns.json comes from here.

    encode_body(parts)         the stored parts, as a blob's redacted bytes (2)
    decode_body(body)          the parts again, or CaptureError bad-body (2)
    screen_streams(streams)    each stream redacted, and the counts (3)
    Capturer(...)              hook events to batches over a modelled vault (4)
    build_batch(t)             a closed turn's records in batch order (5)
    CaptureError, ERRORS       a refusal (7)

A part or a stream is (kind, form, bytes): kind one of PART_KINDS, form
"text" or "json". Records are dicts, as tools/ref/profile.py carries them.
Every check is explicit, never `assert`, so `python3 -O` keeps them.
"""

from . import decide, match, profile, screen, vault

ERRORS = ("later-step", "unknown-tool", "record", "bad-body", "vault", "fold")
PART_KINDS = {"text": 1, "tool-use": 2, "tool-result": 3}
FORMS = {"text": 1, "json": 2}
PATHS = ("hook-stop", "display-hook")
LABELS = ("actor", "client", "model", "prompt-origin", "turn-id")
ORIGINS = ("person", "automated")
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


def build_batch(t, place_set=None):
    """A closed turn's records (section 5.2). t is a dict: client, scope,
    session, at, head {seq, received_at}, prompt, reply, display, previous,
    closing. A prompt is None, {"held": id} or {"new": captured, "origin"};
    a reply None or {captured..., "path", "parts"}; display "none",
    "witness" or {"differs": reply}. captured is {key, hash, turn, labels,
    screen}, screen the profile data's."""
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
            "origin": p["origin"], "labels": _labels(c["labels"]), "screen": c["screen"], "flags": []},
            t["at"]))

    def turn_record(reply, prompt):
        return _service("turn", {"type": "self", "key": reply["key"]}, {"hash": reply["hash"]}, {
            "client": t["client"], "scope": t["scope"], "session": t["session"], "turn": reply["turn"],
            "path": reply["path"], "prompt": [prompt] if prompt else [],
            "previous": [t["previous"]] if t["previous"] else [], "labels": _labels(reply["labels"]),
            "screen": reply["screen"], "flags": []}, t["at"])

    def place_claim(reply, rid):
        got = decide.stored_default(rs, [{"kind": k} for k in reply["parts"]], [])
        return _service("place-claim", _record(rid),
                        {"inline": {"address": [got["place"]], "also": got["also"]}}, {}, t["at"])

    prompt = prompt_id(t["prompt"]) if t["prompt"] else None
    reply = t["reply"]
    if reply is None:
        return out
    turn = push(turn_record(reply, prompt))
    def derived(kind, inline):
        read = profile.parse_at(t["head"]["received_at"])
        return _service(kind, _record(turn), {"inline": inline}, {
            "read": t["head"]["seq"], "period": str(profile.period_of(read)), "rules": [], "engine": [],
            "conclusions": [], "model": []}, profile.deterministic_at(read))

    if t["display"] == "witness":
        push(derived("witness", {"copy": turn}))
    push(place_claim(reply, turn))
    if isinstance(t["display"], dict):
        copy = t["display"]["differs"]
        cid = push(turn_record(copy, prompt))
        push(place_claim(copy, cid))
        push(derived("check", {"check": "display-differs", "record": [cid]}))
    if t["closing"]:
        closing = prompt_id(t["closing"])
        push(_service("next-prompt", _record(turn), {"inline": {"prompt": closing}}, {}, t["at"]))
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
        return ids

    def head(self):
        return {"seq": str(self.seq), "received_at": self.items[-1]["received_at"]}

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
        last = self.items[-1]["received_at"]
        for _ in range(CLOCK_READS):
            received_at = self.received[self.next]
            self.next += 1
            if received_at > last:
                break
        else:
            raise CaptureError("vault", "clock-behind")
        ids = self._log(records, received_at)
        for rec, rid in zip(records, ids):
            key = keys.get(rec["content"].get("hash"))
            if key is not None and key not in self.map:
                self.map[key] = rid
                self.batches[key] = ids
        return ids


class Capturer:
    """Section 4: each session's open turn, closed by the next prompt of
    another turn id or the session's end, then written through the vault's
    idempotency map. Keys and salts come from the capture seed: a session's
    key, then a turn's key, each the first time the capturer meets it; and
    for each new blob record of a batch, its own key and then its salt, in
    batch order. The clock is read once per written batch."""

    def __init__(self, v, scope, seed, clock):
        self.vault = v
        self.scope = scope
        self.draw = vault.Seeded(seed).draw
        self.clock = list(clock)
        self.sessions = {}
        ev = decide.load("evidence")
        self.tools = set(decide.tool_kinds(ev))
        self.taint = set(decide.taint_sources(ev))

    def key(self):
        return self.draw(KEY_BYTES).hex()

    def on_event(self, e):
        """One event: None, ("new", ids) or ("already", ids); or
        CaptureError. A closing prompt whose close the vault or the fold
        refused waits: the session's next event of a turn, or its end,
        first closes the open turn again with it (section 4.2), and the
        event returns that close's outcome: what it closes itself is the
        waiting prompt's turn, whose prompt that batch already holds."""
        kind = e["event"]
        if kind in ("paste", "card", "act"):
            raise CaptureError("later-step", kind)
        if kind == "tick":
            return None
        sref = (e.get("client", "claude-code"), e["session"])
        settled = self.settle(sref)
        got = self.take(e, kind, sref)
        return settled if settled is not None else got

    def settle(self, sref):
        s = self.sessions.get(sref)
        if s is None or s["waiting"] is None:
            return None
        p, s["waiting"] = s["waiting"], None
        return self.close_by(sref, p)

    def close_by(self, sref, p):
        try:
            return self.close(sref, p)
        except CaptureError as err:
            if err.code in ("vault", "fold"):
                self.sessions[sref]["waiting"] = p
            raise

    def take(self, e, kind, sref):
        if kind == "end":
            return self.close(sref, None) if sref in self.sessions else None
        if kind == "tool":
            if e["kind"] not in self.tools:
                raise CaptureError("unknown-tool")
            if e["kind"] in self.taint:
                raise CaptureError("later-step", "taint-source")
        if kind in ("stop", "display", "tool"):
            open_id = self._open_id(sref)
            if open_id is not None and open_id != e["turn"]:
                raise CaptureError("later-step", "other-turn")
        self.meet(sref, e["turn"])
        s = self.sessions[sref]
        o = s["open"]
        if kind == "tool":
            o["tools"].append(e)
            return None
        if kind in ("stop", "display"):
            held = o[kind]
            if held is None:
                o[kind] = e
                return None
            if held == e:
                return None
            raise CaptureError("later-step", "second-" + kind)
        if kind != "prompt":
            raise ValueError(f"unknown event {kind!r}")
        open_id = self._open_id(sref)
        if open_id == e["turn"]:
            if o["prompt"] is None:
                o["prompt"] = e
            return None
        if open_id is None:
            o["prompt"] = e
            return None
        return self.close_by(sref, e)

    def _open_id(self, sref):
        s = self.sessions.get(sref)
        if s is None:
            return None
        o = s["open"]
        for t in (o["prompt"], o["stop"], o["display"]):
            if t is not None:
                return t["turn"]
        return o["tools"][0]["turn"] if o["tools"] else None

    def meet(self, sref, turn):
        if sref not in self.sessions:
            self.sessions[sref] = {"key": self.key(), "turns": {}, "open": _empty(), "previous": None,
                                   "waiting": None}
        s = self.sessions[sref]
        if turn not in s["turns"]:
            s["turns"][turn] = self.key()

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

    def close(self, sref, closing):
        s = self.sessions[sref]
        o = s["open"]
        stop, display = o["stop"], o["display"]
        if stop is not None and display is not None and same_text(_bytes(stop), _bytes(display)):
            reply, path, copy = stop, "hook-stop", "witness"
        elif stop is not None:
            reply, path, copy = stop, "hook-stop", display
        else:
            reply, path, copy = display, "display-hook", None
        prompt_key = self.prompt_key(o["prompt"]) if o["prompt"] else None
        reply_key = self.turn_key(reply, path) if reply else None
        first = reply_key or prompt_key
        if first is None:
            self.reopen(sref, closing, None)
            return None
        if first in self.vault.map:
            previous = self.vault.map.get(reply_key) if reply_key else None
            self.reopen(sref, closing, previous)
            return ("already", self.vault.batches[first])
        keys = {}
        prompt = self.new_prompt(sref, o["prompt"], prompt_key, keys)
        if reply is None:
            t = self.closed(sref, prompt, None, "none", None)
            ids = self.vault.write(build_batch(t), keys)
            self.reopen(sref, closing, None)
            return ("new", ids)
        reply_ref = self.new_reply(sref, reply, path, o["tools"], reply_key, keys)
        if copy is None:
            disp = "none"
        elif copy == "witness":
            disp = "witness"
        else:
            dkey = self.turn_key(copy, "display-hook")
            disp = "none" if dkey in self.vault.map else {
                "differs": self.new_reply(sref, copy, "display-hook", [], dkey, keys)}
        closing_ref = self.new_prompt(sref, closing, self.prompt_key(closing), keys) if closing else None
        t = self.closed(sref, prompt, reply_ref, disp, closing_ref)
        records = build_batch(t)
        turn = next(profile.seal(r)[0] for r in records if r["kind"] == "turn")
        ids = self.vault.write(records, keys)
        self.reopen(sref, closing, turn)
        return ("new", ids)

    def reopen(self, sref, closing, previous):
        s = self.sessions[sref]
        s["open"] = _empty()
        s["open"]["prompt"] = closing
        if previous is not None:
            s["previous"] = previous

    def new_prompt(self, sref, p, key, keys):
        if p is None:
            return None
        if key in self.vault.map:
            return {"held": self.vault.map[key]}
        captured = self.sealing(sref, p, [("text", "text", _bytes(p))], key, keys)
        return {"new": captured, "origin": p.get("origin", "person")}

    def new_reply(self, sref, r, path, tools, key, keys):
        streams = [("text", "text", _bytes(r))]
        for t in tools:
            streams.append(("tool-use", t["input"]["form"], _bytes(t["input"])))
            streams.append(("tool-result", t["output"]["form"], _bytes(t["output"])))
        captured = self.sealing(sref, r, streams, key, keys)
        return dict(captured, path=path, parts=[k for k, _, _ in streams])

    def sealing(self, sref, t, streams, key, keys):
        parts, counts = screen_streams(streams)
        body = encode_body(parts)
        own = self.key()
        salt = self.draw(vault.SALT_LEN)
        plain = vault.blob_plain(salt, self.vault.witness_hash(_bytes(t)), [bytes.fromhex(key)], body)
        h = vault.content_hash(plain)
        keys[h] = key
        return {"key": own, "hash": h, "turn": self.sessions[sref]["turns"][t["turn"]],
                "labels": t.get("labels", list(LABELS)), "screen": screen_data(counts)}

    def closed(self, sref, prompt, reply, display, closing):
        s = self.sessions[sref]
        at = self.clock.pop(0)
        return {"client": sref[0], "scope": self.scope, "session": s["key"], "at": at,
                "head": self.vault.head(), "prompt": prompt, "reply": reply, "display": display,
                "previous": s["previous"], "closing": closing}


def _empty():
    return {"prompt": None, "stop": None, "display": None, "tools": []}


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
