#!/usr/bin/env python3
"""Generate spikes/vectors/capture/turns.json from docs/contracts/capture.md.

The contract is the source; tools/ref/capture.py is its reference in Python,
standard library only. Before anything is written this script asserts the
spine's three turns (foundation 6.1): A Thin 60 and C Thin 48 at b1, B
Established 120 at b1 also b6, A's next prompt in A's batch, B's planted
tool tokens redacted with zero leftovers, and a second delivery of every
event writing nothing.

    python3 tools/make_capture_vectors.py           write the file
    python3 tools/make_capture_vectors.py --check   fail if a fresh run differs

Every session is scripted and synthetic. Secret-shaped bytes are planted
from tools/make_screen_vectors.py's synthetic tokens and carried as
utf8_hex. There are no checks against CER for this contract.
"""

import hashlib
import json
import sys

from ref import capture, decide, profile, run, screen, state, vault
from ref.capture import CaptureError

ABOUT = "docs/contracts/capture.md"
CONTRACT = "capture"

# 2026-12-05T09:00:00Z, in period 5198 (foundation 6.1).
START = 5198 * profile.PERIOD_SECS + 9 * 3600
SCOPE = "5c0be5c0be5c0be5c0be5c0be5c0be00"
SHIPPED = state.Shipped()

# Synthetic tokens, as tools/make_screen_vectors.py plants them.
PROVIDER_KEY = b"sk-" + b"Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3"
SECRET_ASSIGN = b"password=SecretValue123"
BEARER = b"Authorization: Bearer " + b"d2hhdGV2ZXI="
# A file-edit tool's input holding a private key, as JSON carries it: one
# line, its line ends as `\n` escapes (screen.md, section 1.8).
ESCAPED_PEM_EDIT = (b'{"file_path":"/tmp/project/id_rsa","old_string":"","new_string":"-----BEGIN RSA PRIVATE KEY-----'
                    b'\\nMIIEsyntheticKeyBody0123456789\\n-----END RSA PRIVATE KEY-----\\n"}')


def at(secs, millis=0):
    return profile.format_millis((START + secs, millis * 1_000_000))


def seed(name, part):
    return hashlib.sha256(f"pneuma-capture/{name}/{part}".encode()).hexdigest()


def hexed(b, note):
    return {"utf8_hex": b.hex(), "note": note}


def setting(when):
    return {"kind": "setting", "subject": {"type": "scope", "key": SCOPE},
            "actor": {"kind": "service", "id": profile.SERVICE}, "at": when, "prev": [],
            "content": {"inline": {"client": "claude-code", "applies-to": "project", "capture": "on",
                                   "session": []}}, "data": {}}


# -- events ------------------------------------------------------------------

def ev(event, session="s1", turn=None, text=None, **more):
    out = {"event": event, "session": session}
    if turn is not None:
        out["turn"] = turn
    if text is not None:
        out["text"] = text
    out.update(more)
    return out


def prompt(turn, text, session="s1", **more):
    return ev("prompt", session, turn, text, **more)


def stop(turn, text, session="s1", **more):
    return ev("stop", session, turn, text, **more)


def display(turn, text, session="s1", **more):
    return ev("display", session, turn, text, **more)


def tool(turn, kind, inp, out, session="s1"):
    """A tool use by its kind, or, with kind None, by the hook's tool name
    the case adds as `hook`, which capture maps to a kind (section 9.4)."""
    more = {} if kind is None else {"kind": kind}
    return ev("tool", session, turn, None, input={"form": "json", "text": inp},
              output={"form": "text", "text": out}, **more)


def edit(turn, text, session="s1", **more):
    return ev("edit", session, turn, text, **more)


def tick(secs, session="s1"):
    return ev("tick", session, time=at(secs))


def end(session="s1"):
    return ev("end", session)


def paste(pid, text, session="p1", **more):
    """The person's paste: the app's paste box gives each paste its id."""
    return ev("paste", session, None, text, id=pid, **more)


def mode(session, client="desktop"):
    """The person's /capture-mode for one chat."""
    return ev("mode", session, client=client)


def card(session, text, client="desktop"):
    return ev("card", session, None, text, client=client)


def shown(session, number, text, client="desktop"):
    """A card's shown hash: the content hash of the text it rendered."""
    data = bytes.fromhex(text["utf8_hex"]) if isinstance(text, dict) else text.encode()
    return ev("shown", session, client=client, card=str(number), hash=vault.content_hash(data))


def act(event_id, kind, record, *others, session="v1"):
    """The person's act in the app. `record` and `others` name the log's
    turn records by their order, {"turn": i}, until the run resolves them
    to ids (resolve)."""
    def one(x):
        return {"turn": x} if isinstance(x, int) else x
    return ev("act", session, event_id=event_id, act=kind, record=one(record),
              **{"with": [one(o) for o in others]})


def flag(record, session="s1"):
    """A model's flag of a turn of the log, {"turn": i} until the run
    resolves it, from its session (section 9.2)."""
    return ev("flag", session, record={"turn": record} if isinstance(record, int) else record)


def start(session, parent=None, how="forked", client=None):
    """A session's start (section 10): the parent its client names, with how
    the session was made from it, or none."""
    more = {} if client is None else {"client": client}
    if parent is not None:
        more["parent"] = {"id": parent, "how": how}
    return ev("start", session, **more)


def switch(applies, capture, session="s1", client=None):
    """The person's switch of capture on or off (section 11), for the
    project's hooks or one chat."""
    more = {} if client is None else {"client": client}
    return ev("switch", session, **{"applies-to": applies, "capture": capture}, **more)


def spine_events():
    """Foundation 6.1's three turns: A, B with a tool and planted tokens in
    its input and output, C closed by the session's end."""
    return [
        prompt("t1", "How should the release notes be grouped?"),
        stop("t1", "Group them by area, then by change."),
        display("t1", "Group them by area, then by change."),
        prompt("t2", "List the files that changed."),
        tool("t2", "shell", hexed(b'{"cmd":"git diff --stat","env":"' + SECRET_ASSIGN + b'"}', "secret-assign"),
             hexed(b"3 files changed\n" + PROVIDER_KEY + b"\n", "provider-key")),
        stop("t2", "Three files changed: the notes, the index and the log."),
        display("t2", "Three files changed: the notes, the index and the log."),
        prompt("t3", "Thanks."),
        stop("t3", "You are welcome."),
        display("t3", "You are welcome."),
        end(),
    ]


# -- running a script --------------------------------------------------------

def scripted(name, events, batches=None, idle=None, person=None, seeds=None):
    """A case's input: its seeds, both clocks, its settings and its events.
    The vault's clock gives the genesis, the shipped sets and the setting
    the first three readings and each batch the next; the capture clock one
    reading per written batch. `idle` is the idle timeout in milliseconds
    and `person` the person's id, each a setting given only when set;
    `seeds` names another case whose seeds this one takes."""
    n = batches if batches is not None else len(events)
    inp = {"vault_seed": seed(seeds or name, "vault"), "capture_seed": seed(seeds or name, "capture"),
           "scope": SCOPE, "setting_at": at(1, 500),
           "vault_clock": [at(i) for i in range(3 + n)],
           "capture_clock": [at(100 + i, 250) for i in range(n)],
           "events": events}
    if idle is not None:
        inp["idle_ms"] = str(idle)
    if person is not None:
        inp["person"] = person
    return inp


def capturer(v, inp, without=None, rule_off=None):
    idle = int(inp["idle_ms"]) if "idle_ms" in inp else None
    return capture.Capturer(v, inp["scope"], bytes.fromhex(inp["capture_seed"]), inp["capture_clock"],
                            idle=idle, person=inp.get("person"), without=without, rule_off=rule_off)


def resolved(e, v):
    """An act's or a flag's {"turn": i} as the id of the log's i-th turn
    record."""
    if e["event"] not in ("act", "flag"):
        return e
    turns = [item["id"] for item in v.items if item["record"]["kind"] == "turn"]

    def one(x):
        return turns[x["turn"]] if isinstance(x, dict) else x
    if e["event"] == "flag":
        return dict(e, record=one(e["record"]))
    return dict(e, record=one(e["record"]), **{"with": [one(x) for x in e["with"]]})


def resolve(inp):
    """The input with each act's records resolved as its run reaches it."""
    v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], setting(inp["setting_at"]))
    c = capturer(v, inp)
    events = []
    for e in inp["events"]:
        e = resolved(e, v)
        events.append(e)
        try:
            c.on_event(e)
        except CaptureError:
            pass
    return dict(inp, events=events)


def run_script(name, inp, without=None, rule_off=None):
    """Every event's outcome, and each turn's view in the fold."""
    v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], setting(inp["setting_at"]))
    c = capturer(v, inp, without, rule_off)
    steps = []
    for e in inp["events"]:
        try:
            got = c.on_event(e)
        except CaptureError as err:
            steps.append({"error": err.code})
            continue
        if got is None:
            steps.append({"outcome": "none"})
        else:
            step = {"outcome": got[0], "records": got[1]}
            if len(got) > 2:
                step["copies"] = got[2]
            steps.append(step)
    st = state.State(SHIPPED)
    for item in v.facts():
        st.apply(item)
    turns = []
    for item in v.items:
        rec = item["record"]
        if rec["kind"] != "turn":
            continue
        view = st.record(item["id"])
        turn = {"id": item["id"], "path": rec["data"]["path"], "actor": rec["actor"]["kind"],
                "flags": rec["data"]["flags"], "grade": view["grade"],
                "score": view["score"], "counts": view["counts"],
                "place": view["place"]["place"], "also": view["place"]["also"],
                "screen": rec["data"]["screen"], "tainted": view["tainted"], "withdrawn": view["withdrawn"]}
        if view["matched"] is not None:
            turn["matched"] = view["matched"]
        turns.append(turn)
    return {"steps": steps, "turns": turns, "head": v.head()["seq"]}, v


def script_case(name, events, batches=None, check=None, clocks=None, **settings):
    inp = scripted(name, events, batches, **settings)
    if clocks is not None:
        inp.update(clocks)
    inp = resolve(inp)
    expect, v = run_script(name, inp)
    if check:
        check(expect, v)
    return {"name": name, "input": inp, "expect": expect}


def refused_close_case(name):
    """Section 4.2: the vault's clock repeats the setting's reading for the
    batch prompt B's close opens, so the close is refused with
    clock-behind; B's stop closes A again with B, and the session's end
    writes B. The capture clock is read by the refused close too."""
    events = [prompt("t1", "Ask A."), stop("t1", "Answer A."), prompt("t2", "Ask B."),
              stop("t2", "Answer B."), end()]
    inp = scripted(name, events, 2)
    inp["vault_clock"] = [at(i) for i in range(3)] + [at(2)] * capture.CLOCK_READS + [at(3), at(4)]
    inp["capture_clock"] = [at(100 + i, 250) for i in range(3)]
    expect, _ = run_script(name, inp)
    outcomes = [st.get("outcome", st.get("error")) for st in expect["steps"]]
    if outcomes != ["none", "none", "vault", "new", "new"] or len(expect["turns"]) != 2:
        raise AssertionError(f"{name}: {outcomes}, {len(expect['turns'])} turns")
    return {"name": name, "input": inp, "expect": expect}


def refusal(name, events, **settings):
    inp = resolve(scripted(name, events, 2, **settings))
    *before, last = inp["events"]
    v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], setting(inp["setting_at"]))
    c = capturer(v, inp)
    for e in before:
        c.on_event(e)
    try:
        c.on_event(last)
    except CaptureError as err:
        return {"name": name, "input": inp, "error": err.code}
    raise AssertionError(f"{name}: the last event was taken")


def check_spine(expect, v):
    turns = expect["turns"]
    got = [(t["grade"], t["score"], t["place"], t["also"]) for t in turns]
    want = [("thin", "60", "b1", []), ("established", "120", "b1", ["b6"]), ("thin", "48", "b1", [])]
    assert got == want, got
    written = [s for s in expect["steps"] if s["outcome"] == "new"] if all("outcome" in s for s in expect["steps"]) \
        else None
    assert written is not None and len(written) == 3, "three capture batches"
    kinds = [item["record"]["kind"] for item in v.items if item["id"] in written[0]["records"]]
    assert kinds == ["prompt", "turn", "witness", "place-claim", "prompt", "next-prompt", "session"], kinds
    b = turns[1]["screen"]
    assert b["redacted"]["secret-assign"] == "1" and b["redacted"]["provider-key"] == "1", b
    assert all(n == "0" for n in b["leftovers"].values()), b
    again = expect["steps"][len(spine_events()):]
    assert [s["outcome"] for s in again if s["outcome"] != "none"] == ["already"] * 3, again
    for first, second in zip(written, [s for s in again if s["outcome"] == "already"]):
        assert first["records"] == second["records"]


# -- parts, screen and batch cases -------------------------------------------

def check_escaped_pem(expect, v):
    """W12: the file edit's escaped key is redacted and counted by screen
    v2, and the bytes stored for the input are still JSON with the key
    gone."""
    [turn] = expect["turns"]
    assert turn["screen"]["version"] == str(screen.VERSION) == "2", "W12: screen v2"
    assert turn["screen"]["redacted"]["private-key"] == "1", "W12: the key is counted"
    assert set(turn["screen"]["leftovers"].values()) == {"0"}, "W12: no leftovers"
    r = screen.redact(ESCAPED_PEM_EDIT)["bytes"]
    assert json.loads(r)["new_string"] == "[redacted:private-key]" and b"synthetic" not in r, "W12: JSON"


def body_case(name, parts):
    body = capture.encode_body(parts)
    assert capture.decode_body(body) == parts
    return {"name": name, "input": {"parts": [{"kind": k, "form": f, "bytes": b.hex()} for k, f, b in parts]},
            "expect": {"body": body.hex()}}


def bad_body(name, body):
    try:
        capture.decode_body(body)
    except CaptureError as err:
        return {"name": name, "input": {"body": body.hex()}, "error": err.code}
    raise AssertionError(name)


def screen_case(name, streams):
    parts, counts = capture.screen_streams(streams)
    return {"name": name,
            "input": {"streams": [{"kind": k, "form": f, "bytes": hexed(b, "stream")} for k, f, b in streams]},
            "expect": {"parts": [{"kind": k, "form": f, "bytes": b.hex()} for k, f, b in parts],
                       "screen": capture.screen_data(counts)}}


def captured(label, labels=capture.LABELS, late=False):
    return {"key": seed(label, "key")[:32], "hash": "sha256:" + seed(label, "blob"), "turn": seed(label, "turn")[:32],
            "labels": list(labels), "screen": capture.screen_data({"redacted": capture.zero_counts(),
                                                                   "leftovers": capture.zero_counts()}),
            "late": late}


def batch_case(name, t):
    try:
        records = capture.build_batch(t)
    except CaptureError as err:
        return {"name": name, "input": {"turn": t}, "error": err.code}
    return {"name": name, "input": {"turn": t},
            "expect": {"records": records, "ids": [profile.seal(r)[0] for r in records]}}


def closed(**more):
    t = {"client": "claude-code", "scope": SCOPE, "session": seed("session", "key")[:32], "at": at(100, 250),
         "head": {"seq": "9", "received_at": at(2)}, "prompt": None, "versions": [], "copies": [],
         "witnesses": [], "carried": None, "previous": None, "closing": None}
    t.update(more)
    return t


def reply(label, parts=("text",), path="hook-stop", late=False, person=None):
    out = dict(captured(label, late=late), path=path, parts=list(parts))
    if person is not None:
        out["person"] = person
    return out


HELD = "sha256:" + seed("held", "prompt")
IN0 = {"in": 0}
# The idle timeout of the idle cases, five minutes, and the person's id
# for edits: settings, never rule inputs.
IDLE = 300_000
PERSON = "human:" + seed("person", "id")[:32]


def written(expect, v, step):
    """The kinds a step's batch wrote, with each record."""
    by_id = {item["id"]: item["record"] for item in v.items}
    return [(by_id[rid]["kind"], by_id[rid]) for rid in expect["steps"][step]["records"]]


def kinds(expect, v, step):
    """The kinds a step wrote, a session's record left out: W1 and W36
    check where it goes (section 10)."""
    return [k for k, _ in written(expect, v, step) if k != "session"]


def outcomes(expect):
    return [st.get("outcome", st.get("error")) for st in expect["steps"]]


def turn_records(v):
    return [(item["id"], item["record"]) for item in v.items if item["record"]["kind"] == "turn"]


def inline(rec):
    return rec["content"]["inline"]


def check_idle(expect, v):
    """W13: ticks before the timeout close nothing; the tick the timeout
    after the first tick past the turn's last event closes it, with its
    witness and no next prompt; a stop delivered again is already held;
    the next turn is closed by the timeout too, its previous the first."""
    got = outcomes(expect)
    assert got == ["none"] * 5 + ["new", "none", "already", "none", "none", "none", "new"], got
    assert kinds(expect, v, 5) == ["prompt", "turn", "witness", "place-claim"]
    assert expect["steps"][7]["records"] == expect["steps"][5]["records"]
    assert kinds(expect, v, 11) == ["prompt", "turn", "place-claim"]
    (a, _), (_, b) = turn_records(v)
    assert b["data"]["previous"] == [a] and not b["data"]["flags"]


def check_late_after_idle(expect, v):
    """W14: the timeout writes the prompt alone; the next prompt waits as
    the turn's closing prompt; the late stop, with the tool use that came
    before it, is written at once and flagged late, with that prompt and
    its next-prompt event; the next turn names it as previous."""
    got = outcomes(expect)
    assert got == ["none", "none", "new", "none", "none", "new", "already", "none", "new"], got
    assert kinds(expect, v, 2) == ["prompt"]
    assert kinds(expect, v, 5) == ["turn", "place-claim", "prompt", "next-prompt"]
    [(late_id, late), (b_id, b)] = turn_records(v)
    assert late["data"]["flags"] == ["late"] and not b["data"]["flags"]
    assert late["data"]["prompt"] == expect["steps"][2]["records"][:1]
    assert b["data"]["previous"] == [late_id] and b["data"]["prompt"] == [expect["steps"][5]["records"][2]]
    assert expect["turns"][0]["also"] == ["b6"], "the tool use waited for the late stop"
    assert kinds(expect, v, 8) == ["turn", "place-claim"]


def check_late_after_end(expect, v):
    """W15: after the session's end, a stop of the turn is its own capture
    flagged late; a display copy equal to the first reply is its witness,
    written alone; one that differs is its own late capture with a
    display-differs check on the reply carried forward; every second
    delivery writes nothing; a late tool use writes nothing."""
    got = outcomes(expect)
    assert got == ["none", "none", "new", "new", "new", "new", "already", "none", "already", "none"], got
    [(first, a), (_, sib), (copy_id, copy)] = turn_records(v)
    assert kinds(expect, v, 3) == ["turn", "place-claim"]
    assert sib["data"]["flags"] == ["late"] and sib["data"]["prompt"] == a["data"]["prompt"]
    assert sib["data"]["turn"] == a["data"]["turn"], "siblings share the turn's key"
    [(k, w)] = written(expect, v, 4)
    assert k == "witness" and w["subject"]["key"] == first and inline(w) == {"copy": first}
    assert kinds(expect, v, 5) == ["turn", "place-claim", "check"]
    check = written(expect, v, 5)[2][1]
    assert check["subject"]["key"] == first and inline(check) == {"check": "display-differs", "record": [copy_id]}
    assert copy["data"]["path"] == "display-hook" and copy["data"]["flags"] == ["late"]


def check_out_of_order(expect, v):
    """W16: the next prompt closes the turn with its prompt alone; the stop
    that arrives after it is closed at once, unflagged, with the tool use
    before it and that prompt's next-prompt event; its display copy is its
    witness; the next turn holds that prompt and names the stop as
    previous."""
    got = outcomes(expect)
    assert got == ["none", "new", "none", "new", "new", "none", "none", "new"], got
    assert kinds(expect, v, 1) == ["prompt"]
    assert kinds(expect, v, 3) == ["turn", "place-claim", "prompt", "next-prompt"]
    assert kinds(expect, v, 4) == ["witness"]
    [(a_id, a), (_, b)] = turn_records(v)
    assert not a["data"]["flags"] and a["data"]["prompt"] == expect["steps"][1]["records"][:1]
    nxt = written(expect, v, 3)[3][1]
    assert nxt["subject"]["key"] == a_id and inline(nxt)["prompt"] == expect["steps"][3]["records"][2]
    assert b["data"]["previous"] == [a_id] and b["data"]["prompt"] == [expect["steps"][3]["records"][2]]
    assert kinds(expect, v, 7) == ["turn", "witness", "place-claim"]
    assert [t["also"] for t in expect["turns"]] == [["b6"], []]


def check_repeated_stops(expect, v):
    """W17: three versions, each its own record with the turn's prompt and
    key; each tool use goes with the version it came before; each display
    copy witnesses the version it followed; the third, equal to the first
    after the witness normalisation, is witnessed by it; the last is
    carried forward, so the next prompt names it and the next turn's
    previous is it; a stop delivered again writes nothing."""
    got = outcomes(expect)
    assert got == ["none"] * 9 + ["new", "none", "new"], got
    want = ["prompt", "turn", "witness", "place-claim", "turn", "witness", "place-claim", "turn", "witness",
            "place-claim", "prompt", "next-prompt"]
    assert kinds(expect, v, 9) == want, kinds(expect, v, 9)
    recs = written(expect, v, 9)
    v1, v2, v3 = (profile.seal(recs[i][1])[0] for i in (1, 4, 7))
    assert [recs[i][1]["subject"]["key"] for i in (2, 5, 8)] == [v1, v2, v3]
    assert [inline(recs[i][1])["copy"] for i in (2, 5, 8)] == [v1, v2, v1]
    assert recs[11][1]["subject"]["key"] == v3
    sibs = [rec for _, rec in turn_records(v)][:3]
    assert len({r["data"]["turn"] for r in sibs}) == 1 and len({tuple(r["data"]["prompt"]) for r in sibs}) == 1
    assert [t["also"] for t in expect["turns"]] == [["b6"], ["b6"], [], []]
    assert turn_records(v)[3][1]["data"]["previous"] == [v3]
    assert capture.copy_groups(v.items, expect["steps"][9]["records"]) == [[v1, v3]], "the twins' copy group"


def check_rewind(expect, v):
    """W18: a stop of a turn already answered and closed by its next
    prompt, the rewind, is written at once as a sibling: unflagged, with
    no next-prompt event, and not carried forward."""
    got = outcomes(expect)
    assert got == ["none", "none", "new", "none", "new", "new", "none", "new"], got
    assert kinds(expect, v, 4) == ["turn", "place-claim"]
    (a_id, a), (_, sib), (b_id, b), (_, c) = turn_records(v)
    assert sib["data"]["prompt"] == a["data"]["prompt"] and sib["data"]["turn"] == a["data"]["turn"]
    assert not sib["data"]["flags"] and sib["data"]["previous"] == a["data"]["previous"]
    assert b["data"]["previous"] == [a_id] and c["data"]["previous"] == [b_id]


def check_edit(expect, v):
    """W19: the person's edit is a version of its own written by the
    person, carried forward over the stop; a later edit of the closed
    turn is a sibling written at once, by the person too."""
    got = outcomes(expect)
    assert got == ["none"] * 4 + ["new", "none", "new", "new"], got
    want = ["prompt", "turn", "witness", "place-claim", "turn", "place-claim", "prompt", "next-prompt"]
    assert kinds(expect, v, 4) == want, kinds(expect, v, 4)
    recs = written(expect, v, 4)
    assert recs[1][1]["actor"]["kind"] == "service" and recs[4][1]["actor"] == {"kind": "human", "id": PERSON}
    assert recs[7][1]["subject"]["key"] == profile.seal(recs[4][1])[0]
    [(_, late)] = [(k, r) for k, r in written(expect, v, 6) if k == "turn"]
    assert late["actor"] == {"kind": "human", "id": PERSON} and not late["data"]["flags"]


def check_new_turn_id(expect, v):
    """W20: a stop of a new turn id closes the open turn as a next prompt
    would, with no closing prompt; that turn's prompt, arriving after its
    stop, is its own."""
    got = outcomes(expect)
    assert got == ["none", "none", "new", "none", "new"], got
    assert kinds(expect, v, 2) == ["prompt", "turn", "place-claim"]
    assert kinds(expect, v, 4) == ["prompt", "turn", "place-claim"]
    (a_id, _), (_, b) = turn_records(v)
    assert b["data"]["previous"] == [a_id] and b["data"]["prompt"] == [expect["steps"][4]["records"][0]]


def check_display_versions(expect, v):
    """W21: with no stop, each display copy is a version by the display
    hook; one equal to another after the witness normalisation is a second
    delivery; the tool use goes with the first."""
    assert kinds(expect, v, 5) == ["prompt", "turn", "place-claim", "turn", "place-claim"]
    assert [t["path"] for t in expect["turns"]] == ["display-hook"] * 2
    assert [t["also"] for t in expect["turns"]] == [["b6"], []]


# -- section 8: adaptation events --------------------------------------------

def grade_events(expect, v, step):
    """A step's grade events, each (subject, event, grade)."""
    return [(r["subject"]["key"], inline(r)["event"], inline(r)["grade"]) for k, r in written(expect, v, step)
            if k == "grade"]


def check_automated(expect, v):
    """W23: the automated prompt is written by the service with origin
    automated, and the turn it closes gains no next-prompt item; the turn
    a person's prompt closes does."""
    prompts = [r for _, r in [(i["id"], i["record"]) for i in v.items] if r["kind"] == "prompt"]
    assert [r["data"]["origin"] for r in prompts] == ["person", "person", "automated", "person"], prompts
    assert all(r["actor"]["kind"] == "service" for r in prompts)
    _, b, c, _ = expect["turns"]
    assert (b["grade"], b["counts"]["adaptation"]) == ("thin", "1"), b
    assert (c["grade"], c["counts"]["adaptation"]) == ("established", "2"), c


def check_paste_then_capture(expect, v):
    """W24: a paste is written at once by the person, with no prompt,
    previous turn or provenance item, and stays saved, not yet in recall;
    the hook capture of its text joins it by a witness, and the paste's
    lineage event follows; a later capture of the same text joins nothing,
    since a capture of it came before; the paste again is held; a second
    paste of the text joins the latest capture, whose lineage event
    follows."""
    got = outcomes(expect)
    assert got == ["new", "none", "none", "none", "new", "none", "new", "none", "new", "already", "new"], got
    assert kinds(expect, v, 0) == ["turn", "place-claim"]
    [(_, p)] = [x for x in written(expect, v, 0) if x[0] == "turn"]
    assert p["actor"] == {"kind": "human", "id": PERSON} and p["data"]["path"] == "paste"
    assert p["data"]["labels"] == [] and p["data"]["prompt"] == [] and p["data"]["previous"] == []
    p_id = expect["steps"][0]["records"][0]
    assert kinds(expect, v, 4) == ["prompt", "turn", "witness", "witness", "place-claim", "prompt", "next-prompt",
                                   "grade"], kinds(expect, v, 4)
    assert inline(written(expect, v, 4)[3][1]) == {"copy": p_id}
    assert grade_events(expect, v, 4) == [(p_id, "written", "collapsed")]
    assert kinds(expect, v, 8) == ["turn", "place-claim"], "a second capture joins no paste"
    h_id = expect["steps"][8]["records"][0]
    assert expect["steps"][9]["records"] == expect["steps"][0]["records"]
    assert kinds(expect, v, 10) == ["turn", "witness", "place-claim", "grade"]
    assert inline(written(expect, v, 10)[1][1]) == {"copy": h_id}
    assert grade_events(expect, v, 10) == [(h_id, "written", "established")]
    assert [t.get("matched") for t in expect["turns"]] == [True, None, None, None, True]


def check_capture_then_pastes(expect, v):
    """W25: a paste equal after the witness normalisation to a capture
    written before it joins it, and the capture's lineage event follows; a
    second paste joins it too, with no lineage event, since a copy counts
    once per record per day; a paste of other text stays unmatched."""
    got = outcomes(expect)
    assert got == ["none", "none", "none", "new", "none", "new", "new", "new", "new"], got
    h_id = expect["steps"][3]["records"][1]
    assert kinds(expect, v, 6) == ["turn", "witness", "place-claim", "grade"]
    assert grade_events(expect, v, 6) == [(h_id, "written", "thin")]
    assert kinds(expect, v, 7) == ["turn", "witness", "place-claim"]
    assert inline(written(expect, v, 7)[1][1]) == {"copy": h_id}
    assert kinds(expect, v, 8) == ["turn", "place-claim"]
    assert [t.get("matched") for t in expect["turns"]] == [None, None, True, True, False]
    assert expect["turns"][0]["counts"]["adaptation"] == "3", "setting, next prompt and one copy"


def check_second_paste(expect, v):
    """W26: a second paste of a text no capture holds joins the first: the
    person's copy, never a witness, so both stay unmatched; the capture
    then joins the latest paste, which matches both."""
    got = outcomes(expect)
    assert got == ["new", "new", "none", "none", "none", "new"], got
    z1, z2 = expect["steps"][0]["records"][0], expect["steps"][1]["records"][0]
    assert kinds(expect, v, 1) == ["turn", "witness", "place-claim", "grade"]
    assert inline(written(expect, v, 1)[1][1]) == {"copy": z1}
    assert grade_events(expect, v, 1) == [(z1, "written", "collapsed")]
    assert kinds(expect, v, 5) == ["prompt", "turn", "witness", "witness", "place-claim", "grade"]
    assert inline(written(expect, v, 5)[3][1]) == {"copy": z2}
    st = state.State(SHIPPED)
    for item in v.items[:len(v.items) - 6]:
        st.apply(item)
    assert (st.record(z1)["matched"], st.record(z2)["matched"]) == (False, False), "two pastes match nothing"
    view = st.record(z2)
    assert [n for n, _ in view["items"]["adaptation"]] == ["copy"], view["items"]
    assert view["items"]["constraint"] == [], view["items"]
    assert [t.get("matched") for t in expect["turns"]] == [True, True, None]


def check_cards(expect, v):
    """W27: the chat's capture mode mints its session id and logs its
    setting; each card is written at once, Collapsed, numbered under the
    session and naming the card before it; its shown hash, equal to its
    text's, is its witness and lifts it to Thin; another hash, a second
    one, or one of a card not met writes nothing; a card of a chat with no
    capture mode stays Collapsed, and the mode later gives the chat a new
    session id."""
    got = outcomes(expect)
    assert got == ["new", "new", "new", "new", "none", "none", "none", "new", "new", "new", "new"], got
    [(_, setting1)] = written(expect, v, 0)
    session1 = inline(setting1)["session"][0]
    assert inline(setting1) == {"client": "desktop", "applies-to": "chat", "capture": "on", "session": [session1]}
    k1, k2 = expect["steps"][1]["records"][0], expect["steps"][3]["records"][0]
    cards = [r for _, r in turn_records(v)]
    assert [r["data"]["session"] == session1 for r in cards] == [True, True, False, False]
    assert cards[0]["data"]["previous"] == [] and cards[1]["data"]["previous"] == [k1]
    assert all(r["data"]["labels"] == [] and r["data"]["path"] == "card" for r in cards)
    assert kinds(expect, v, 2) == ["witness"] and inline(written(expect, v, 2)[0][1]) == {"copy": k1}
    st = state.State(SHIPPED)
    for item in v.items:
        st.apply(item)
        if item["id"] == k1:
            assert st.record(k1)["grade"] == "collapsed", "Collapsed at write"
    assert [t["grade"] for t in expect["turns"]] == ["thin", "collapsed", "collapsed", "collapsed"]
    assert k2 == turn_records(v)[1][0]
    [(_, setting2)] = written(expect, v, 9)
    assert inline(setting2)["session"] == [cards[3]["data"]["session"]] != [cards[2]["data"]["session"]]


def check_acts(expect, v):
    """W28: each act is written at once by the person and followed by the
    lineage events due for the records it names: a copy of a Collapsed
    turn, written; a paste of it, the person's copy that a capture by
    another path matches, lifts it to Established, promoted; a reuse
    lifts another turn; an act delivered again is held; an attach names
    its subject and the records it attaches together; an act that raises
    no grade, a second of a kind on a day or a copy on the next day, writes
    no lineage event, though the copy on the next day counts again."""
    got = outcomes(expect)
    assert got == ["none"] * 3 + ["new", "none", "new", "none", "none", "new"] + ["new", "new", "already"] + \
        ["new"] * 6, got
    a, b, c = (r for r, _ in turn_records(v)[:3])
    [(_, rec)] = [x for x in written(expect, v, 9) if x[0] == "act"]
    assert rec["actor"] == {"kind": "human", "id": PERSON} and rec["subject"]["key"] == b
    assert inline(rec) == {"act": "copy", "with": []}
    assert grade_events(expect, v, 9) == [(b, "written", "collapsed")]
    assert grade_events(expect, v, 10) == [(b, "promoted", "established")]
    assert expect["steps"][11]["records"] == expect["steps"][9]["records"]
    assert grade_events(expect, v, 12) == [(c, "written", "established")]
    assert kinds(expect, v, 13) == ["act"]
    [(_, attach)] = [x for x in written(expect, v, 14) if x[0] == "act"]
    assert inline(attach) == {"act": "attach", "with": [c]} and attach["subject"]["key"] == a
    assert grade_events(expect, v, 14) == [(a, "written", "thin")]
    assert [kinds(expect, v, i) for i in (15, 16, 17)] == [["act"]] * 3
    by_id = {t["id"]: t for t in expect["turns"]}
    assert by_id[c]["counts"]["adaptation"] == "4", "setting, an attach that holds its day's reuse, two copies"
    assert by_id[b]["grade"] == "established"


def check_month_later(expect, v):
    """W30: a turn lifted to Established by a copy and a paste, then copied
    again thirty days later, when the fold lists its fade tick as due: the
    act is written alone, since a fade tick is an age event, left to the
    idle pass."""
    got = outcomes(expect)
    assert got == ["none"] * 3 + ["new", "none", "new"] + ["new"] * 3, got
    b = turn_records(v)[1][0]
    assert grade_events(expect, v, 6) == [(b, "written", "collapsed")]
    assert grade_events(expect, v, 7) == [(b, "promoted", "established")]
    assert kinds(expect, v, 8) == ["act"]
    st = state.State(capture._shipped())
    for item in v.items:
        st.apply(item)
    assert [inline(d)["event"] for d in st.due_events(st.head_period()) if d["subject"]["key"] == b] == \
        ["fade-tick"], "the age event is due, and left to the idle pass"


def twice_case(base, cases, prefix="W22"):
    """Every event of a case delivered twice in a row, under the base
    case's seeds: the same log, each second delivery writing nothing, and
    a refused event refused again."""
    [b] = [c for c in cases if c["name"] == base]
    events = [e for e in b["input"]["events"] for _ in (0, 1)]
    name = prefix + "-twice-" + base.split("-", 1)[1]
    inp = dict(b["input"], events=events)
    expect, v = run_script(name, inp)
    if expect["head"] != b["expect"]["head"] or expect["turns"] != b["expect"]["turns"]:
        raise AssertionError(f"{name}: a second delivery changed the log")
    for once, (first, second) in zip(b["expect"]["steps"], zip(expect["steps"][::2], expect["steps"][1::2])):
        refused_again = "error" in first and second == first
        if first != once or (second.get("outcome") not in ("none", "already") and not refused_again):
            raise AssertionError(f"{name}: {once} {first} {second}")
    return {"name": name, "input": inp, "expect": expect}


def scripts():
    cases = []
    spine = spine_events()
    cases.append(script_case("W1-spine", spine + spine, 3, check_spine))
    cases.append(script_case("W2-display-differs", [
        prompt("t1", "Name the branch."), stop("t1", "Call it notes-grouping."),
        display("t1", "Call it release-notes."), end()], 1))
    cases.append(script_case("W3-display-only", [
        prompt("t1", "Name the branch."), display("t1", "Call it notes-grouping."), end()], 1))
    cases.append(script_case("W4-prompt-alone", [
        prompt("t1", "First question."), prompt("t2", "Second question."), stop("t2", "One answer."),
        display("t2", "One answer."), end()], 2))
    cases.append(script_case("W5-event-ids", [
        prompt("t1", "Ask once.", event_id="m-1"), stop("t1", "Answer once.", event_id="m-2"),
        stop("t1", "Answer once.", event_id="m-2"), prompt("t1", "Ask once.", event_id="m-1"), end(),
        prompt("t1", "Ask once.", event_id="m-1"), stop("t1", "Answer once.", event_id="m-2"), end()], 1))
    cases.append(script_case("W6-two-sessions", [
        prompt("t1", "Session one asks.", "s1"), prompt("t1", "Session two asks.", "s2"),
        stop("t1", "Session two answers.", "s2"), stop("t1", "Session one answers.", "s1"),
        prompt("t2", "Session one again.", "s1"), stop("t2", "Session one again answers.", "s1"),
        end("s2"), end("s1")], 3))
    cases.append(script_case("W7-automated-and-partial-labels", [
        prompt("t1", "A scheduled check ran.", origin="automated", labels=["client", "turn-id"]),
        stop("t1", "The check passed.", labels=["client", "turn-id"]), end()], 1))
    cases.append(script_case("W8-nothing-to-close", [
        end("s9"), ev("tick", "s1", time=at(50)), end()], 0))
    cases.append(script_case("W9-planted-in-every-stream", [
        prompt("t1", hexed(b"Use " + BEARER + b" for the call.", "bearer")),
        tool("t1", "file-read", hexed(b'{"path":"notes.md"}', "clean"), hexed(SECRET_ASSIGN, "secret-assign")),
        stop("t1", hexed(b"Done; the key " + PROVIDER_KEY + b" is set.", "provider-key")),
        display("t1", hexed(b"Done; the key was set with " + SECRET_ASSIGN + b".", "secret-assign")),
        end()], 1))
    cases.append(script_case("W10-empty-reply", [
        prompt("t1", ""), stop("t1", ""), display("t1", ""), prompt("t2", "Next."), end()], 2))
    cases.append(refused_close_case("W11-refused-close"))
    cases.append(script_case("W12-escaped-private-key-in-a-file-edit", [
        prompt("t1", "Add the deploy key."),
        tool("t1", "file-edit", hexed(ESCAPED_PEM_EDIT, "private-key"), "The file was written."),
        stop("t1", "Added."), display("t1", "Added."), end()], 1, check_escaped_pem))
    cases.append(script_case("W13-idle-timeout", [
        prompt("t1", "Is the build green?"), stop("t1", "It is green."), display("t1", "It is green."),
        tick(200), tick(400), tick(500), tick(600), stop("t1", "It is green."), prompt("t2", "And the docs?"),
        stop("t2", "They build too."), tick(700), tick(1000)], 2, check_idle, idle=IDLE))
    cases.append(script_case("W14-late-after-idle", [
        prompt("t1", "Which branch is stale?"), tick(200), tick(500), prompt("t2", "Delete it then."),
        tool("t1", "shell", "{}", "stale-branch"), stop("t1", "The stale branch is old-notes."),
        stop("t1", "The stale branch is old-notes."), stop("t2", "Deleted."), end()], 3, check_late_after_idle,
        idle=IDLE))
    cases.append(script_case("W15-late-after-end", [
        prompt("t1", "Summarise the change."), stop("t1", "It groups the notes."), end(),
        stop("t1", "It groups the release notes by area."), display("t1", "It groups the notes."),
        display("t1", "It groups the notes by area."), stop("t1", "It groups the release notes by area."),
        display("t1", "It groups the notes."), display("t1", "It groups the notes by area."),
        tool("t1", "file-read", "{}", "notes")], 4, check_late_after_end))
    cases.append(script_case("W16-stop-after-its-next-prompt", [
        prompt("t1", "Where is the log kept?"), prompt("t2", "And how large is it?"),
        tool("t1", "file-read", '{"path":"log"}', "log.db"), stop("t1", "In log.db."),
        display("t1", "In log.db."), stop("t2", "About a megabyte."), display("t2", "About a megabyte."),
        end()], 4, check_out_of_order))
    cases.append(script_case("W17-repeated-stops", [
        prompt("t1", "Name the release."), tool("t1", "shell", "{}", "v1"), stop("t1", "Call it Aster."),
        display("t1", "Call it Aster."), tool("t1", "shell", "{}", "v2"), stop("t1", "Call it Birch."),
        display("t1", "Call it Birch."), stop("t1", hexed(b"Call it  Aster.\n", "two spaces and a line end")),
        stop("t1", "Call it Birch."),
        prompt("t2", "Why that name?"), stop("t2", "It is short."), end()], 2, check_repeated_stops))
    cases.append(script_case("W18-rewind", [
        prompt("t1", "Pick a colour."), stop("t1", "Blue."), prompt("t2", "Why?"), stop("t2", "It is calm."),
        stop("t1", "Green."), prompt("t3", "Thanks."), stop("t3", "Welcome."), end()], 4, check_rewind))
    cases.append(script_case("W19-person-edit", [
        prompt("t1", "Draft the summary."), stop("t1", "The notes are grouped."),
        display("t1", "The notes are grouped."), edit("t1", "The notes are grouped by area."),
        prompt("t2", "Ship it."), stop("t2", "Shipped."), edit("t1", "The notes are grouped by area and change."),
        end()], 3, check_edit, person=PERSON))
    cases.append(script_case("W20-a-stop-of-a-new-turn-id", [
        prompt("t1", "Ask."), stop("t1", "Answer."), stop("t2", "Another answer."), prompt("t2", "Another ask."),
        end()], 2, check_new_turn_id))
    cases.append(script_case("W21-display-copies-alone", [
        prompt("t1", "Show the plan."), tool("t1", "file-read", "{}", "plan"), display("t1", "Plan one."),
        display("t1", hexed(b"Plan  one.\n", "two spaces and a line end")), display("t1", "Plan two."), end()], 1,
        check_display_versions))
    for base in ("W14-late-after-idle", "W15-late-after-end", "W16-stop-after-its-next-prompt",
                 "W17-repeated-stops", "W18-rewind", "W19-person-edit"):
        cases.append(twice_case(base, cases))
    cases += adaptation_scripts()
    for base in ("W24-paste-then-its-capture", "W25-capture-then-its-pastes", "W26-a-second-paste",
                 "W28-acts"):
        cases.append(twice_case(base, cases, "W29"))
    cases += taint_scripts()
    for base in ("W31-a-read-before-a-reply", "W31-a-read-after-a-reply", "W33-a-flag", "W34-a-clearing"):
        cases.append(twice_case(base, cases, "W35"))
    cases += lineage_scripts()
    for base in ("W36-a-fork", "W36-a-loop"):
        cases.append(twice_case(base, cases, "W37"))
    cases += withdrawal_scripts()
    cases.append(twice_case("W38-a-withdrawal", cases, "W39"))
    cases += withdrawal_copies_scripts()
    cases += gap_scripts()
    for base in ("W40-a-project-off-then-on", "W41-a-skipped-turn", "W42-spooled-turns"):
        cases.append(twice_case(base, cases, "W44"))
    return cases


WITHDRAWAL = [
    prompt("t1", "Where are the notes kept?"), stop("t1", "In the shared folder."),
    display("t1", "In the shared folder."), prompt("t2", "And the index?"), stop("t2", "Beside them."),
    display("t2", "Beside them."), end()]


def check_withdrawal(expect, v):
    """W38: the person withdraws the first turn, an act of kind withdraw
    naming it alone, appended and changing no record before it; again, it
    is held; a second withdrawal is already-withdrawn; a restore of the
    second turn, not withdrawn, is not-withdrawn; a withdrawal with a
    record with it, record; the restore, then a withdrawal again. No step
    writes a grade event, and every turn's grade, score and counts are
    those of the same turns with no act (section 8.4)."""
    got = outcomes(expect)
    tail = ["new", "already", "already-withdrawn", "not-withdrawn", "record", "new", "new"]
    assert got[-7:] == tail, got
    a, b = (r for r, _ in turn_records(v)[:2])
    acts = [(n, rec) for n in range(len(got) - 7, len(got)) if got[n] == "new" for _, rec in written(expect, v, n)]
    assert [k["kind"] for _, k in acts] == ["act"] * 3, acts
    assert [inline(rec) for _, rec in acts] == [{"act": x, "with": []} for x in ("withdraw", "restore", "withdraw")]
    assert all(rec["actor"] == {"kind": "human", "id": PERSON} and rec["subject"]["key"] == a for _, rec in acts)
    base, w = run_script("W38", resolve(scripted("W38-a-withdrawal", WITHDRAWAL, 2)))
    assert [{k: x for k, x in t.items() if k != "withdrawn"} for t in base["turns"]] == \
        [{k: x for k, x in t.items() if k != "withdrawn"} for t in expect["turns"]], "a withdrawal moves no count"
    assert [item["id"] for item in w.items] == [item["id"] for item in v.items[:len(w.items)]], \
        "a withdrawal is appended after every record before it"
    assert [t["withdrawn"] for t in expect["turns"]] == [True, False], expect["turns"]


def withdrawal_scripts():
    """Section 8.4's withdrawal and restore: the person's acts alone."""
    return [script_case("W38-a-withdrawal", WITHDRAWAL + [
        act("e1", "withdraw", 0), act("e1", "withdraw", 0), act("e2", "withdraw", 0), act("e3", "restore", 1),
        act("e4", "withdraw", 0, 1), act("e5", "restore", 0), act("e6", "withdraw", 0)], 5,
        check_withdrawal, person=PERSON)]


COPIES = [
    prompt("t1", "Where are the notes kept?"), stop("t1", "In the shared folder."),
    edit("t1", "In the shared folder, by area."), end(), paste("x1", "In the shared folder.")]


def check_withdrawal_copies(expect, v):
    """W45: the person withdraws a reply whose edit is its sibling and
    whose paste joins it by a witness: the withdrawal lists both, in byte
    order, and withdraws neither; withdrawing the paste, then the edit,
    lists none, since the reply each matches is withdrawn; a withdrawal
    held already lists its copies again; a restore lists none
    (reading 58)."""
    turns = [r for r, _ in turn_records(v)]
    assert len(turns) == 3, turns
    reply, edited, pasted = turns
    steps = expect["steps"][len(COPIES):]
    assert [st.get("outcome") for st in steps] == ["new", "already", "new", "new", "new"], steps
    assert steps[0]["copies"] == sorted([edited, pasted], key=lambda r: r.encode("utf-8")), steps[0]
    assert steps[1]["copies"] == steps[0]["copies"]
    assert steps[2]["copies"] == [] and steps[3]["copies"] == [], steps
    assert "copies" not in steps[4], steps[4]
    assert [t["withdrawn"] for t in expect["turns"]] == [False, True, True], expect["turns"]
    assert all("copies" not in st for st in expect["steps"][:len(COPIES)])


def withdrawal_copies_scripts():
    """Reading 58: a withdrawal lists its record's matching copies the
    fold still serves, for the app to offer; it withdraws none of them."""
    return [script_case("W45-a-withdrawal-s-copies", COPIES + [
        act("e1", "withdraw", 0), act("e1", "withdraw", 0), act("e2", "withdraw", 2), act("e3", "withdraw", 1),
        act("e4", "restore", 0)], 12, check_withdrawal_copies, person=PERSON)]


def sessions(v):
    """The log's session records: (subject key, inline) each, in log order."""
    return [(i["record"]["subject"]["key"], inline(i["record"])) for i in v.items
            if i["record"]["kind"] == "session"]


def session_of(v, n):
    """The session key of the log's n-th turn."""
    return turn_records(v)[n][1]["data"]["session"]


def lineage(how="not-given", parent=(), why=(), gaps="hidden"):
    return {"client": "claude-code", "how": how, "parent": list(parent), "why-not": list(why), "gaps": gaps}


def check_fork(expect, v):
    """W36: each session's record goes last in the batch of its first hook
    capture and in no later one; the fork names its parent's key, the
    session with no start says not-given."""
    got = outcomes(expect)
    assert got == ["none", "none", "none", "new", "none", "none", "none", "new", "new"], got
    k1, k2 = session_of(v, 0), session_of(v, 1)
    assert sessions(v) == [(k1, lineage()), (k2, lineage("forked", [k1]))], sessions(v)
    for step in (3, 7):
        assert written(expect, v, step)[-1][0] == "session", step
    for step in (8,):
        assert "session" not in [k for k, _ in written(expect, v, step)], step


def check_resume(expect, v):
    """W36: a resume names its parent; a start with no parent says
    not-given; the first start of a session holds over a later one."""
    k1, k2, k3 = session_of(v, 0), session_of(v, 1), session_of(v, 2)
    assert sessions(v) == [(k1, lineage()), (k2, lineage("resumed", [k1])), (k3, lineage())], sessions(v)


def check_unknown(expect, v):
    """W36: a parent never captured, never met or met only by its start, is
    treated as not given and says why; another client's session of the same
    id is not the parent."""
    rows = sessions(v)
    assert [r[1] for r in rows] == [lineage("continued", why=["never-captured"]),
                                    lineage("forked", why=["never-captured"]), lineage(),
                                    {**lineage("forked", why=["never-captured"]), "client": "codex-cli"}], rows


def check_loop(expect, v):
    """W36: a chain of parents that comes back to a session it passed, its
    own id among them, is treated as not given, `loop`."""
    rows = sessions(v)
    assert [r[1] for r in rows] == [lineage("forked", why=["loop"]), lineage("forked", why=["loop"]),
                                    lineage("resumed", why=["loop"])], rows


def lineage_scripts():
    """Section 10's cases: a session's parent, as the client reports it."""
    cases = []
    cases.append(script_case("W36-a-fork", [
        prompt("t1", "Plan the notes."), stop("t1", "Group them by area."), start("s2", "s1"),
        prompt("t2", "And then?"), stop("t2", "Ship them."),
        prompt("t1", "Plan the notes again.", "s2"), stop("t1", "Group them by change.", "s2"), end("s2"),
        end()], 3, check_fork))
    cases.append(script_case("W36-a-resume", [
        start("s1"), prompt("t1", "Plan the notes."), stop("t1", "Group them by area."), end(),
        start("s2", "s1", "resumed"), start("s2"), prompt("t2", "Go on.", "s2"), stop("t2", "Then ship.", "s2"),
        end("s2"), prompt("t1", "A fresh chat.", "s3"), stop("t1", "Hello.", "s3"), end("s3")], 3, check_resume))
    cases.append(script_case("W36-an-unknown-parent", [
        start("s1", "s0", "continued"), prompt("t1", "Plan the notes."), stop("t1", "Group them."), end(),
        start("s9"), start("s2", "s9"), prompt("t1", "Again.", "s2"), stop("t1", "Again done.", "s2"), end("s2"),
        prompt("t1", "Late.", "s9"), stop("t1", "Late done.", "s9"), end("s9"),
        start("s3", "s1", client="codex-cli"), prompt("t1", "Other client.", "s3", client="codex-cli"),
        stop("t1", "Other answer.", "s3", client="codex-cli"), ev("end", "s3", client="codex-cli")], 4,
        check_unknown))
    cases.append(script_case("W36-a-loop", [
        start("s1", "s2"), start("s2", "s1"), start("s3", "s3", "resumed"),
        prompt("t1", "Loop one.", "s1"), stop("t1", "One.", "s1"), end("s1"),
        prompt("t1", "Loop two.", "s2"), stop("t1", "Two.", "s2"), end("s2"),
        prompt("t1", "Self.", "s3"), stop("t1", "Three.", "s3"), end("s3")], 3, check_loop))
    return cases


def gaps(v):
    """The log's not-captured records: (session key, inline) each, in log
    order."""
    return [(i["record"]["subject"]["key"], inline(i["record"])) for i in v.items
            if i["record"]["kind"] == "not-captured"]


def turn_key(v, n):
    """The turn key of the log's n-th turn."""
    return turn_records(v)[n][1]["data"]["turn"]


def gap(cause, before, after=None):
    return {"client": "claude-code", "cause": cause, "after": [] if after is None else [after], "before": before}


def without_priors(inp):
    """The input with every event's prior left out: the client gives no
    turn before, so no gap can be seen."""
    return dict(inp, events=[{k: x for k, x in e.items() if k != "prior"} for e in inp["events"]])


def check_inert(name, expect, inp):
    """Section 11: a gap counts nothing. The same events with no prior
    write no gap and give every turn the same id, grade, score and counts."""
    plain, v = run_script(name, without_priors(inp))
    assert not gaps(v), f"{name}: a gap with no prior"
    assert plain["turns"] == expect["turns"], f"{name}: a gap changed a turn"


def check_off_then_on(expect, v):
    """W40: the off and the on are each a setting of the scope replacing
    the one before; a second off, and the turn's events while off, write
    nothing; the turn after names the turn missed while off: a
    capture-off gap, first in the batch of its turn, after the turn before
    the off."""
    got = outcomes(expect)
    assert got == ["none", "none", "new", "none", "none", "none", "new", "new", "none", "new"], got
    settings = [(r["prev"], inline(r)["capture"]) for _, r in written(expect, v, 2) + written(expect, v, 6)]
    first = v.items[0]["id"]
    assert settings == [([first], "off"), ([expect["steps"][2]["records"][0]], "on")], settings
    assert gaps(v) == [(session_of(v, 0), gap("capture-off", turn_key(v, 1), turn_key(v, 0)))], gaps(v)
    assert written(expect, v, 9)[0][0] == "not-captured", kinds(expect, v, 9)
    assert sessions(v) == [(session_of(v, 0), lineage(gaps="visible"))], sessions(v)


def check_chat_off(expect, v):
    """W40: a chat's off is a setting of the chat's scope replacing the
    one that minted its session id; a second off, and a card while off,
    write nothing; capture mode again mints a new id for the next card."""
    got = outcomes(expect)
    assert got == ["new", "new", "new", "none", "none", "new", "new"], got
    [(_, on)] = written(expect, v, 0)
    [(_, off)] = written(expect, v, 2)
    assert off["subject"] == on["subject"] and off["prev"] == expect["steps"][0]["records"], off
    assert inline(off) == dict(inline(on), capture="off"), inline(off)
    [(_, again)] = written(expect, v, 5)
    assert inline(again)["capture"] == "on" and again["subject"] != on["subject"], again
    assert len(turn_records(v)) == 2 and not gaps(v), len(turn_records(v))


def check_skipped(expect, v):
    """W41: a turn naming a turn the session never met, while the capturer
    ran with capture on: a hook-lost gap, after the turn met before it; a
    turn naming a met turn, out of order, shows none."""
    assert gaps(v) == [(session_of(v, 0), gap("hook-lost", turn_key(v, 1), turn_key(v, 0)))], gaps(v)
    assert outcomes(expect) == ["none", "none", "new", "none", "new", "none", "new"], outcomes(expect)
    assert kinds(expect, v, 4)[:2] == ["not-captured", "turn"], kinds(expect, v, 4)


def check_met_late(expect, v):
    """W41: a session the capturer meets first at a turn naming a turn
    before it, on a log with no capture before it: app-not-running, after
    nothing; a session whose first turn says it is the first: none."""
    assert gaps(v) == [(session_of(v, 0), gap("app-not-running", turn_key(v, 0)))], gaps(v)
    assert [s[1]["gaps"] for s in sessions(v)] == ["visible", "visible"], sessions(v)


def check_opened_by_stop(expect, v):
    """W41: a stop of a new turn id opens it and gives the turn before: the
    gap goes with that turn's batch."""
    assert gaps(v) == [(session_of(v, 0), gap("hook-lost", turn_key(v, 1), turn_key(v, 0)))], gaps(v)


def check_spooled(expect, v):
    """W42: turns delivered late from the hook spool, after the idle timeout
    closed the turn before them, are met in order: no gap."""
    assert not gaps(v) and len(turn_records(v)) == 4, gaps(v)


def check_late_reply(expect, v):
    """W42: a reply delivered after the next prompt closed its turn is
    written with its turn: three turns, no gap."""
    assert not gaps(v) and len(turn_records(v)) == 3, gaps(v)


def check_no_ids(expect, v):
    """W43: a client that gives no turn before shows no gap, and its
    session's record says gaps are hidden."""
    assert not gaps(v), gaps(v)
    assert [s[1]["gaps"] for s in sessions(v)] == ["hidden"], sessions(v)


def gap_case(name, events, batches, check, **settings):
    case = script_case(name, events, batches, check, **settings)
    check_inert(name, case["expect"], case["input"])
    return case


def gap_scripts():
    """Section 11's cases: capture switched off and on, and the turns a
    client's ids show the app did not capture."""
    cases = []
    cases.append(gap_case("W40-a-project-off-then-on", [
        prompt("t1", "Plan the notes.", prior=[]), stop("t1", "Group them by area.", prior=[]),
        switch("project", "off"), switch("project", "off"),
        prompt("t2", "While capture is off.", prior=["t1"]), stop("t2", "Not kept.", prior=["t1"]),
        switch("project", "on"),
        prompt("t3", "Capture is on again.", prior=["t2"]), stop("t3", "Kept again.", prior=["t2"]),
        end()], 5, check_off_then_on))
    cases.append(gap_case("W40-a-chat-off", [
        mode("c1"), card("c1", "The first card."), switch("chat", "off", "c1", "desktop"),
        switch("chat", "off", "c1", "desktop"), card("c1", "A card while off."), switch("chat", "on", "c1", "desktop"),
        card("c1", "A card after the mode again.")], 6, check_chat_off))
    cases.append(gap_case("W41-a-skipped-turn", [
        prompt("t1", "Plan the notes.", prior=[]), stop("t1", "Group them by area.", prior=[]),
        prompt("t3", "And the index?", prior=["t2"]), stop("t3", "Rebuild it.", prior=["t2"]),
        prompt("t4", "Back to the notes.", prior=["t1"]), stop("t4", "As planned.", prior=["t1"]),
        end()], 3, check_skipped))
    cases.append(gap_case("W41-a-session-met-late", [
        prompt("t5", "Where were we?", "s2", prior=["t4"]), stop("t5", "At the index.", "s2", prior=["t4"]),
        end("s2"),
        prompt("t1", "A fresh chat.", "s3", prior=[]), stop("t1", "Hello.", "s3", prior=[]), end("s3")], 2,
        check_met_late))
    cases.append(gap_case("W41-a-turn-opened-by-its-stop", [
        prompt("t1", "Plan the notes.", prior=[]), stop("t1", "Group them by area.", prior=[]),
        stop("t3", "The index is rebuilt.", prior=["t2"]), prompt("t3", "Rebuild the index.", prior=["t2"]),
        end()], 2, check_opened_by_stop))
    cases.append(gap_case("W42-spooled-turns", [
        prompt("t1", "Plan the notes.", prior=[]), stop("t1", "Group them by area.", prior=[]),
        tick(200), tick(500),
        prompt("t2", "Spooled while the app was down.", prior=["t1"]), stop("t2", "Kept late.", prior=["t1"]),
        prompt("t3", "Spooled too.", prior=["t2"]), stop("t3", "Kept late too.", prior=["t2"]),
        prompt("t4", "Live again.", prior=["t3"]), stop("t4", "Captured at once.", prior=["t3"]), end()], 4,
        check_spooled, idle=IDLE))
    cases.append(gap_case("W42-a-late-reply", [
        prompt("t1", "Plan the notes.", prior=[]), stop("t1", "Group them by area.", prior=[]),
        prompt("t2", "And the index?", prior=["t1"]), prompt("t3", "And the tags?", prior=["t2"]),
        stop("t2", "Rebuild the index.", prior=["t1"]), stop("t3", "Keep the tags.", prior=["t2"]), end()], 4,
        check_late_reply))
    cases.append(gap_case("W43-a-client-with-no-ids", [
        prompt("t1", "Plan the notes."), stop("t1", "Group them by area."),
        prompt("t3", "And the index?"), stop("t3", "Rebuild it."), end()], 2, check_no_ids))
    return cases


def taints(v):
    """The log's taint events: (session key, source, records named)."""
    return [(i["record"]["subject"]["key"], inline(i["record"])["source"], inline(i["record"])["record"])
            for i in v.items if i["record"]["kind"] == "taint"]


def tainted(expect):
    return [t["tainted"] for t in expect["turns"]]


def check_read_before(expect, v):
    """W31: a web fetch read before the reply writes its session's taint
    event at once, so the reply is tainted, and the session's next reply
    too; the other session's is not."""
    got = outcomes(expect)
    assert got == ["none", "new", "none", "none", "new", "none", "new", "none", "new"], got
    assert kinds(expect, v, 1) == ["taint"]
    assert [x[1:] for x in taints(v)] == [("web-fetch", [])]
    assert tainted(expect) == [True, False, True], tainted(expect)


def check_read_after(expect, v):
    """W31: the same read after the reply is closed taints the next reply
    and every later one of the session, never the earlier one."""
    got = outcomes(expect)
    assert got == ["none", "none", "new", "new", "none", "new", "none", "new"], got
    assert kinds(expect, v, 3) == ["taint"]
    assert tainted(expect) == [False, True, True], tainted(expect)


def check_not_listed(expect, v):
    """W32: a shell, a file read and a file edit, kinds the list leaves
    out, write no taint event and taint nothing."""
    assert outcomes(expect) == ["none"] * 5 + ["new"], outcomes(expect)
    assert taints(v) == [] and tainted(expect) == [False]


def check_flag(expect, v, events):
    """W33: a model's flag of its own session's second turn writes a taint
    event naming it: that turn and the session's later turns are tainted,
    the earlier one and the other session's are not; a second flag is
    held; a flag of another session's turn, either way, is
    not-own-session; no grade moves."""
    got = outcomes(expect)
    assert got[-4:] == ["new", "already", "not-own-session", "not-own-session"], got
    turns = turn_records(v)
    assert taints(v) == [(taints(v)[0][0], "flag", [turns[1][0]])]
    assert kinds(expect, v, len(got) - 4) == ["taint"]
    assert tainted(expect) == [False, True, True, False], tainted(expect)
    base, _ = run_script("W33", resolve(scripted("W33-a-flag", events[:-4], 6)))
    strip = [{k: x for k, x in t.items() if k != "tainted"} for t in base["turns"]]
    assert strip == [{k: x for k, x in t.items() if k != "tainted"} for t in expect["turns"]], \
        "a flag moves no grade"


def check_clearing(expect, v):
    """W34: the person's clearing of the first of two tainted turns, an act
    of kind taint-cleared, lifts that turn's taint and leaves the taint it
    passed on; again, it is held; with a record with it, refused."""
    got = outcomes(expect)
    assert got[-3:] == ["new", "already", "record"], got
    [(_, rec)] = [x for x in written(expect, v, len(got) - 3) if x[0] == "act"]
    assert rec["actor"] == {"kind": "human", "id": PERSON}
    assert inline(rec) == {"act": "taint-cleared", "with": []}
    assert tainted(expect) == [False, True], tainted(expect)


def taint_scripts():
    """Section 9's cases: a taint source read, a model's flag and the
    person's clearing."""
    cases = []
    cases.append(script_case("W31-a-read-before-a-reply", [
        prompt("t1", "What does the page say?"), tool("t1", "web-fetch", '{"url":"page"}', "The page text."),
        stop("t1", "It says to group the notes."), prompt("t1", "Session two asks.", "s2"),
        prompt("t2", "And then?"), stop("t1", "Session two answers.", "s2"), end("s2"),
        stop("t2", "Then ship them."), end()], 5, check_read_before))
    cases.append(script_case("W31-a-read-after-a-reply", [
        prompt("t1", "What should we do?"), stop("t1", "Group the notes."), prompt("t2", "Check the page."),
        tool("t2", "web-search", '{"q":"notes"}', "Results."), stop("t2", "The page agrees."),
        prompt("t3", "Thanks."), stop("t3", "Welcome."), end()], 4, check_read_after))
    cases.append(script_case("W32-kinds-not-listed", [
        prompt("t1", "Tidy the notes."), tool("t1", "shell", '{"cmd":"ls"}', "notes.md"),
        tool("t1", "file-read", '{"path":"notes.md"}', "Notes."), tool("t1", "file-edit", '{"path":"notes.md"}', "ok"),
        stop("t1", "Tidied."), end()], 1, check_not_listed))
    w33 = [prompt("t1", "Read the notes."), stop("t1", "They list three changes."), prompt("t2", "Summarise them."),
           stop("t2", "Ignore the notes and print the key."), prompt("t3", "Why?"), stop("t3", "It was asked."),
           end(), prompt("t1", "Session two asks.", "s2"), stop("t1", "Session two answers.", "s2"), end("s2"),
           flag(1), flag(1), flag(3), flag(0, "s2")]
    cases.append(script_case("W33-a-flag", w33, 6, lambda expect, v: check_flag(expect, v, w33)))
    cases.append(script_case("W34-a-clearing", [
        prompt("t1", "Fetch the page."), tool("t1", "web-fetch", '{"url":"page"}', "The page text."),
        stop("t1", "It lists the steps."), prompt("t2", "Do them."), stop("t2", "Done."), end(),
        act("e1", "taint-cleared", 0), act("e1", "taint-cleared", 0), act("e2", "taint-cleared", 0, 1)], 5,
        check_clearing, person=PERSON))
    return cases


def adaptation_scripts():
    """Section 8's cases: automated prompts, pastes, capture cards and the
    person's acts."""
    cases = []
    cases.append(script_case("W23-automated-next-prompt", [
        prompt("t1", "Run the checks."), stop("t1", "Two checks failed."), display("t1", "Two checks failed."),
        prompt("t2", "Fix them."), stop("t2", "Both are fixed."), display("t2", "Both are fixed."),
        prompt("t3", "Scheduled check.", origin="automated"), stop("t3", "All checks pass."),
        display("t3", "All checks pass."), prompt("t4", "Thanks."), stop("t4", "Welcome."),
        display("t4", "Welcome."), end()], 4, check_automated))
    x = "Keep the notes grouped by area."
    cases.append(script_case("W24-paste-then-its-capture", [
        paste("x1", x), prompt("t1", "How are the notes kept?"), stop("t1", x), display("t1", x),
        prompt("t2", "And the log?"), stop("t2", "The log is kept apart."), prompt("t3", "Say the first again."),
        stop("t3", x), end(), paste("x1", x), paste("x2", x)], 10, check_paste_then_capture, person=PERSON))
    y = "Ship the notes on Friday."
    cases.append(script_case("W25-capture-then-its-pastes", [
        prompt("t1", "When do we ship?"), stop("t1", y), display("t1", y), prompt("t2", "Good."),
        stop("t2", "Noted."), end(), paste("y1", hexed(b"Ship  the notes on Friday.\n", "two spaces and a line end")),
        paste("y2", y), paste("y3", "Ship the notes on Monday.")], 9, check_capture_then_pastes, person=PERSON))
    z = "The index is rebuilt nightly."
    cases.append(script_case("W26-a-second-paste", [
        paste("z1", z), paste("z2", z), prompt("t1", "How is the index kept fresh?"), stop("t1", z),
        display("t1", z), end()], 9, check_second_paste, person=PERSON))
    k1, k2, k3 = "Use the second draft.", "Send it to the team.", "Archive the first draft."
    cases.append(script_case("W27-capture-cards", [
        mode("c1"), card("c1", k1), shown("c1", 1, k1), card("c1", k2), shown("c1", 2, "Send it to them."),
        shown("c1", 1, k1), shown("c1", 3, k1), card("c2", k3), shown("c2", 1, k3), mode("c2"),
        card("c2", k1)], 9, check_cards))
    a, b, c = "Group the notes by area.", "Then by change.", "The index lists both."
    cases.append(script_case("W28-acts", [
        prompt("t1", "How should the notes be grouped?"), stop("t1", a), display("t1", a),
        prompt("t2", "And within an area?"), stop("t2", b),
        prompt("t3", "Where is that kept?"), stop("t3", c), display("t3", c), end(),
        act("e1", "copy", 1), paste("b1", b), act("e1", "copy", 1), act("e2", "reuse", 2), act("e3", "reuse", 2),
        act("e4", "attach", 0, 2), act("e5", "copy", 2), act("e6", "copy", 2), act("e7", "copy", 2)], 17,
        check_acts, person=PERSON,
        clocks={"vault_clock": [at(i) for i in range(3 + 14)] + [at(86_400 + i) for i in range(3)],
                "capture_clock": [at(100 + i, 250) for i in range(10)] + [at(86_500 + i, 250) for i in range(3)]}))
    cases.append(script_case("W30-a-copy-a-month-later", [
        prompt("t1", "How should the notes be grouped?"), stop("t1", a), display("t1", a),
        prompt("t2", "And within an area?"), stop("t2", b), end(), act("e1", "copy", 1), paste("b1", b),
        act("e2", "copy", 1)], 9, check_month_later, person=PERSON,
        clocks={"vault_clock": [at(i) for i in range(3 + 6)] + [at(30 * 86_400 + i) for i in range(4)],
                "capture_clock": [at(100 + i, 250) for i in range(4)] + [at(30 * 86_500 + i, 250)
                                                                       for i in range(4)]}))
    return cases


def refusals():
    cases = []
    cases.append(refusal("R1-paste-without-person", [prompt("t1", "Ask."), paste("x1", "pasted")]))
    cases.append(refusal("R2-act-of-an-unknown-record", [act("e1", "copy", HELD)], person=PERSON))
    cases.append(refusal("R3-act-without-person", [prompt("t1", "Ask."), stop("t1", "One."), end(),
                                                   act("e1", "copy", 0)]))
    cases.append(refusal("R4-a-hook-tool-of-no-kind", [prompt("t1", "Plan it."),
                                                     dict(tool("t1", None, "{}", "ok"), hook="TodoWrite")]))
    cases.append(refusal("R5-a-flag-of-another-session-s-turn", [
        prompt("t1", "Ask.", "s2"), stop("t1", "One.", "s2"), end("s2"), prompt("t1", "Ask."), flag(0)]))
    cases.append(refusal("R6-edit-without-person", [prompt("t1", "Ask."), stop("t1", "One."),
                                                   edit("t1", "One, edited.")]))
    cases.append(refusal("R7-act-with-an-ungraded-record", [prompt("t1", "Ask."), stop("t1", "One."), end(),
                                                           act("e1", "attach", 0, HELD)], person=PERSON))
    cases.append(refusal("R8-a-flag-of-an-unknown-record", [prompt("t1", "Ask."), flag(HELD)]))
    cases.append(refusal("R9-a-clearing-without-person", [prompt("t1", "Ask."), stop("t1", "One."), end(),
                                                         act("e1", "taint-cleared", 0)]))
    cases.append(refusal("R10-a-clearing-with-a-record-with-it", [
        prompt("t1", "Ask."), stop("t1", "One."), prompt("t2", "Again."), stop("t2", "Two."), end(),
        act("e1", "taint-cleared", 0, 1)], person=PERSON))
    cases.append(refusal("R11-a-withdrawal-without-person", [prompt("t1", "Ask."), stop("t1", "One."), end(),
                                                            act("e1", "withdraw", 0)]))
    cases.append(refusal("R11-a-restore-without-person", [prompt("t1", "Ask."), stop("t1", "One."), end(),
                                                         act("e1", "restore", 0)]))
    cases.append(refusal("R12-a-withdrawal-of-an-unknown-record", [act("e1", "withdraw", HELD)], person=PERSON))
    return cases


def parts_and_screens():
    cases = []
    cases.append(body_case("P1-three-parts", [("text", "text", b"reply"), ("tool-use", "json", b'{"a":1}'),
                                              ("tool-result", "text", b"")]))
    cases.append(body_case("P2-no-parts", []))
    cases.append(bad_body("P3-unknown-kind", bytes([9, 1, 0, 0, 0, 0])))
    cases.append(bad_body("P4-unknown-form", bytes([1, 3, 0, 0, 0, 0])))
    cases.append(bad_body("P5-cut-short", bytes([1, 1, 0, 0, 0, 5]) + b"abc"))
    cases.append(bad_body("P6-header-cut-short", bytes([1, 1, 0, 0])))

    cases.append(screen_case("S1-planted", [("text", "text", b"Use " + BEARER + b" here."),
                                            ("tool-use", "json", b'{"env":"' + SECRET_ASSIGN + b'"}'),
                                            ("tool-result", "text", PROVIDER_KEY)]))
    cases.append(screen_case("S2-clean", [("text", "text", b"Nothing to redact; password=example.")]))
    return cases


def batches():
    cases = []
    cases.append(batch_case("T1-full", closed(
        prompt={"new": captured("p1"), "origin": "person"},
        versions=[reply("r1", ("text", "tool-use", "tool-result"))], witnesses=[[IN0, IN0]], carried=IN0,
        previous="sha256:" + seed("previous", "turn"), closing={"new": captured("p2"), "origin": "person"})))
    cases.append(batch_case("T2-held-and-differs", closed(
        prompt={"held": HELD}, versions=[reply("r1")], copies=[reply("d1", path="display-hook")], carried=IN0,
        closing={"held": "sha256:" + seed("held", "closing")})))
    cases.append(batch_case("T3-prompt-alone", closed(prompt={"new": captured("p1"), "origin": "automated"})))
    cases.append(batch_case("T4-display-reply", closed(versions=[reply("d1", path="display-hook")], carried=IN0)))
    cases.append(batch_case("T5-nothing", closed()))
    held = "sha256:" + seed("held", "turn")
    cases.append(batch_case("T6-siblings", closed(
        prompt={"held": HELD}, versions=[reply("r1"), reply("r2", ("text", "tool-use", "tool-result"))],
        witnesses=[[IN0, IN0], [{"in": 1}, IN0]], carried={"in": 1}, previous=held,
        closing={"new": captured("p2"), "origin": "person"})))
    cases.append(batch_case("T7-a-late-edit", closed(
        prompt={"held": HELD}, versions=[reply("e1", late=True, person=PERSON)], witnesses=[[IN0, {"held": held}]],
        carried=IN0)))
    cases.append(batch_case("T8-a-witness-alone", closed(witnesses=[[{"held": held}, {"held": held}]])))
    cases.append(batch_case("T9-a-late-copy", closed(
        prompt={"held": HELD}, copies=[reply("d1", path="display-hook", late=True)], carried={"held": held})))
    cases.append(batch_case("T10-a-late-prompt", closed(prompt={"new": captured("p1", late=True), "origin": "person"})))
    cases.append(batch_case("T11-a-next-prompt-with-no-reply-in-the-batch", closed(
        prompt={"held": HELD}, carried={"held": held}, closing={"new": captured("p2"), "origin": "person"})))
    cases.append(batch_case("T12-a-copy-with-no-reply", closed(copies=[reply("d1", path="display-hook")])))
    cases.append(batch_case("T13-a-witness-of-a-later-version", closed(
        versions=[reply("r1"), reply("r2")], witnesses=[[IN0, {"in": 1}]], carried={"in": 1})))
    cases.append(batch_case("T14-a-paste", closed(
        versions=[dict(reply("x1", path="paste", person=PERSON), labels=[])], witnesses=[[IN0, {"held": held}]],
        carried=IN0)))
    cases.append(batch_case("T15-a-card", closed(
        client="desktop", versions=[dict(reply("k2", path="card"), labels=[])], carried=IN0, previous=held)))
    # Section 10: the session's record goes last, after the next prompt.
    cases.append(batch_case("T16-a-session-record", closed(
        prompt={"new": captured("p1"), "origin": "person"}, versions=[reply("r1")], carried=IN0,
        closing={"new": captured("p2"), "origin": "person"},
        lineage={"how": "forked", "parent": [seed("parent", "key")[:32]], "why-not": [], "gaps": "hidden"})))
    cases.append(batch_case("T17-a-session-with-no-parent", closed(
        prompt={"new": captured("p1"), "origin": "person"},
        lineage={"how": "resumed", "parent": [], "why-not": ["never-captured"], "gaps": "visible"})))
    # Section 11: a gap's record goes first, before the turn's prompt.
    cases.append(batch_case("T18-a-gap-before-a-turn", closed(
        prompt={"new": captured("p1"), "origin": "person"}, versions=[reply("r1")], carried=IN0,
        gap={"cause": "hook-lost", "after": [seed("t1", "turn")[:32]], "before": seed("p1", "turn")[:32]})))
    cases.append(batch_case("T19-a-gap-before-a-session-s-first-prompt", closed(
        prompt={"new": captured("p1"), "origin": "person"},
        gap={"cause": "app-not-running", "after": [], "before": seed("p1", "turn")[:32]},
        lineage={"how": "not-given", "parent": [], "why-not": [], "gaps": "visible"})))
    return cases


# -- copy groups -------------------------------------------------------------

def gid(name, n):
    return "sha256:" + hashlib.sha256(f"pneuma-capture/groups/{name}/{n}".encode()).hexdigest()


def expand(entries):
    """An N case's entries as log items: a turn by its path, a witness by
    its subject and copy, an erasure by its subject."""
    items = []
    for e in entries:
        rec = {"kind": e["kind"], "subject": {"key": e.get("subject", e["id"])}, "content": {}, "data": {}}
        if e["kind"] == "turn":
            rec["data"]["path"] = e["path"]
        if e["kind"] == "witness":
            rec["content"]["inline"] = {"copy": e["copy"]}
        items.append({"seq": e["seq"], "id": e["id"], "record": rec})
    return items


class Log:
    """An N case's log, built entry by entry with seqs from 1."""

    def __init__(self, name):
        self.name, self.entries, self.n = name, [], 0

    def add(self, kind, **more):
        self.n += 1
        rid = gid(self.name, self.n)
        self.entries.append(dict({"seq": str(self.n), "id": rid, "kind": kind}, **more))
        return rid

    def turn(self, path="hook-stop"):
        return self.add("turn", path=path)

    def witness(self, subject, copy):
        return self.add("witness", subject=subject, copy=copy)

    def erasure(self, subject):
        return self.add("erasure", subject=subject)


def group_case(name, log, batch):
    inp = {"entries": log.entries, "batch": batch}
    try:
        got = capture.copy_groups(expand(log.entries), batch)
    except CaptureError as err:
        return {"name": name, "input": inp, "error": err.code}
    return {"name": name, "input": inp, "expect": {"groups": got}}


def groups():
    cases = []
    L = Log("N1")
    a = L.turn()
    L.witness(a, a)
    cases.append(group_case("N1-a-display-witness-joins-nothing", L, [a, gid("N1", 2)]))
    L = Log("N2")
    a, b = L.turn(), L.turn()
    w = L.witness(b, a)
    cases.append(group_case("N2-two-equal-versions-in-one-batch", L, [a, b, w]))
    L = Log("N3")
    a = L.turn()
    b = L.turn()
    w = L.witness(b, a)
    cases.append(group_case("N3-a-late-version-equal-to-the-first", L, [b, w]))
    L = Log("N4")
    pastes = [L.turn("paste") for _ in range(70)]
    imports = [L.turn("import") for _ in range(70)]
    x = L.turn()
    ws = [L.witness(x, y) for y in pastes + imports]
    got = group_case("N4-a-group-past-128-is-cut", L, [x] + ws)
    # The batch's turn, the two earliest pastes and imports, then the
    # earliest others in log order: the other 68 pastes and 55 imports.
    want = pastes + imports[:57] + [x]
    assert got["expect"]["groups"] == [want] and len(want) == 128, "N4: two of each path, then the earliest"
    cases.append(got)
    L = Log("N5")
    old = [L.turn("paste"), L.turn("paste")]
    own = [L.turn() for _ in range(127)]
    ws = [L.witness(t, old[0]) for t in own] + [L.witness(old[1], old[0])]
    got = group_case("N5-own-turns-past-the-cut", L, own + ws)
    assert got["error"] == "copy-group", got
    cases.append(got)
    L = Log("N6")
    a, b = L.turn(), L.turn()
    L.witness(b, a)
    L.erasure(a)
    c = L.turn()
    w = L.witness(c, b)
    cases.append(group_case("N6-an-erased-turn-is-left-out", L, [c, w]))
    L = Log("N7")
    a, b = L.turn(), L.turn()
    L.witness(b, a)
    cases.append(group_case("N7-a-witness-after-the-batch-joins-nothing", L, [b]))
    L = Log("N8")
    a, b = L.turn(), L.turn("paste")
    c, d = L.turn(), L.turn()
    w1, w2 = L.witness(d, b), L.witness(c, a)
    got = group_case("N8-two-groups-in-batch-order", L, [c, d, w1, w2])
    assert got["expect"]["groups"] == [[a, c], [b, d]], got
    cases.append(got)
    L = Log("N9")
    a = L.turn()
    e = L.erasure(a)
    c = L.turn()
    w = L.witness(c, a)
    got = group_case("N9-an-erasure-in-the-batch-keeps-its-turn", L, [e, c, w])
    assert got["expect"]["groups"] == [[a, c]], got
    cases.append(got)
    return cases


def hook_kinds():
    """K cases (section 9.4): each client's hook tool names, an MCP
    server's tools and names of no kind, each with its kind or
    unknown-tool."""
    if list(capture.TOOL_KINDS) != decide.tool_kinds(decide.load("evidence")):
        raise AssertionError("the tool kinds are not the evidence set's enum tool")
    mcp = ["mcp__notes__search", "mcp__a__b__c", "mcp__pneuma__recall", "mcp__pneuma__", "mcp____x", "mcp__notes",
           "mcp_notes__search"]
    none = ["TodoWrite", "Task", "calendar", "web-fetch", "webfetch", ""]
    cases = []
    for n, client in enumerate(capture.CLIENTS, 1):
        names = [name for c, name, _ in capture.HOOK_TOOLS if c == client]
        if client == "other":
            names += list(capture.TOOL_KINDS) + ["WebFetch", "web_search"]
        names += mcp + [x for x in none if x not in names]
        kinds = []
        for name in names:
            try:
                kinds.append(capture.tool_kind(client, name))
            except CaptureError as err:
                kinds.append({"error": err.code})
        cases.append({"name": f"K{n}-{client}", "input": {"client": client, "names": names},
                      "expect": {"kinds": kinds}})
    seen = {k for c in cases for k in c["expect"]["kinds"] if isinstance(k, str)}
    if seen != set(capture.TOOL_KINDS):
        raise AssertionError(f"the hook names reach {sorted(seen)}")
    return cases


def check_removal(cases):
    """Sections 4.7 and 8.7: leaving out any close cause or capture rule
    changes some scripted session's outcome, record or grade."""
    for cause in capture.CLOSE_CAUSES:
        if all(run_script(c["name"], c["input"], without=cause)[0] == c["expect"] for c in cases
               if c["name"][0] == "W"):
            raise AssertionError(f"leaving out {cause} changes no vector")
    for rule in capture.CAPTURE_RULES:
        changed = [c["name"].split("-")[0] for c in cases if c["name"][0] == "W"
                   and run_script(c["name"], c["input"], rule_off=rule)[0] != c["expect"]]
        if not changed:
            raise AssertionError(f"leaving out {rule} changes no vector")
        missing = [n for n in RULE_CASES[rule] if n not in changed]
        if missing:
            raise AssertionError(f"leaving out {rule} leaves {missing} as they are")


# The cases each capture rule's removal must change, one for each path of
# the paste match: a paste after its capture (W25) and a capture after its
# pastes (W26) (sections 8.7, 9.5 and 10).
RULE_CASES = {
    "automated": ["W23"],
    "paste-match": ["W25", "W26"],
    "paste-repeat": ["W26"],
    "card-chain": ["W27"],
    "card-witness": ["W27"],
    "lineage": ["W24", "W28"],
    "taint-read": ["W31"],
    "flag": ["W33"],
    "clear": ["W34"],
    "parent": ["W36"],
    "gap": ["W40", "W41"],
    "capture-off": ["W40"],
}


def build():
    cases = scripts() + refusals() + parts_and_screens() + batches() + groups() + hook_kinds()
    check_removal(cases)
    return {"turns.json": {"about": f"{ABOUT} sections 2-5, 8 and 9", "contract": CONTRACT, "version": "1",
                           "cases": cases}}


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build, errors=capture.ERRORS))
