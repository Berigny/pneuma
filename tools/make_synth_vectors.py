#!/usr/bin/env python3
"""Generate spikes/vectors/synth/ and crates/pneuma-synth/scenarios/ from
docs/contracts/synth.md.

The contract is the source; tools/ref/synth.py is its reference in Python,
standard library only. The vector files fix the pseudo-word generator, the
texts a scenario writes and the scenario format's refusals. The scenario
three-turns.json is foundation 6.1's spine: its steps are written here, and
every expectation in it is the reference's outcome of that step, never the
Rust under test's. Before anything is written this script asserts the
spine's numbers: A Thin 60 "2/9", B Established 120 "4/9" and C Thin 48
"2/9", each placed at b1 with code "18340530" and B's also-b6 "9927891870";
three capture batches with A's next prompt in A's batch; a second delivery
of every event writing nothing; B's planted tool tokens redacted with zero
leftovers and their terms unknown to the index; the core abstaining
unknown-place and cites 17 refused; A and C rolled off in period 5199 and B
returned; and each plant giving none-verified for B and verified hits for
A and C.

    python3 tools/make_synth_vectors.py           write the files
    python3 tools/make_synth_vectors.py --check   fail if a fresh run differs

Every text is pseudo-words from the generator, a planted synthetic token
from tools/make_capture_vectors.py, or a phrase written for these tests.
There are no checks against CER for this contract.
"""

import hashlib
import sys

import make_codes_walks_vectors as walks
from make_capture_vectors import PROVIDER_KEY, SECRET_ASSIGN
from ref import ROOT, canon, generated, profile, run, synth, x25519
from ref.synth import ScenarioError

ABOUT = "docs/contracts/synth.md"
CONTRACT = "synth"
SCENARIO = "crates/pneuma-synth/scenarios/three-turns.json"
PASTES = "crates/pneuma-synth/scenarios/pastes-and-siblings.json"
ERASE_ONE = "crates/pneuma-synth/scenarios/erase-one.json"
RESTORE = "crates/pneuma-synth/scenarios/restore-after-erase.json"
DECIMAL_MEMBERS = ("seed", "advance", "after", "limit", "output", "size", "head", "score", "unknown", "records",
                   "batches", "length", "median", "cap")

# 2026-12-05T09:00:00Z, in period 5198, which starts at 1,796,428,800 s
# (foundation 6.1).
START = 5198 * profile.PERIOD_SECS + 9 * 3600
PERIOD_MS = str(profile.PERIOD_SECS * 1000)
SCOPE = "5c0be5c0be5c0be5c0be5c0be5c0be00"
CALLER = "ca11e4ca11e4ca11e4ca11e4ca11e400"
READINGS = 64


def at(secs):
    return profile.format_millis((START + secs, 0))


def seed(part):
    return hashlib.sha256(f"pneuma-synth/three-turns/{part}".encode()).hexdigest()


def hexed(b, note):
    return {"utf8_hex": b.hex(), "note": note}


def w(seed_, count):
    return {"words": {"seed": str(seed_), "count": str(count)}}


def codes(place, citations, constraint, adaptation, also):
    """A record's codes by name, by the codes-and-walks reference's walk
    rule."""
    _, got = walks.derive_record(walks.parse_address(place), citations, constraint, adaptation,
                                 tuple(walks.parse_address(a) for a in also))
    return {c["name"]: c["coordinate"] for c in got}


# -- the vector files --------------------------------------------------------

def word_case(name, seed_, count, outputs=0):
    g = synth.Words(seed_)
    raw = [str(g.next()) for _ in range(outputs)]
    text = synth.words(seed_, count)
    expect = {"words": text}
    if outputs:
        expect["outputs"] = raw
    return {"name": name, "input": {"seed": str(seed_), "count": str(count)}, "expect": expect}


def word_error(name, seed_text):
    try:
        synth.words(synth.decimal(seed_text, "seed"), 1)
    except ScenarioError as err:
        return {"name": name, "input": {"seed": seed_text, "count": "1"}, "error": err.code}
    raise AssertionError(name)


def text_case(name, spec):
    return {"name": name, "input": {"text": spec}, "expect": {"bytes": synth.text(spec).hex()}}


def text_error(name, spec):
    try:
        synth.text(spec)
    except ScenarioError as err:
        return {"name": name, "input": {"text": spec}, "error": err.code}
    raise AssertionError(name)


def minimal():
    """The smallest scenario the format takes: its setup and one clock step."""
    return {"format": synth.FORMAT, "name": "minimal", "setup": setup(),
            "steps": [{"step": "clock", "advance": "1"}]}


# An erase step in form: a record id and the person who asks.
ERASE_FORM = {"step": "erase", "record": "sha256:" + "0" * 64, "by": "human:" + "0" * 32}
# A restore step in form: a recovery secret of 32 bytes and the last anchor.
RESTORE_FORM = {"step": "restore", "secret": "0" * 64, "anchor_file": "last"}


def form_case(name, edit):
    s = minimal()
    edit(s)
    try:
        synth.check(s)
    except ScenarioError as err:
        return {"name": name, "input": {"scenario": s}, "error": err.code}
    return {"name": name, "input": {"scenario": s}, "expect": {"steps": str(len(s["steps"]))}}


def build_vectors():
    words = [word_case("W1-seed-1", 1, 8, outputs=4), word_case("W2-largest-seed", (1 << 64) - 1, 8, outputs=4),
             word_case("W3-no-words", 7, 0), word_case("W4-spine-seed", 2002, 12, outputs=2),
             word_error("W5-seed-0", "0"), word_error("W6-seed-2-64", str(1 << 64)),
             word_error("W7-leading-zero", "01")]
    # Every syllable is drawn by W1-W4 together, and no word is all hex.
    seen = set()
    for c in words:
        for word in c.get("expect", {}).get("words", "").split():
            for i in range(0, len(word), 2):
                seen.add(word[i:i + 2])
            check(any(ch not in "0123456789abcdef" for ch in word), f"{word}: all hex")
    check(len(synth.SYLLABLES) == 32 and len(set(synth.SYLLABLES)) == 32, "32 syllables")
    texts = [text_case("X1-ascii", "Plain text."),
             text_case("X2-multilingual", hexed("Grüße, 世界; добрый день".encode(), "written for these tests")),
             text_case("X3-words", w(2002, 3)),
             text_case("X4-joined", ['{"cmd":"', w(2003, 2), '"}']),
             text_case("X5-empty", []),
             text_error("X6-a-number", 7),
             text_error("X7-only-a-note", {"note": "no text"}),
             text_error("X8-unknown-member", {"words": {"seed": "1"}})]
    forms = [form_case("F1-minimal", lambda s: None),
             form_case("F2-bad-format", lambda s: s.update(format="pneuma-scenario/1")),
             form_case("F3-unknown-member", lambda s: s.update(extra="x")),
             form_case("F4-later-step", lambda s: s["steps"].append({"step": "card"})),
             form_case("F5-unknown-step", lambda s: s["steps"].append({"step": "wait"})),
             form_case("F6-leading-zero", lambda s: s["steps"][0].update(advance="01")),
             form_case("F7-bad-plant", lambda s: s.update(plants=[{"plant": "row", "record": "x", "after": "0",
                                                                   "steps": []}])),
             form_case("F8-plant-after-the-end", lambda s: s.update(plants=[{"plant": "blob-byte", "record": "x",
                                                                            "after": "2", "steps": []}])),
             form_case("F9-bad-event", lambda s: s["steps"].append({"step": "capture", "event": {"event": "x"}})),
             form_case("F10-bad-query", lambda s: s["steps"].append({"step": "recall", "query": {"limit": "1"}})),
             form_case("F11-erase", lambda s: s["steps"].extend([{"step": "checkpoint"}, ERASE_FORM])),
             form_case("F12-erase-no-record-id",
                       lambda s: s["steps"].append(dict(ERASE_FORM, record="sha256:" + "A" * 64))),
             form_case("F13-erase-by-a-model",
                       lambda s: s["steps"].append(dict(ERASE_FORM, by="agent:" + "0" * 32))),
             form_case("F14-backup-anchor-restore",
                       lambda s: s["steps"].extend([{"step": "backup"}, {"step": "checkpoint"}, {"step": "anchor"},
                                                    RESTORE_FORM, dict(RESTORE_FORM, anchor_file="none")])),
             form_case("F15-restore-secret-not-32-bytes",
                       lambda s: s["steps"].append(dict(RESTORE_FORM, secret="0" * 62))),
             form_case("F16-restore-anchor-not-known",
                       lambda s: s["steps"].append(dict(RESTORE_FORM, anchor_file="first"))),
             form_case("F17-backup-with-a-member",
                       lambda s: s["steps"].append({"step": "backup", "to": "x"}))]
    check([c.get("error") for c in forms] == [None, "bad-format", "bad-member", "later-step", "bad-step",
                                              "bad-decimal", "bad-plant", "bad-plant", "bad-member", "bad-member",
                                              None, "bad-member", "bad-member", None, "bad-member", "bad-member",
                                              "bad-member"],
          "the form cases' codes")

    def envelope(section, cases):
        return {"about": f"{ABOUT} {section}", "contract": CONTRACT, "version": "1", "cases": cases}

    return {"words.json": envelope("section 2", words), "texts.json": envelope("section 2", texts),
            "forms.json": envelope("section 3", forms), "generated.json": envelope("section 7", build_generated())}


# -- the generated vault (section 7) -----------------------------------------

def g_turn(k, i, t):
    def words_(seed_, count):
        return {"seed": str(seed_), "count": str(count)}
    return {"session": f"s{k}", "turn": f"t{i}", "prompt": words_(*t_prompt(t)), "reply": t.reply, "empty": t.empty,
            "length": str(t.length), "reply_seed": str(t.reply_seed), "display": t.display,
            "tools": [{"kind": generated.TOOL_KINDS[x.kind], "input": words_(x.input_seed, x.input_words),
                       "output": words_(x.output_seed, x.output_words)} for x in t.tools],
            "slot": generated._ms(t.slot), "records": str(t.records), "batch": t.batch, "closed_by_prompt": t.closed_by == "prompt"}


def t_prompt(t):
    return t.prompt_seed, t.prompt_words


def plan_case(name, seed_, records, first=0):
    p = generated.Plan(seed_, records)
    s = generated.shape(p)
    expect = {"records": str(p.records), "batches": str(sum(1 for t in p.turns() if t.batch)),
              "sessions": str(len(p.sessions)), "turns": str(len(p.turns())), "shape": s,
              "problems": generated.problems(s)}
    if first:
        turns = [g_turn(k, i, t) for k, ts in enumerate(p.sessions) for i, t in enumerate(ts)][:first]
        expect.update(setup=p.setup(), first_turns=turns, digest=generated.digest(p),
                      periods=[[str(q), str(c)] for q, c in p.periods])
    return {"name": name, "input": {"seed": str(seed_), "records": str(records)}, "expect": expect}


def plan_error(name, seed_, records):
    try:
        generated.Plan(seed_, records)
    except ScenarioError as err:
        return {"name": name, "input": {"seed": str(seed_), "records": str(records)}, "error": err.code}
    raise AssertionError(name)


def build_generated():
    g = synth.Words(generated.SEED)
    draws = [str(generated.lognormal(g, generated.REPLY_MEDIAN, generated.REPLY_K16, generated.REPLY_CAP))
             for _ in range(8)]
    after = str(g.next())
    pairs = [(0, 300), (1 << 16, 300), (-(1 << 16), 300), (1 << 15, 300), (-(1 << 15), 300), (12345, 1),
             (-1, 300), (13 * (1 << 16) + 65535, 300), (-14 * (1 << 16), 300), (5 * (1 << 16) + 4321, 150_000)]
    cases = [
        {"name": "P1-roots", "input": {}, "expect": {"roots": [str(r) for r in generated.ROOTS]}},
        {"name": "P2-pow2", "input": {"exponents": [[str(e), str(m)] for e, m in pairs]},
         "expect": {"values": [str(generated.pow2(e, m)) for e, m in pairs]}},
        {"name": "P3-lognormal", "input": {"seed": str(generated.SEED), "median": str(generated.REPLY_MEDIAN),
                                           "k16": str(generated.REPLY_K16), "cap": str(generated.REPLY_CAP),
                                           "count": "8"},
         "expect": {"values": draws, "next": after}},
        {"name": "P4-prefix-empty", "input": {"seed": "7", "length": "0"}, "expect": {"text": ""}},
        {"name": "P5-prefix-cut", "input": {"seed": "7", "length": "30"},
         "expect": {"text": generated.prefix(7, 30).decode()}},
        plan_case("P6-plan-2000", generated.SEED, generated.CHECK_RECORDS, first=12),
        plan_case("P7-plan-50000", generated.SEED, generated.RECORDS),
        plan_error("P8-seed-0", 0, generated.CHECK_RECORDS),
        plan_error("P9-no-records", generated.SEED, 0),
        {"name": "P10-bounds", "input": {},
         "expect": {"bounds": [{"name": n, "statistic": a, "share_of": b or "", "low": str(lo), "high": str(hi)}
                               for n, a, b, lo, hi in generated.BOUNDS]}},
    ]
    # Section 7.5: the 50,000-record plan from seed 193 keeps the stated
    # shape; the 2,000-record plan is a prefix of it.
    check(cases[6]["expect"]["problems"] == [], "the 50,000-record plan keeps the stated shape")
    small, large = generated.Plan(generated.SEED, generated.CHECK_RECORDS), generated.Plan(generated.SEED,
                                                                                           generated.RECORDS)
    def fields(t):
        return {k: v for k, v in vars(t).items() if k != "tools"}, [vars(x) for x in t.tools]
    check(all(fields(a) == fields(b) for a, b in zip(small.turns()[:-1], large.turns())),
          "the 2,000-record plan is a prefix of the 50,000-record plan")
    check(small.records >= generated.CHECK_RECORDS and large.records >= generated.RECORDS, "the plans' records")
    return cases


# -- the spine ---------------------------------------------------------------

def setup():
    return {"name": "three-turns", "client": "claude-code", "scope": SCOPE, "caller": CALLER,
            "vault_seed": seed("vault"), "capture_seed": seed("capture"), "signer_seed": seed("signer"),
            "recovery": "07" * 32, "setting_at": at(1),
            # The genesis, the shipped sets and the setting take the first
            # three readings, and each batch the next (capture.md,
            # "Conformance").
            "vault_clock": [at(60 * i) for i in range(READINGS)],
            "capture_clock": [at(60 * (3 + i) - 30) for i in range(3)],
            # The caller's clock: recall's period and the use facts' time.
            "clock": at(1800)}


def ev(event, turn, text=None, **more):
    out = {"event": event, "session": "s1"}
    if turn is not None:
        out["turn"] = turn
    if text is not None:
        out["text"] = text
    out.update(more)
    return out


def events():
    """Foundation 6.1's turns: A, B with a shell tool whose input and output
    each carry a planted token, and C, closed by the session's end; each
    reply's display copy equals it."""
    tool = ev("tool", "t2", kind="shell",
              input={"form": "json", "text": ['{"cmd":"', w(2003, 3), '","env":"', hexed(SECRET_ASSIGN, "secret-assign"),
                                              '"}']},
              output={"form": "text", "text": [w(2004, 4), hexed(b"\n" + PROVIDER_KEY + b"\n", "provider-key")]})
    out = []
    for n, turn in ((1, "t1"), (2, "t2"), (3, "t3")):
        out.append(ev("prompt", turn, w(1000 * n + 1, 6)))
        if n == 2:
            out.append(tool)
        out.append(ev("stop", turn, w(1000 * n + 2, 12)))
        out.append(ev("display", turn, w(1000 * n + 2, 12)))
    out.append({"event": "end", "session": "s1"})
    return out


def capture(e):
    return {"step": "capture", "event": e}


def recall(text, **more):
    q = {"text": text}
    q.update(more)
    return {"step": "recall", "query": q}


def reply_words(n):
    return set(synth.words(1000 * n + 2, 12).split())


def only_in(n):
    """The first word of turn n's reply in no other turn's reply or tool."""
    others = set()
    for m in (1, 2, 3):
        if m != n:
            others |= reply_words(m)
    if n != 2:
        others |= set(synth.words(2003, 3).split()) | set(synth.words(2004, 4).split())
    for word in synth.words(1000 * n + 2, 12).split():
        if word not in others:
            return word
    raise AssertionError(f"turn {n} has no word of its own")


def unknown_word():
    known = reply_words(1) | reply_words(2) | reply_words(3)
    for word in synth.words(9001, 8).split():
        if word not in known:
            return word
    raise AssertionError("no unknown word")


AFTER_SETUP = 25  # the steps before the plants branch: through the first expect


def main_steps(a, b, c):
    first = [capture(e) for e in events()]
    secrets = hexed(b"SecretValue123 " + PROVIDER_KEY[3:], "the planted tokens' secret terms")
    steps = first + [capture(e) for e in events()] + [
        {"step": "idle"}, {"step": "idle"},
        {"step": "expect"},
        recall(b),
        recall(unknown_word()),
        recall(b, place="b0"),
        recall(b, includes="b0"),
        recall(b, cites="17"),
        recall(a), recall(c),
        recall(secrets),
        {"step": "export"},
        {"step": "verify", "of": "export"},
        {"step": "verify", "of": "vault"},
        {"step": "clock", "advance": PERIOD_MS},
        recall(a), recall(c), recall(b),
        {"step": "expect"},
    ]
    check(steps[AFTER_SETUP - 1] == {"step": "expect"}, "the plants branch after the first expect")
    return steps


def fill(scenario, steps, outcomes):
    out = []
    for s, o in zip(steps, outcomes):
        out.append(dict(s, expect=o))
    return out


def spine():
    a, b, c = only_in(1), only_in(2), only_in(3)
    steps = main_steps(a, b, c)
    s = {"format": synth.FORMAT, "name": "three-turns",
         "about": "docs/foundation.md section 6.1; docs/contracts/synth.md", "setup": setup(), "steps": steps}
    got = synth.outcomes(s, codes)
    s["steps"] = fill(s, steps, got)
    turns = [o["turn"]["record"] for o in got[:11] if o.get("turn")]
    check(len(turns) == 3, "three turns written")
    ta, tb, tc = turns
    s["names"] = {"a": ta, "b": tb, "c": tc}
    check_spine(s, got, ta, tb, tc)
    plant_steps = [recall(b), recall(a), recall(c), {"step": "verify", "of": "vault"}]
    s["plants"] = []
    for plant in synth.PLANTS:
        branch = synth.outcomes(s, codes, steps=(steps[:AFTER_SETUP], plant_steps), fails=(tb,), plant=(plant, tb))
        s["plants"].append({"plant": plant, "record": tb, "after": str(AFTER_SETUP),
                            "steps": fill(s, plant_steps, branch)})
        check(branch[0]["abstain"] == "none-verified" and branch[0]["checked"] == [tb], f"{plant}: B")
        check([h["record"] for h in branch[1]["hits"]] == [ta], f"{plant}: A")
        check([h["record"] for h in branch[2]["hits"]] == [tc], f"{plant}: C")
        named = {f["record"] for f in branch[3]["findings"] if f["finding"] in ("log-invalid", "blob-altered")
                 and "record" in f}
        check(named == {tb}, f"{plant}: the finding names B only")
    synth.check(s)
    return s


def check_spine(s, got, ta, tb, tc):
    expect = got[AFTER_SETUP - 1]
    rows = {r["record"]: r for r in expect["records"]}
    want = {ta: ("thin", "60", "2/9", {"place": "18340530"}, []),
            tb: ("established", "120", "4/9", {"place": "18340530", "also-b6": "9927891870"}, ["b6"]),
            tc: ("thin", "48", "2/9", {"place": "18340530"}, [])}
    for rid, (grade, score, product, codes_, also) in want.items():
        r = rows[rid]
        check((r["grade"], r["score"], r["product"], r["codes"], r["place"], r["also"]) ==
              (grade, score, product, codes_, "b1", also), f"{rid}: {r}")
    check(got[-1]["records"] == expect["records"], "the grades as of the last seq")
    # Three batches, A's next prompt in A's.
    new = [o for o in got[:11] if o["outcome"] == "new"]
    check(len(new) == 3, "three capture batches")
    # The second delivery writes nothing and returns the first receipts.
    again = [o for o in got[11:22] if o["outcome"] != "none"]
    check([o["outcome"] for o in again] == ["already"] * 3, "a second delivery")
    check([o["records"] for o in again] == [o["records"] for o in new], "the first receipts")
    # B's tokens redacted, with no leftovers.
    screen = rows[tb]["screen"]
    check(screen["redacted"]["secret-assign"] == "1" and screen["redacted"]["provider-key"] == "1", "redacted")
    check(all(n == "0" for n in screen["leftovers"].values()), "no leftovers")
    by_step = {i: o for i, o in enumerate(got)}
    steps = s["steps"]

    def answer(i):
        return by_step[i]

    first = AFTER_SETUP
    check([h["record"] for h in answer(first)["hits"]] == [tb], "B's word returns B")
    check(answer(first + 1)["abstain"] == "unknown-terms", "an unknown word abstains")
    check(answer(first + 2)["abstain"] == "unknown-place" and answer(first + 2)["checked"] == [], "the core")
    check(answer(first + 3)["abstain"] == "unknown-place", "the core, as includes")
    check(answer(first + 4) == {"refused": ["cites-above-16"]}, "cites 17")
    check(answer(first + 7)["abstain"] == "unknown-terms" and answer(first + 7)["unknown"] == "2", "the tokens")
    late = len(got) - 4
    for i, rid in ((late, ta), (late + 1, tc)):
        check(answer(i)["hits"] == [] and "rolled-off" in answer(i)["why_not"], f"{rid} rolled off")
    check([h["record"] for h in answer(late + 2)["hits"]] == [tb], "B in 5199")
    check(steps[late - 1]["step"] == "clock" and answer(late - 1)["period"] == "5199", "the clock in 5199")


# -- pastes and siblings ------------------------------------------------------

def paste_seed(part):
    return hashlib.sha256(f"pneuma-synth/pastes-and-siblings/{part}".encode()).hexdigest()


PASTED = w(5001, 10)


def pastes_setup():
    s = setup()
    s.update(name="pastes-and-siblings", vault_seed=paste_seed("vault"), capture_seed=paste_seed("capture"),
             signer_seed=paste_seed("signer"), person="human:" + paste_seed("person")[:32],
             capture_clock=[at(60 * (3 + i) - 30) for i in range(24)])
    return s


def paste(pid, text):
    return {"step": "paste", "session": "s1", "id": pid, "text": text}


def pasted_word():
    """A word of the pasted text that no other text of the scenario holds."""
    others = set()
    for seed_, count in ((5011, 6), (5012, 12), (5013, 12), (5014, 12), (5015, 12), (5021, 6), (5031, 6),
                         (5032, 12), (5033, 12)):
        others |= set(synth.words(seed_, count).split())
    for word in synth.words(5001, 10).split():
        if word not in others:
            return word
    raise AssertionError("the pasted text has no word of its own")


def pastes_steps():
    word = pasted_word()
    return [
        paste("x1", PASTED),
        paste("x2", PASTED),
        recall(word),
        capture(ev("prompt", "t1", w(5011, 6))),
        capture(ev("stop", "t1", w(5012, 12))),
        capture(ev("display", "t1", w(5012, 12))),
        capture(ev("stop", "t1", w(5013, 12))),
        capture(ev("display", "t1", w(5014, 12))),
        capture(ev("prompt", "t2", w(5021, 6))),
        capture(ev("stop", "t2", PASTED)),
        capture(ev("display", "t2", PASTED)),
        capture(ev("prompt", "t3", w(5031, 6))),
        capture(ev("stop", "t1", w(5015, 12))),
        capture(ev("stop", "t3", w(5032, 12))),
        capture({"event": "end", "session": "s1"}),
        capture(ev("stop", "t3", w(5033, 12))),
        recall(word),
        {"step": "idle"},
        {"step": "expect"},
    ]


def pastes():
    steps = pastes_steps()
    s = {"format": synth.FORMAT, "name": "pastes-and-siblings",
         "about": "docs/foundation.md section 6.2; docs/contracts/synth.md section 6.2", "setup": pastes_setup(),
         "steps": steps}
    r = synth.Run(s, codes)
    got = [r.step(x) for x in steps]
    check(got == synth.outcomes(s, codes), "a run is its outcomes")
    s["steps"] = fill(s, steps, got)
    s["names"] = check_pastes(got, {i["id"]: i["record"] for i in r.v.items})
    synth.check(s)
    return s


def check_pastes(got, by_id):
    """The scenario's claims (foundation 6.2): repeated stops and a rewind
    as siblings, a late stop, an unmatched paste kept out of recall, then
    matched by the hook path, a second paste as adaptation and a display
    copy that differs. Gives the records' names."""
    def records(i, kind):
        return [rid for rid in got[i]["records"] if by_id[rid]["kind"] == kind]

    def inline(rid):
        return by_id[rid]["content"]["inline"]

    [x1], [x2] = records(0, "turn"), records(1, "turn")
    check(by_id[x1]["actor"]["kind"] == "human" and by_id[x1]["data"]["path"] == "paste", "a paste by the person")
    check(got[0]["turn"]["grade"] == "collapsed", "a paste is saved Collapsed")
    [w] = records(1, "witness")
    check(inline(w) == {"copy": x1}, "the second paste joins the first")
    check([by_id[g]["subject"]["key"] for g in records(1, "grade")] == [x1], "the first paste's lineage event")
    check(got[2]["hits"] == [] and "unmatched-paste" in got[2]["why_not"], "an unmatched paste is kept out")
    t1a, t1b, d = records(8, "turn")
    check([by_id[r]["data"]["path"] for r in (t1a, t1b, d)] == ["hook-stop", "hook-stop", "display-hook"],
          "two stops and a display copy")
    check(by_id[t1a]["data"]["turn"] == by_id[t1b]["data"]["turn"] and
          by_id[t1a]["data"]["prompt"] == by_id[t1b]["data"]["prompt"], "the stops are siblings")
    [ch] = records(8, "check")
    check(inline(ch) == {"check": "display-differs", "record": [d]} and by_id[ch]["subject"]["key"] == t1b,
          "the copy that differs")
    [t2] = records(11, "turn")
    check({"copy": x2} in [inline(r) for r in records(11, "witness")], "the hook capture matches the paste")
    check([by_id[g]["subject"]["key"] for g in records(11, "grade")] == [x2], "the matched paste's lineage event")
    [t1c] = records(12, "turn")
    check(by_id[t1c]["data"]["turn"] == by_id[t1a]["data"]["turn"] and by_id[t1c]["data"]["flags"] == [],
          "a rewind is a sibling, not flagged")
    [t3a] = records(14, "turn")
    [t3b] = records(15, "turn")
    check(by_id[t3b]["data"]["turn"] == by_id[t3a]["data"]["turn"] and by_id[t3b]["data"]["flags"] == ["late"],
          "a late stop is a sibling flagged late")
    check([h["record"] for h in got[16]["hits"]] == [t2] and "unmatched-paste" not in got[16]["why_not"],
          "the paste matched, the capture recalled")
    rows = {row["record"]: row for row in got[-1]["records"]}
    check(rows[x1]["counts"]["adaptation"] == "1" and rows[x1]["counts"]["constraint"] == "1",
          "the second paste is adaptation, never a witness")
    return {"x1": x1, "x2": x2, "t1a": t1a, "t1b": t1b, "d": d, "t1c": t1c, "t2": t2, "t3a": t3a, "t3b": t3b}


# -- erase-one ---------------------------------------------------------------

def erase_seed(part):
    return hashlib.sha256(f"pneuma-synth/erase-one/{part}".encode()).hexdigest()


# The canary: the reply of t1, which the person also pastes.
CANARY = w(6001, 12)
ERASE_AFTER = 12  # the erase step's index: after the checkpoint and the export made before


def erase_setup():
    s = setup()
    s.update(name="erase-one", vault_seed=erase_seed("vault"), capture_seed=erase_seed("capture"),
             signer_seed=erase_seed("signer"), person="human:" + erase_seed("person")[:32],
             capture_clock=[at(60 * (3 + i) - 30) for i in range(8)])
    return s


def canary_word():
    """A word of the canary that no other text of the scenario holds."""
    others = set()
    for seed_, count in ((6011, 6), (6021, 6), (6022, 12)):
        others |= set(synth.words(seed_, count).split())
    for word in synth.words(6001, 12).split():
        if word not in others:
            return word
    raise AssertionError("the canary has no word of its own")


def erase_steps(person, t1):
    """Foundation 6.2's erase-one: the person's paste of the canary; turn t1,
    whose reply is the canary, matching the paste by the hook path; turn t2,
    whose prompt closes t1, then the session's end; an idle pass; a recall
    that returns t1, whose use fact names it; a checkpoint and an export
    made before; the person's erasure of t1; the same recall; an idle pass;
    an export made after, verified, and the vault verified; and expect."""
    word = canary_word()
    steps = [
        paste("x1", CANARY),
        capture(ev("prompt", "t1", w(6011, 6))),
        capture(ev("stop", "t1", CANARY)),
        capture(ev("display", "t1", CANARY)),
        capture(ev("prompt", "t2", w(6021, 6))),
        capture(ev("stop", "t2", w(6022, 12))),
        capture(ev("display", "t2", w(6022, 12))),
        capture({"event": "end", "session": "s1"}),
        {"step": "idle"},
        recall(word),
        {"step": "checkpoint"},
        {"step": "export"},
    ]
    check(len(steps) == ERASE_AFTER, "the erase step follows the export made before")
    if t1 is None:
        return steps
    return steps + [
        {"step": "erase", "record": t1, "by": person},
        recall(word),
        {"step": "idle"},
        {"step": "export"},
        {"step": "verify", "of": "export"},
        {"step": "verify", "of": "vault"},
        {"step": "expect"},
    ]


def erase_one():
    setup_ = erase_setup()
    s = {"format": synth.FORMAT, "name": "erase-one",
         "about": "docs/foundation.md section 6.2; docs/contracts/synth.md section 6.3", "setup": setup_,
         "steps": erase_steps(setup_["person"], None)}
    before = synth.outcomes(s, codes)
    # t2's prompt closes t1, whose batch is the fifth step's.
    t1 = before[4]["turn"]["record"]
    steps = erase_steps(setup_["person"], t1)
    s["steps"] = steps
    r = synth.Run(s, codes)
    got = [r.step(x) for x in steps]
    check(got == synth.outcomes(s, codes), "a run is its outcomes")
    check(got[:ERASE_AFTER] == before, "the steps before the erasure are as without it")
    s["steps"] = fill(s, steps, got)
    s["names"] = check_erase_one(got, {i["id"]: i["record"] for i in r.v.items}, t1)
    synth.check(s)
    return s


def check_erase_one(got, by_id, t1):
    """The scenario's claims (foundation 6.2): the erasure of a cited record
    with a paste copy, the copy named in the result, the listed traces, the
    verifier's `erased` and replay that still agrees. Gives the records'
    names."""
    [x1] = got[0]["records"][:1]
    check(by_id[x1]["data"]["path"] == "paste" and by_id[x1]["actor"]["kind"] == "human", "the person's paste")
    check(by_id[t1]["data"]["path"] == "hook-stop", "t1 is the hook's capture")
    joined = [r for r, rec in by_id.items() if rec["kind"] == "witness"
              and {rec["subject"]["key"], rec["content"]["inline"]["copy"]} == {t1, x1}]
    check(len(joined) == 1, "the hook capture matches the paste")
    check([h["record"] for h in got[9]["hits"]] == [t1], "recall returns t1 before the erasure")
    check(_names_id(by_id[got[9]["use"]], t1), "the use fact names t1")
    erased = got[ERASE_AFTER]
    check(erased["record"] == t1 and erased["copies"] == [x1], "the paste is the one copy named")
    check(erased["generation"] == "2", "the key file's next generation")
    check(set(erased["remains"]) == {"checkpoints", "copies", "entry", "events", "exports", "object"},
          f"the listed traces: {erased['remains']}")
    check(erased["removed"] == ["blob", "data-key", "idem-rows", "index-rows", "similarity"], "removed")
    check(by_id[erased["tombstone"]]["kind"] == "erasure", "the tombstone is logged")
    after = got[ERASE_AFTER + 1]
    check(t1 not in [h["record"] for h in after["hits"]], "recall never returns the erased record")
    for v in got[-3:-1]:
        check(v["passed"] and v["findings"] == [] and v["erased"] == [t1], "the verifier lists t1 as erased")
    rows = {row["record"]: row for row in got[-1]["records"]}
    check(t1 in rows, "the erased record keeps its grade")
    t2 = got[7]["turn"]["record"]
    check(by_id[t2]["data"]["previous"] == [t1], "t2 names t1 as its previous turn")
    return {"x1": x1, "t1": t1, "t2": t2}


# -- restore-after-erase -----------------------------------------------------

def restore_seed(part):
    return hashlib.sha256(f"pneuma-synth/restore-after-erase/{part}".encode()).hexdigest()


# The recovery secret, made up for this scenario: the setup's recovery key
# is its public key, and each restore step carries it.
RESTORE_SECRET = restore_seed("secret")
# The canary: t1's reply.
RESTORE_CANARY = w(7001, 12)
BACKUP_AT = 10  # the backup step's index, after the checkpoint
RESTORE_ERASE = BACKUP_AT + 3  # after a minute and a recall the backup lacks


def restore_setup():
    s = setup()
    s.update(name="restore-after-erase", vault_seed=restore_seed("vault"), capture_seed=restore_seed("capture"),
             signer_seed=restore_seed("signer"), person="human:" + restore_seed("person")[:32],
             recovery=x25519.public_key(bytes.fromhex(RESTORE_SECRET)).hex(),
             capture_clock=[at(60 * (3 + i) - 30) for i in range(8)])
    return s


def restore_word():
    """A word of the canary that no other text of the scenario holds."""
    others = set()
    for seed_, count in ((7011, 6), (7021, 6), (7022, 12)):
        others |= set(synth.words(seed_, count).split())
    for word in synth.words(7001, 12).split():
        if word not in others:
            return word
    raise AssertionError("the canary has no word of its own")


def restore_steps(person, t1):
    """E08-T07's restore-after-erase: turn t1, whose reply is the canary;
    turn t2, whose prompt closes t1, then the session's end; an idle pass;
    a recall that returns t1; a checkpoint and a backup of the vault
    folder; a minute later the same recall, whose use fact the backup
    lacks; the person's erasure of t1; a checkpoint and the anchor file
    over it; the backup restored and opened with that anchor file, which
    re-applies the erasure; the same recall; the vault verified; then the
    same backup restored again and opened with no anchor file, which
    cannot be checked; the same recall; and the vault verified."""
    word = restore_word()
    steps = [
        capture(ev("prompt", "t1", w(7011, 6))),
        capture(ev("stop", "t1", RESTORE_CANARY)),
        capture(ev("display", "t1", RESTORE_CANARY)),
        capture(ev("prompt", "t2", w(7021, 6))),
        capture(ev("stop", "t2", w(7022, 12))),
        capture(ev("display", "t2", w(7022, 12))),
        capture({"event": "end", "session": "s1"}),
        {"step": "idle"},
        recall(word),
        {"step": "checkpoint"},
        {"step": "backup"},
        {"step": "clock", "advance": "60000"},
        recall(word),
    ]
    check(len(steps) == RESTORE_ERASE, "the erase step follows the backup")
    if t1 is None:
        return steps
    restore = {"step": "restore", "secret": RESTORE_SECRET}
    return steps + [
        {"step": "erase", "record": t1, "by": person},
        {"step": "checkpoint"},
        {"step": "anchor"},
        dict(restore, anchor_file="last"),
        recall(word),
        {"step": "verify", "of": "vault"},
        dict(restore, anchor_file="none"),
        recall(word),
        {"step": "verify", "of": "vault"},
    ]


def restore_after_erase():
    setup_ = restore_setup()
    s = {"format": synth.FORMAT, "name": "restore-after-erase",
         "about": "docs/contracts/vault.md section 17; docs/contracts/synth.md section 6.4", "setup": setup_,
         "steps": restore_steps(setup_["person"], None)}
    before = synth.outcomes(s, codes)
    # t2's prompt closes t1, whose batch is the fourth step's.
    t1 = before[3]["turn"]["record"]
    steps = restore_steps(setup_["person"], t1)
    s["steps"] = steps
    got = synth.outcomes(s, codes)
    check(got[:RESTORE_ERASE] == before, "the steps before the erasure are as without it")
    s["steps"] = fill(s, steps, got)
    s["names"] = check_restore(got, t1)
    synth.check(s)
    return s


def check_restore(got, t1):
    """The scenario's claims (E08-T07): the anchor file lists the
    tombstone; opened with it, the restored vault re-applies the erasure
    once, from the tombstone alone, and recall and the verifier never see
    t1; opened with none, it reads, says it cannot be checked, and t1 is
    back. Gives the records' names."""
    hits = lambda o: [h["record"] for h in o["hits"]]  # noqa: E731
    check(hits(got[8]) == [t1] and hits(got[RESTORE_ERASE - 1]) == [t1], "recall returns t1 before the erasure")
    backup = got[BACKUP_AT]
    check(backup["generation"] == "1", "the backup is at generation 1")
    erased = got[RESTORE_ERASE]
    check(erased["record"] == t1 and erased["generation"] == "2", "t1 erased at generation 2")
    tombstone = erased["tombstone"]
    anchor = got[RESTORE_ERASE + 2]
    check([t["id"] for t in anchor["tombstones"]] == [tombstone], "the anchor file lists the tombstone")
    with_ = got[RESTORE_ERASE + 3]
    check(with_["check"] == "behind" and len(with_["reapplied"]) == 1, "the restored log is behind the file")
    r = with_["reapplied"][0]
    check(r["tombstone"] == tombstone and r["record"] == t1 and r["anchored"] == anchor["tombstones"][0]["seq"],
          "the erasure re-applied from the file's tombstone")
    check(int(r["seq"]) == int(backup["head"]) + 1 and with_["head"] == str(int(backup["head"]) + 2),
          "the tombstone and its event are the first batch after the backup's head")
    check(int(r["anchored"]) > int(r["seq"]), "the tombstone lies at another seq than in the anchored log")
    check(with_["generation"] == "2", "one change of generation")
    check(t1 not in hits(got[RESTORE_ERASE + 4]), "recall never returns t1 after the re-application")
    v = got[RESTORE_ERASE + 5]
    check(v["passed"] and v["findings"] == [] and v["erased"] == [t1], "the verifier lists t1 as erased")
    without = got[RESTORE_ERASE + 6]
    check(without == {"check": "unchecked", "why": "no-anchor", "reapplied": [], "head": backup["head"],
                      "generation": "1"}, "with no anchor file the restore cannot be checked")
    check(hits(got[RESTORE_ERASE + 7]) == [t1], "with no anchor file t1 is back")
    v = got[RESTORE_ERASE + 8]
    check(v["passed"] and v["erased"] == [], "nothing is erased in the backup")
    return {"t1": t1, "tombstone": tombstone, "event": r["event"]}


def _names_id(rec, rid):
    return rid in canon.dumps(rec)


def check(ok, what):
    if not ok:
        raise AssertionError(what)


BUILT = {}


def build():
    if not BUILT:
        BUILT["vectors"] = build_vectors()
        BUILT["spine"] = spine()
        BUILT["pastes"] = pastes()
        BUILT["erase-one"] = erase_one()
        BUILT["restore-after-erase"] = restore_after_erase()
    return BUILT["vectors"]


def main(argv):
    status = run.main(argv, CONTRACT, build, errors=synth.ERRORS, decimal_members=DECIMAL_MEMBERS,
                      script="make_synth_vectors.py")
    if status != 0:
        return status
    for name, key in ((SCENARIO, "spine"), (PASTES, "pastes"), (ERASE_ONE, "erase-one"),
                      (RESTORE, "restore-after-erase")):
        text = canon.dumps(BUILT[key])
        path = ROOT / name
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"{CONTRACT}: {name} differs from a fresh run\n")
                return 1
            sys.stderr.write(f"{CONTRACT}: {name} matches a fresh run\n")
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        sys.stderr.write(f"{CONTRACT}: wrote {name}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
