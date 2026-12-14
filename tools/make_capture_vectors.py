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

from ref import capture, profile, run, screen, state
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
    return ev("tool", session, turn, None, kind=kind, input={"form": "json", "text": inp},
              output={"form": "text", "text": out})


def end(session="s1"):
    return ev("end", session)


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

def scripted(name, events, batches=None):
    """A case's input: its seeds, both clocks and its events. The vault's
    clock gives the genesis, the shipped sets and the setting the first
    three readings and each batch the next; the capture clock one reading
    per written batch."""
    n = batches if batches is not None else len(events)
    return {"vault_seed": seed(name, "vault"), "capture_seed": seed(name, "capture"), "scope": SCOPE,
            "setting_at": at(1, 500),
            "vault_clock": [at(i) for i in range(3 + n)],
            "capture_clock": [at(100 + i, 250) for i in range(n)],
            "events": events}


def run_script(name, inp):
    """Every event's outcome, and each turn's view in the fold."""
    v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], setting(inp["setting_at"]))
    c = capture.Capturer(v, inp["scope"], bytes.fromhex(inp["capture_seed"]), inp["capture_clock"])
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
            steps.append({"outcome": got[0], "records": got[1]})
    st = state.State(SHIPPED)
    for item in v.facts():
        st.apply(item)
    turns = []
    for item in v.items:
        rec = item["record"]
        if rec["kind"] != "turn":
            continue
        view = st.record(item["id"])
        turns.append({"id": item["id"], "path": rec["data"]["path"], "grade": view["grade"],
                      "score": view["score"], "counts": view["counts"],
                      "place": view["place"]["place"], "also": view["place"]["also"],
                      "screen": rec["data"]["screen"]})
    return {"steps": steps, "turns": turns, "head": v.head()["seq"]}, v


def script_case(name, events, batches=None, check=None):
    inp = scripted(name, events, batches)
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


def refusal(name, events):
    inp = scripted(name, events, 2)
    *before, last = events
    v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], setting(inp["setting_at"]))
    c = capture.Capturer(v, inp["scope"], bytes.fromhex(inp["capture_seed"]), inp["capture_clock"])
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
    assert kinds == ["prompt", "turn", "witness", "place-claim", "prompt", "next-prompt"], kinds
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


def captured(label, labels=capture.LABELS):
    return {"key": seed(label, "key")[:32], "hash": "sha256:" + seed(label, "blob"), "turn": seed(label, "turn")[:32],
            "labels": list(labels), "screen": capture.screen_data({"redacted": capture.zero_counts(),
                                                                   "leftovers": capture.zero_counts()})}


def batch_case(name, t):
    records = capture.build_batch(t)
    return {"name": name, "input": {"turn": t},
            "expect": {"records": records, "ids": [profile.seal(r)[0] for r in records]}}


def closed(**more):
    t = {"client": "claude-code", "scope": SCOPE, "session": seed("session", "key")[:32], "at": at(100, 250),
         "head": {"seq": "9", "received_at": at(2)}, "prompt": None, "reply": None, "display": "none",
         "previous": None, "closing": None}
    t.update(more)
    return t


def reply(label, parts=("text",), path="hook-stop"):
    return dict(captured(label), path=path, parts=list(parts))


HELD = "sha256:" + seed("held", "prompt")


def build():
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
    cases.append(refusal("R1-paste", [prompt("t1", "Ask."), ev("paste", text="pasted")]))
    cases.append(refusal("R2-card", [ev("card", text="card")]))
    cases.append(refusal("R3-act", [ev("act", act="copy", record=HELD)]))
    cases.append(refusal("R4-unknown-tool", [tool("t1", "calendar", "{}", "ok")]))
    cases.append(refusal("R5-taint-source", [prompt("t1", "Look it up."), tool("t1", "web-fetch", "{}", "page")]))
    cases.append(refusal("R6-second-stop", [stop("t1", "One."), stop("t1", "Two.")]))
    cases.append(refusal("R7-other-turn", [prompt("t1", "Ask."), stop("t2", "Answer.")]))
    cases.append(refusal("R8-second-display", [display("t1", "One."), display("t1", "Two.")]))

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

    cases.append(batch_case("T1-full", closed(
        prompt={"new": captured("p1"), "origin": "person"}, reply=reply("r1", ("text", "tool-use", "tool-result")),
        display="witness", previous="sha256:" + seed("previous", "turn"),
        closing={"new": captured("p2"), "origin": "person"})))
    cases.append(batch_case("T2-held-and-differs", closed(
        prompt={"held": HELD}, reply=reply("r1"), display={"differs": reply("d1", path="display-hook")},
        closing={"held": "sha256:" + seed("held", "closing")})))
    cases.append(batch_case("T3-prompt-alone", closed(prompt={"new": captured("p1"), "origin": "automated"})))
    cases.append(batch_case("T4-display-reply", closed(reply=reply("d1", path="display-hook"))))
    cases.append(batch_case("T5-nothing", closed()))

    return {"turns.json": {"about": f"{ABOUT} sections 2-5", "contract": CONTRACT, "version": "1",
                           "cases": cases}}


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build, errors=capture.ERRORS))
