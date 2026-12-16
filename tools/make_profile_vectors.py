#!/usr/bin/env python3
"""Generate spikes/vectors/profile/ from docs/contracts/profile.md.

The contract is the source; tools/ref/profile.py is its reference in
Python, standard library only, and schemas/pneuma/<kind>@1.json hold the
kinds' tables. Before anything is written this script asserts every
profile rule: each kind's record is accepted and seals to the bytes and id
it states; every rule of ProfileRule::ALL is the only code of some refused
case, and leaving it out lets that case through; every two rules that one
object can break together are broken together in some case; the four
negative cases (a boolean count, a JSON-number seq, a field of the wrong
type and an empty value) give their codes; "10" stays a string; a change
to any one field changes the id; an event derived twice is the same object
and a capture delivered twice is two; every event's at is the deterministic
at of its read and its prevs; and the idempotency key's layout, with and
without a client event id, for a prompt, and for two stops with different
bytes.

    python3 tools/make_profile_vectors.py           write the files
    python3 tools/make_profile_vectors.py --check   fail if a fresh run differs
    python3 tools/make_profile_vectors.py --cer DIR also build CER's
        `evidence` command at the pinned commit (under target/cer) and
        assert that it gives every object's id as Python does, verifies
        every object (refused ones included, since the profile check runs
        after CER's), and hashes each schema file as Python does

Every synthetic value here is made up: keys and ids are hashes of labels.
"""

import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from ref import ROOT, canon, profile, reason, run
from ref.cases import cells

ABOUT = "docs/contracts/profile.md section {}"
PIN_RE = re.compile(r'evidence-core = \{ git = "[^"]+", rev = "([0-9a-f]{40})" \}')


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def envelope(section, cases):
    return {"about": ABOUT.format(section), "contract": "profile", "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# Synthetic values


def h(label):
    """A made-up sha256 id or hash."""
    return "sha256:" + hashlib.sha256(("pneuma-synthetic:" + label).encode()).hexdigest()


def k(label):
    """A made-up 128-bit key."""
    return hashlib.sha256(("pneuma-synthetic-key:" + label).encode()).hexdigest()[:32]


TABLE = profile.schemas()
READ_AT = "2026-12-07T09:15:00.123456Z"
READ = profile.parse_at(READ_AT)
CLOCK_AT = "2026-12-07T09:15:02.250Z"
PERIOD = str(profile.period_of(READ))
SVC = {"kind": "service", "id": profile.SERVICE}
HUM = {"kind": "human", "id": "human:" + k("person")}
AGT = {"kind": "agent", "id": "agent:" + k("session-1"), "on_behalf_of": "human:" + k("person")}
PATTERNS = ("bearer", "jwt", "private-key", "provider-key", "secret-assign", "url-userinfo")
SET_EVIDENCE = "pneuma-rules-evidence/0"
SET_DECAY = "pneuma-rules-decay/0"
DECAY = reason.parse_toml((ROOT / "rules" / "decay.toml").read_text(encoding="utf-8"))
DECAY_HASH = reason.digest(DECAY)


def screen(**redacted):
    return {"version": "1", "redacted": {p: redacted.get(p.replace("-", "_"), "0") for p in PATTERNS},
            "leftovers": {p: "0" for p in PATTERNS}}


def stamp(read="41", read_at=READ, rules=(), conclusions=(), model=()):
    return {"read": read, "period": str(profile.period_of(read_at)),
            "rules": sorted(({"set": s, "hash": x} for s, x in rules), key=profile._order_key),
            "engine": [profile.ENGINE] if rules else [],
            "conclusions": sorted(conclusions, key=profile._order_key), "model": list(model)}


def record(kind, stype, key, actor, content, data, at=CLOCK_AT, prev=()):
    return {"kind": kind, "subject": {"type": stype, "key": key}, "actor": dict(actor), "at": at,
            "prev": list(prev), "content": content, "data": data}


def derived(kind, stype, key, inline, data, read_at=READ, prev_ats=(), prev=()):
    return record(kind, stype, key, SVC, {"inline": inline}, data,
                  at=profile.deterministic_at(read_at, prev_ats), prev=prev)


def sid(rec):
    return profile.seal(rec, TABLE)[0]


EVIDENCE_RULES = ((SET_EVIDENCE, h("rule set evidence")),)
PROMPT = record("prompt", "self", k("prompt-1"), SVC, {"hash": h("blob prompt-1")},
                {"client": "claude-code", "scope": k("scope-1"), "session": k("session-1"), "turn": k("turn-1"),
                 "origin": "person", "labels": ["client", "turn-id"], "screen": screen(bearer="1"), "flags": []})
PROMPT_ID = sid(PROMPT)
TURN = record("turn", "self", k("turn-1"), SVC, {"hash": h("blob turn-1")},
              {"client": "claude-code", "scope": k("scope-1"), "session": k("session-1"), "turn": k("turn-1"),
               "path": "hook-stop", "prompt": [PROMPT_ID], "previous": [], "labels": ["client"],
               "screen": screen(), "flags": []})
TURN_ID = sid(TURN)
NOTE = record("note", "self", k("note-1"), AGT, {"hash": h("blob note-1")},
              {"client": "claude-code", "scope": k("scope-1"), "screen": screen()})
NOTE_ID = sid(NOTE)
GRADE_STAMP = stamp(rules=((SET_DECAY, DECAY_HASH),) + EVIDENCE_RULES,
                    conclusions=[{"set": SET_EVIDENCE, "atom": ["truth_item", TURN_ID, "witness"],
                                  "rules": ["display-witness"], "overturns": []}])
GRADE = derived("grade", "record", TURN_ID,
                {"event": "written", "counts": {"adaptation": "1", "intact": "1", "linked": "0", "constraint": "1"},
                 "product": "1/4", "counted": "thin", "capped": "thin", "grade": "thin", "ticks": "0"},
                GRADE_STAMP)
V1, V2 = sorted([h("version 1"), h("version 2")])
PAIR = ",".join(sorted([TURN_ID, NOTE_ID]))
RULES_REC = record("rules", "set", SET_DECAY, SVC, {"inline": reason.normalise(DECAY)},
                   {"read": "41", "period": PERIOD, "set": SET_DECAY, "hash": DECAY_HASH,
                    "engine": profile.ENGINE}, at=profile.deterministic_at(READ))

EXAMPLES = {
    "setting": record("setting", "scope", k("scope-1"), SVC,
                      {"inline": {"client": "claude-code", "applies-to": "project", "capture": "on",
                                  "session": []}}, {}),
    "prompt": PROMPT,
    "turn": TURN,
    "next-prompt": record("next-prompt", "record", TURN_ID, SVC, {"inline": {"prompt": h("prompt 2")}}, {}),
    "witness": derived("witness", "record", TURN_ID, {"copy": h("display copy 1")}, stamp()),
    "check": derived("check", "record", TURN_ID, {"check": "quote-match", "record": [h("cited 1")]},
                     stamp(rules=EVIDENCE_RULES)),
    "use": record("use", "session", k("session-1"), SVC,
                  {"inline": {"client": "claude-code", "call": "recall",
                              "hits": sorted([TURN_ID, NOTE_ID]), "inferred": []}}, {}),
    "act": record("act", "record", TURN_ID, HUM, {"inline": {"act": "copy", "with": []}}, {}),
    "place-claim": record("place-claim", "record", TURN_ID, AGT,
                          {"inline": {"address": ["b1"], "also": ["b2-s1", "b6"]}}, {}),
    "retraction": record("retraction", "record", h("place claim 1"), HUM, {"inline": {}}, {}),
    "note": NOTE,
    "decision": record("decision", "self", k("decision-1"), AGT, {"hash": h("blob decision-1")},
                       {"client": "codex-cli", "scope": k("scope-1"), "screen": screen()}),
    "supersession": record("supersession", "self", k("supersession-1"), AGT, {"hash": h("blob supersession-1")},
                           {"client": "claude-code", "scope": k("scope-1"), "screen": screen(),
                            "target": h("decision old")}),
    "contradiction": record("contradiction", "record", h("decision old"), AGT, {"inline": {"note": NOTE_ID}}, {}),
    "grade": GRADE,
    "link": derived("link", "pair", PAIR, {"state": "proposed", "because": ["shared-use"]},
                    stamp(rules=((("pneuma-rules-links/0", h("rule set links")),)))),
    "fold": derived("fold", "record", V1, {"versions": [V1, V2], "carried": V2}, stamp()),
    "taint": record("taint", "session", k("session-1"), SVC, {"inline": {"source": "web-fetch", "record": []}}, {}),
    "rules": RULES_REC,
    "idle-run": derived("idle-run", "run", k("run-1"),
                        {"event": "started", "reason": [], "written": "0", "left": "0"}, stamp()),
    "erasure": record("erasure", "record", h("erased turn"), HUM,
                      {"inline": {"generation": "2",
                                  "remains": ["attestations", "checkpoints", "copies", "entry", "events", "exports",
                                              "idem-key", "object"],
                                  "removed": ["blob", "data-key", "idem-rows", "index-rows", "similarity"],
                                  "copies": [], "kept": []}}, {}),
    "error": derived("error", "record", TURN_ID, {"error": "limit", "names": ["max_candidates"], "stage": ["2"]},
                     stamp(rules=EVIDENCE_RULES)),
    "session": record("session", "session", k("session-2"), SVC,
                      {"inline": {"client": "claude-code", "how": "forked", "parent": [k("session-1")],
                                  "why-not": [], "gaps": "visible"}}, {}),
    "erasure-reapplied": record("erasure-reapplied", "record", h("erasure tombstone"), SVC,
                                {"inline": {"seq": "31", "size": "40"}}, {}),
    "not-captured": record("not-captured", "session", k("session-2"), SVC,
                           {"inline": {"client": "claude-code", "cause": "hook-lost", "after": [k("turn-1")],
                                       "before": k("turn-3")}}, {}),
}


# ---------------------------------------------------------------------------
# objects.json


def lane_of_record(rec):
    return profile.lane_of(profile.to_object(rec, TABLE))


def object_case(name, rec, **extra):
    obj = profile.to_object(rec, TABLE)
    found = profile.check(obj, TABLE)
    require(not found, f"{name}: a valid record has problems {found}")
    rid, text = profile.sealed(obj)
    require(json.loads(text)["id"] == rid and profile.object_id(json.loads(text)) == rid, f"{name}: id")
    expect = {"canonical": text, "id": rid, "lane": profile.lane_of(obj)}
    expect.update(extra)
    return {"name": name, "input": {"record": rec}, "expect": expect}


def walk_data(value, where, out):
    """Every scalar of a value with its path, to assert that profile data
    holds only strings."""
    if isinstance(value, dict):
        for key, item in value.items():
            walk_data(item, f"{where}/{key}", out)
    elif isinstance(value, list):
        for i, item in enumerate(value):
            walk_data(item, f"{where}/{i}", out)
    else:
        out.append((where, value))


def changed(rec, path, value):
    """A copy of rec with the member at path (a tuple of keys) set."""
    out = json.loads(json.dumps(rec))
    cur = out
    for part in path[:-1]:
        cur = cur[part]
    cur[path[-1]] = value
    return out


def build_objects():
    cases = []
    require(list(EXAMPLES) == list(profile.KINDS), "one example per kind, in KINDS order")
    ids = {}
    for kind, rec in EXAMPLES.items():
        spec = TABLE[kind].value
        case = object_case(f"O1-{kind}", rec)
        cases.append(case)
        ids[kind] = case["expect"]["id"]
        require(case["expect"]["lane"] == f"assert:pneuma/{kind}", f"{kind}: one lane per kind")
        obj = profile.to_object(rec, TABLE)
        require(obj["schema"]["hash"] == canon.sha256_hex((profile.SCHEMAS / f"{kind}@1.json").read_bytes()),
                f"{kind}: schema.hash is the hash of its file")
        require(rec["subject"]["type"] in spec["subject"] and rec["actor"]["kind"] in spec["actors"],
                f"{kind}: subject and actor")
        # Profile data holds strings only; the rule set's inline is the
        # reason contract's normalised value, which holds small integers.
        scalars = []
        walk_data(rec["data"], "data", scalars)
        if kind != "rules" and "inline" in rec["content"]:
            walk_data(rec["content"]["inline"], "inline", scalars)
        require(all(isinstance(v, str) and v and canon.PRINTABLE.fullmatch(v) for _, v in scalars),
                f"{kind}: profile data is non-empty printable ASCII strings")
        if spec["at"] == "derived":
            prev_ats = []
            require(rec["at"] == profile.deterministic_at(READ, prev_ats), f"{kind}: deterministic at")
            require(rec["data"]["period"] == PERIOD, f"{kind}: the period of the read seq")
        if spec["content"] == "blob":
            require("inline" not in obj["content"], f"{kind}: a blob kind carries its hash only")
    require(len(set(ids.values())) == len(ids), "every kind's example has its own id")

    # O2: zero and empty are values.
    zero = changed(changed(changed(GRADE, ("content", "inline", "counts"),
                                   {"adaptation": "0", "intact": "0", "linked": "0", "constraint": "0"}),
                           ("content", "inline", "product"), "0/1"), ("content", "inline", "grade"), "collapsed")
    zero = changed(changed(zero, ("content", "inline", "counted"), "collapsed"),
                   ("content", "inline", "capped"), "collapsed")
    cases.append(object_case("O2-grade-zero", zero))
    empty_use = changed(EXAMPLES["use"], ("content", "inline", "hits"), [])
    cases.append(object_case("O2-use-empty", empty_use))
    empty_stamp = changed(EXAMPLES["grade"], ("data",), stamp())
    cases.append(object_case("O2-stamp-empty", empty_stamp))
    require(len({c["expect"]["id"] for c in cases[-3:]}) == 3, "O2: each its own id")

    # O3: a full run stamp.
    full = stamp(rules=((SET_DECAY, DECAY_HASH), (SET_EVIDENCE, h("rule set evidence")),
                        ("pneuma-rules-standing/0", h("rule set standing"))),
                 conclusions=[{"set": SET_EVIDENCE, "atom": ["truth_item", TURN_ID, "witness"],
                               "rules": ["display-witness"], "overturns": []},
                              {"set": "pneuma-rules-standing/0", "atom": ["standing", TURN_ID, "thin"],
                               "rules": ["by-count", "thin-cap"], "overturns": ["disputed-hold"]}],
                 model=["test-model/1"])
    cases.append(object_case("O3-full-stamp", changed(GRADE, ("data",), full)))

    # O4: a grade that replaces one: its prev and the at its prev forces.
    later = profile.parse_at("2026-12-07T09:20:00.000Z")
    g2 = derived("grade", "record", TURN_ID, dict(GRADE["content"]["inline"], event="promoted", grade="established",
                                                  counted="established", capped="established", ticks="1"),
                 stamp(read="57", read_at=later, rules=((SET_DECAY, DECAY_HASH),) + EVIDENCE_RULES),
                 read_at=later, prev_ats=[profile.parse_at(GRADE["at"])], prev=[ids["grade"]])
    cases.append(object_case("O4-grade-replaces", g2))
    # A prev dated after the read time moves the at up to it.
    early = profile.parse_at("2026-12-07T09:14:00.000Z")
    g3 = derived("grade", "record", TURN_ID, dict(GRADE["content"]["inline"], event="fade-tick", ticks="1"),
                 stamp(read="40", read_at=early, rules=((SET_DECAY, DECAY_HASH),)),
                 read_at=early, prev_ats=[profile.parse_at(GRADE["at"])], prev=[ids["grade"]])
    require(g3["at"] == GRADE["at"], "O4: a later prev's at wins")
    cases.append(object_case("O4-prev-later", g3))

    # O5: "10" stays a string, in the record and in its canonical bytes.
    ten = changed(GRADE, ("content", "inline", "counts", "constraint"), "10")
    case = object_case("O5-ten", ten)
    require('"constraint":"10"' in case["expect"]["canonical"], "O5: the canonical bytes hold the string")
    cases.append(case)

    # O6: a change to any one field changes the id.
    base = object_case("O6-base", TURN)
    seen = {base["expect"]["id"]}
    cases.append(base)
    variants = [
        ("subject", ("subject", "key"), k("turn-2")),
        ("actor", ("actor",), dict(HUM)),
        ("at", ("at",), "2026-12-07T09:15:02.251Z"),
        ("content", ("content", "hash"), h("blob turn-1 resealed")),
        ("path", ("data", "path"), "display-hook"),
        ("client", ("data", "client"), "desktop"),
        ("prompt", ("data", "prompt"), []),
        ("redacted", ("data", "screen", "redacted", "jwt"), "1"),
        ("flags", ("data", "flags"), ["late"]),
    ]
    for label, path, value in variants:
        case = object_case(f"O6-{label}", changed(TURN, path, value))
        require(case["expect"]["id"] not in seen, f"O6-{label}: the id changes")
        seen.add(case["expect"]["id"])
        cases.append(case)

    # O7: the rule-set record of rules/decay.toml.
    case = object_case("O7-decay", RULES_REC, hash=DECAY_HASH)
    obj = json.loads(case["expect"]["canonical"])
    require(obj["content"]["hash"] == DECAY_HASH == canon.digest(reason.normalise(DECAY)),
            "O7: content.hash is the rule set's hash")
    cases.append(case)

    # O8: a capture delivered twice is two records; O9: an event derived
    # twice is one.
    again = changed(changed(TURN, ("subject", "key"), k("turn-1 second delivery")),
                    ("content", "hash"), h("blob turn-1 second salt"))
    first, second = object_case("O8-first", TURN), object_case("O8-second", again)
    require(first["expect"]["id"] != second["expect"]["id"], "O8: two deliveries, two ids")
    cases += [first, second]
    rerun = derived("grade", "record", TURN_ID, dict(GRADE["content"]["inline"]), json.loads(json.dumps(GRADE_STAMP)))
    a, b = object_case("O9-first", GRADE), object_case("O9-second", rerun)
    require(a["expect"] == b["expect"], "O9: a re-run gives the same bytes")
    other_read = derived("grade", "record", TURN_ID, dict(GRADE["content"]["inline"]),
                         stamp(read="42", read_at=profile.parse_at("2026-12-07T09:15:01.000Z"),
                               rules=((SET_DECAY, DECAY_HASH),) + EVIDENCE_RULES,
                               conclusions=GRADE_STAMP["conclusions"]),
                         read_at=profile.parse_at("2026-12-07T09:15:01.000Z"))
    c = object_case("O9-later-read", other_read)
    require(c["expect"]["id"] != a["expect"]["id"], "O9: another read seq, another id")
    cases += [a, b, c]

    # O10: the kinds and names table.
    kinds = []
    for kind in profile.KINDS:
        s = TABLE[kind]
        kinds.append({"kind": kind, "schema_ref": s.ref, "schema_hash": s.hash, "lane": f"assert:pneuma/{kind}",
                      "subject": s.value["subject"], "actors": s.value["actors"], "content": s.value["content"],
                      "at": s.value["at"], "prev": s.value["prev"]})
    cases.append({"name": "O10-kinds", "input": {"schemas": "schemas/pneuma"},
                  "expect": {"profile": profile.PROFILE, "system": profile.SYSTEM, "service": profile.SERVICE,
                             "kinds": kinds, "formats": list(profile.FORMATS), "labels": list(profile.LABELS)}})
    require(len(kinds) == 25, "25 kinds")
    require(len(set(profile.FORMATS + profile.LABELS + (profile.PROFILE,))) == 8, "format ids and labels differ")
    return envelope(4, cases)


# ---------------------------------------------------------------------------
# bad.json


def mutate(rec, fn):
    """The sealed text of rec's object after fn changes it in place, with
    content.hash recomputed when it has inline content, so CER accepts it."""
    obj = profile.to_object(rec, TABLE)
    fn(obj)
    if "inline" in obj["content"] and obj["content"].get("media_type") == profile.JSON_MEDIA:
        obj["content"]["hash"] = canon.digest(obj["content"]["inline"])
    return obj


def put(*path_value):
    *path, value = path_value

    def fn(obj):
        cur = obj
        for part in path[:-1]:
            cur = cur[part]
        cur[path[-1]] = value
    return fn


def drop(*path):
    def fn(obj):
        cur = obj
        for part in path[:-1]:
            cur = cur[part]
        del cur[path[-1]]
    return fn


def both(*fns):
    def fn(obj):
        for f in fns:
            f(obj)
    return fn


E = "ext"
P0 = profile.PROFILE
INL = ("content", "inline")


def rehash_rules(obj):
    """Set a rule-set record's profile hash to its inline set's digest, as
    mutate sets content.hash, so the hashes still agree."""
    obj[E][P0]["hash"] = canon.digest(obj["content"]["inline"])


def bad_specs():
    """(name, record, change, [(code, where)]) for every refused case."""
    data = "/ext/pneuma~10"
    inl = "/content/inline"
    other_schema = TABLE["setting"].hash
    long_name = "a" * 65
    return [
        ("B1-not-assert", TURN, put("op", "create"), [("not-assert", "/op")]),
        ("B2-unknown-kind", TURN, put("schema", "ref", "pneuma/memo@1"), [("unknown-kind", "/schema/ref")]),
        ("B2-version", TURN, put("schema", "ref", "pneuma/turn@2"), [("unknown-kind", "/schema/ref")]),
        ("B2-other-profile", TURN, put("schema", "ref", "other/turn@1"), [("unknown-kind", "/schema/ref")]),
        ("B3-schema-hash", TURN, put("schema", "hash", other_schema), [("schema-hash", "/schema/hash")]),
        ("B4-subject-system", TURN, put("subject", "system", "evidence-store"),
         [("subject-system", "/subject/system")]),
        ("B5-subject-type", TURN, both(put("subject", "type", "record"), put("subject", "key", h("x"))),
         [("subject-type", "/subject/type")]),
        ("B5-unknown-type", TURN, put("subject", "type", "chat"), [("subject-type", "/subject/type")]),
        ("B6-subject-key", TURN, put("subject", "key", k("t").upper()), [("subject-key", "/subject/key")]),
        ("B6-short-key", TURN, put("subject", "key", k("t")[:31]), [("subject-key", "/subject/key")]),
        ("B6-pair-order", EXAMPLES["link"], put("subject", "key", ",".join(sorted([TURN_ID, NOTE_ID], reverse=True))),
         [("subject-key", "/subject/key")]),
        ("B6-pair-same", EXAMPLES["link"], put("subject", "key", TURN_ID + "," + TURN_ID),
         [("subject-key", "/subject/key")]),
        ("B7-actor-kind", TURN, put("actor", dict(AGT)), [("actor-kind", "/actor/kind")]),
        # Design 5: the project setting is "never recorded as human".
        ("B7-setting-human", EXAMPLES["setting"], put("actor", dict(HUM)), [("actor-kind", "/actor/kind")]),
        # Design 6: withdrawing and restoring are the person's acts alone.
        ("B7-withdraw-by-agent", EXAMPLES["act"], both(put("content", "inline", "act", "withdraw"), put("actor", dict(AGT))),
         [("actor-kind", "/actor/kind")]),
        ("B8-actor-id", TURN, put("actor", "id", "service:other-writer"), [("actor-id", "/actor/id")]),
        ("B8-human-id", EXAMPLES["act"], put("actor", "id", "human:" + k("p")[:31]), [("actor-id", "/actor/id")]),
        ("B9-on-behalf-of", EXAMPLES["act"], put("actor", "on_behalf_of", "human:" + k("other")),
         [("on-behalf-of", "/actor/on_behalf_of")]),
        ("B9-agent-sponsor", NOTE, put("actor", "on_behalf_of", profile.SERVICE),
         [("on-behalf-of", "/actor/on_behalf_of")]),
        ("B10-at-form", TURN, put("at", "2026-12-07T09:15:02Z"), [("at-form", "/at")]),
        ("B10-six-digits", TURN, put("at", "2026-12-07T09:15:02.250000Z"), [("at-form", "/at")]),
        ("B11-prev-not-allowed", TURN, put("prev", [h("earlier turn")]), [("prev-not-allowed", "/prev")]),
        ("B12-content-form", TURN, put("content", {"media_type": "application/json", "hash": "",
                                                   "inline": {"words": "1"}}), [("content-form", "/content")]),
        ("B12-uri", TURN, put("content", "uri", "blob:1"), [("content-form", "/content")]),
        ("B12-blob-for-data", EXAMPLES["act"], put("content", {"media_type": profile.BLOB_MEDIA, "hash": h("b")}),
         [("content-form", "/content")]),
        # JSON media with no inline content: only the inline clause refuses it.
        ("B12-no-inline", EXAMPLES["act"], drop(*INL), [("content-form", "/content")]),
        ("B13-ext-keys", TURN, put(E, "capture/0", {}), [("ext-keys", "/ext")]),
        ("B13-no-ext", EXAMPLES["act"], drop(E), [("ext-keys", "/ext")]),
        ("B13-other-version", EXAMPLES["act"], put(E, {"pneuma/1": {}}), [("ext-keys", "/ext")]),
        ("B14-missing-field", TURN, drop(E, P0, "path"), [("missing-field", f"{data}/path")]),
        ("B14-missing-inline", EXAMPLES["act"], drop(*INL, "with"), [("missing-field", f"{inl}/with")]),
        ("B15-unknown-field", TURN, put(E, P0, "words", "1"), [("unknown-field", data)]),
        ("B15-nested", TURN, put(E, P0, "screen", "redacted", "email", "0"),
         [("unknown-field", f"{data}/screen/redacted")]),
        ("B16-number-seq", GRADE, put(E, P0, "read", 41), [("json-number", f"{data}/read")]),
        ("B16-number-count", GRADE, put(*INL, "counts", "constraint", 10), [("json-number", f"{inl}/counts/constraint")]),
        ("B17-boolean-count", GRADE, put(*INL, "counts", "adaptation", True), [("json-boolean", f"{inl}/counts/adaptation")]),
        ("B18-wrong-type", EXAMPLES["act"], put(*INL, "with", TURN_ID), [("wrong-type", f"{inl}/with")]),
        ("B18-null", TURN, put(E, P0, "client", None), [("wrong-type", f"{data}/client")]),
        ("B18-list-for-object", GRADE, put(*INL, "counts", ["1", "1", "0", "1"]), [("wrong-type", f"{inl}/counts")]),
        ("B18-inline-list", EXAMPLES["act"], put(*INL, ["copy"]), [("wrong-type", inl)]),
        ("B19-empty-value", TURN, put(E, P0, "client", ""), [("empty-value", f"{data}/client")]),
        ("B19-empty-item", EXAMPLES["use"], put(*INL, "hits", [""]), [("empty-value", f"{inl}/hits/0")]),
        ("B20-leading-zero", GRADE, put(*INL, "ticks", "07"), [("bad-decimal", f"{inl}/ticks")]),
        ("B20-sign", GRADE, put(*INL, "ticks", "-1"), [("bad-decimal", f"{inl}/ticks")]),
        ("B20-plus", GRADE, put(*INL, "ticks", "+1"), [("bad-decimal", f"{inl}/ticks")]),
        ("B20-fraction", GRADE, put(*INL, "ticks", "1.0"), [("bad-decimal", f"{inl}/ticks")]),
        ("B20-space", GRADE, put(*INL, "ticks", " 1"), [("bad-decimal", f"{inl}/ticks")]),
        ("B20-too-big", GRADE, put(E, P0, "read", str(2 ** 53)), [("bad-decimal", f"{data}/read")]),
        # More digits than Python reads at all: refused before any reading.
        ("B20-long", GRADE, put(*INL, "ticks", "1" * 5000), [("bad-decimal", f"{inl}/ticks")]),
        ("B21-bad-token", TURN, put(E, P0, "path", "stop"), [("bad-token", f"{data}/path")]),
        ("B21-case", TURN, put(E, P0, "client", "Claude-Code"), [("bad-token", f"{data}/client")]),
        ("B22-bad-format", TURN, put(E, P0, "prompt", [PROMPT_ID.upper().replace("SHA256", "sha256")]),
         [("bad-format", f"{data}/prompt/0")]),
        ("B22-address", EXAMPLES["place-claim"], put(*INL, "address", ["b27"]), [("bad-format", f"{inl}/address/0")]),
        ("B22-fraction-terms", GRADE, put(*INL, "product", "2/4"), [("bad-format", f"{inl}/product")]),
        ("B22-fraction-zero", GRADE, put(*INL, "product", "1/0"), [("bad-format", f"{inl}/product")]),
        ("B22-long-fraction", GRADE, put(*INL, "product", "1/" + "1" * 5000), [("bad-format", f"{inl}/product")]),
        ("B22-long-name", EXAMPLES["error"], put(*INL, "names", [long_name]), [("bad-format", f"{inl}/names/0")]),
        ("B22-key", TURN, put(E, P0, "scope", k("s")[:30]), [("bad-format", f"{data}/scope")]),
        ("B23-list-size", TURN, put(E, P0, "prompt", sorted([PROMPT_ID, h("prompt 0")])),
         [("list-size", f"{data}/prompt")]),
        ("B23-min", EXAMPLES["link"], put(*INL, "because", []), [("list-size", f"{inl}/because")]),
        ("B23-fold-one", EXAMPLES["fold"], put(*INL, "versions", [V1]), [("list-size", f"{inl}/versions")]),
        ("B24-list-order", EXAMPLES["use"], put(*INL, "hits", sorted([TURN_ID, NOTE_ID], reverse=True)),
         [("list-order", f"{inl}/hits")]),
        ("B24-repeat", EXAMPLES["use"], put(*INL, "hits", [TURN_ID, TURN_ID]), [("list-order", f"{inl}/hits")]),
        ("B24-prev", GRADE, put("prev", sorted([h("grade a"), h("grade b")], reverse=True)),
         [("list-order", "/prev")]),
        ("B25-rules-mismatch", RULES_REC, put(E, P0, "hash", h("another set")), [("rules-mismatch", data)]),
        ("B25-set", RULES_REC, both(put(E, P0, "set", "pneuma-rules-other/0"),
                                    put("subject", "key", "pneuma-rules-other/0")), [("rules-mismatch", data)]),
        ("B25-subject", RULES_REC, put("subject", "key", "pneuma-rules-other/0"), [("rules-mismatch", data)]),
        # The stored set names another engine; both hashes are its own, so
        # only the engine disagrees.
        ("B25-engine", RULES_REC, both(put(*INL, "engine", "pneuma-reason/1"), rehash_rules),
         [("rules-mismatch", data)]),
        ("B26-several", TURN, both(put("op", "update"), put("at", "2026-12-07T09:15:02.25Z"),
                                   put(E, P0, "client", ""), put(E, P0, "words", "1"),
                                   put(E, P0, "labels", ["turn-id", "client"]), drop(E, P0, "flags")),
         [("not-assert", "/op"), ("at-form", "/at"), ("missing-field", f"{data}/flags"),
          ("unknown-field", data), ("empty-value", f"{data}/client"),
          ("list-order", f"{data}/labels")]),
        # prev's order is list-order's whatever the kind's prev form, so a
        # turn's prev out of order breaks both rules.
        ("B26-prev-turn", TURN, put("prev", sorted([h("earlier turn a"), h("earlier turn b")], reverse=True)),
         [("prev-not-allowed", "/prev"), ("list-order", "/prev")]),
        # The next four break every two rules that one object can break
        # together (build_bad checks that), so a condition that came to wait
        # on another rule's verdict would drop a report these cases hold. A
        # turn breaks all but unknown-kind and rules-mismatch: its subject
        # type is the profile's but not a turn's, with a key out of that
        # type's form, and its actor kind likewise; one set holds every
        # problem an item can have, besides its size and order.
        ("B26-turn-all", TURN, both(
            put("op", "update"), put("schema", "hash", other_schema), put("subject", "system", "evidence-store"),
            put("subject", "type", "record"),
            put("actor", {"kind": "agent", "id": "agent:" + k("a")[:31], "on_behalf_of": profile.SERVICE}),
            put("at", "2026-12-07T09:15:02.25Z"), put("prev", sorted([h("prev a"), h("prev b")], reverse=True)),
            put("content", "uri", "blob:1"), put(E, "capture/0", {}), drop(E, P0, "flags"),
            put(E, P0, "words", "1"), put(E, P0, "session", 5), put(E, P0, "turn", True),
            put(E, P0, "prompt", PROMPT_ID), put(E, P0, "client", ""), put(E, P0, "screen", "version", "07"),
            put(E, P0, "path", "stop"), put(E, P0, "scope", k("s").upper()),
            put(E, P0, "labels", ["turn-id", "token", "", 1, False, None, "actor"])),
         [("not-assert", "/op"), ("schema-hash", "/schema/hash"), ("subject-system", "/subject/system"),
          ("subject-type", "/subject/type"), ("subject-key", "/subject/key"), ("actor-kind", "/actor/kind"),
          ("actor-id", "/actor/id"), ("on-behalf-of", "/actor/on_behalf_of"), ("at-form", "/at"),
          ("prev-not-allowed", "/prev"), ("content-form", "/content"), ("ext-keys", "/ext"),
          ("missing-field", f"{data}/flags"), ("unknown-field", data), ("json-number", f"{data}/labels/3"),
          ("json-number", f"{data}/session"), ("json-boolean", f"{data}/labels/4"),
          ("json-boolean", f"{data}/turn"), ("wrong-type", f"{data}/labels/5"), ("wrong-type", f"{data}/prompt"),
          ("empty-value", f"{data}/client"), ("empty-value", f"{data}/labels/2"),
          ("bad-decimal", f"{data}/screen/version"), ("bad-token", f"{data}/labels/1"),
          ("bad-token", f"{data}/path"), ("bad-format", f"{data}/scope"), ("list-size", f"{data}/labels"),
          ("list-order", f"{data}/labels"), ("list-order", "/prev")]),
        # Two rule-set records break rules-mismatch beside every other rule
        # but unknown-kind and list-size: the kind's data holds no list.
        ("B26-rules-all", RULES_REC, both(
            put("op", "update"), put("schema", "hash", other_schema), put("subject", "system", "evidence-store"),
            put("subject", "type", "self"),
            put("actor", {"kind": "human", "id": "human:" + k("p")[:31], "on_behalf_of": HUM["id"]}),
            put("at", "2026-12-07T09:15:02.25Z"), put("prev", sorted([h("prev a"), h("prev b")], reverse=True)),
            put("content", "uri", "blob:1"), put(E, "capture/0", {}), drop(E, P0, "hash"),
            put(E, P0, "words", "1"), put(E, P0, "read", 41), put(E, P0, "period", True),
            put(E, P0, "set", None), put(E, P0, "engine", "")),
         [("not-assert", "/op"), ("schema-hash", "/schema/hash"), ("subject-system", "/subject/system"),
          ("subject-type", "/subject/type"), ("subject-key", "/subject/key"), ("actor-kind", "/actor/kind"),
          ("actor-id", "/actor/id"), ("on-behalf-of", "/actor/on_behalf_of"), ("at-form", "/at"),
          ("prev-not-allowed", "/prev"), ("content-form", "/content"), ("ext-keys", "/ext"),
          ("missing-field", f"{data}/hash"), ("unknown-field", data), ("json-number", f"{data}/read"),
          ("json-boolean", f"{data}/period"), ("wrong-type", f"{data}/set"), ("empty-value", f"{data}/engine"),
          ("list-order", "/prev"), ("rules-mismatch", data)]),
        ("B26-rules-forms", RULES_REC, both(put(E, P0, "read", "07"), put(E, P0, "set", "rules-decay/0"),
                                            put(E, P0, "engine", "pneuma-reason/1")),
         [("bad-decimal", f"{data}/read"), ("bad-token", f"{data}/engine"), ("bad-format", f"{data}/set"),
          ("rules-mismatch", data)]),
        # With no kind the check ends after the four rules that need none;
        # the agent, which a turn may not have, is never looked at.
        ("B26-no-kind", TURN, both(put("op", "update"), put("schema", "ref", "pneuma/memo@1"),
                                   put("subject", "system", "evidence-store"), put("actor", dict(AGT)),
                                   put("at", "2026-12-07T09:15:02.25Z"), put(E, "capture/0", {})),
         [("not-assert", "/op"), ("unknown-kind", "/schema/ref"), ("subject-system", "/subject/system"),
          ("at-form", "/at"), ("ext-keys", "/ext")]),
        # One number twice in a set, as 100 and 1e2: each is json-number, and
        # their canonical bytes are one, so the set repeats an item. The
        # text keeps 1e2 (RAW_TEXT).
        ("B26-equal-numbers", TURN, put(E, P0, "labels", [100, 100]),
         [("json-number", f"{data}/labels/0"), ("json-number", f"{data}/labels/1"),
          ("list-order", f"{data}/labels")]),
    ]


# A case's JSON text where json.dumps cannot write it: the number 1e2.
RAW_TEXT = {"B26-equal-numbers": ('"labels":[100,100]', '"labels":[100,1e2]')}


def raw_text(name, text):
    """The case's JSON text, with RAW_TEXT's one change made."""
    if name not in RAW_TEXT:
        return text
    old, new = RAW_TEXT[name]
    require(text.count(old) == 1, f"{name}: {old} once in the text")
    return text.replace(old, new)


# Every two rules one object can break together, but those where one is
# unknown-kind and the other needs a kind (the check ends without one), and
# list-size with rules-mismatch, since the rule-set kind's data holds no
# list and its inline value no table.
EARLY = ("not-assert", "subject-system", "at-form", "ext-keys")


def apart(a, b):
    """Whether no object can break rules a and b together."""
    pair = {a, b}
    if "unknown-kind" in pair:
        return not pair - {"unknown-kind"} <= set(EARLY)
    return pair == {"list-size", "rules-mismatch"}


def build_bad():
    cases = []
    named = {}
    for name, rec, fn, want in bad_specs():
        text = raw_text(name, json.dumps(mutate(rec, fn), separators=(",", ":")))
        require(canon.PRINTABLE.fullmatch(text), f"{name}: printable")
        # The reference checks the text the vector holds.
        obj = json.loads(text)
        found = profile.check(obj, TABLE)
        require(found == want, f"{name}: problems {found}, not {want}")
        require(found == sorted(found, key=lambda p: (profile.RULES.index(p[0]), p[1].encode())), f"{name}: order")
        # The seam skips the rule's condition. Where a case breaks two
        # rules, this fails if either's condition waits on the other's
        # verdict, and the pair check below has every two rules that can
        # meet in one object meet in some case.
        for rule in profile.RULES:
            require(profile.check(obj, TABLE, without=rule) == [p for p in found if p[0] != rule],
                    f"{name}: leaving out {rule} drops only its reports")
        named[name] = obj
        cases.append({"name": name, "input": {"object": text},
                      "expect": {"problems": [{"error": c, "where": w} for c, w in found]}})
    together = {frozenset(p["error"] for p in c["expect"]["problems"]) for c in cases}
    for i, a in enumerate(profile.RULES):
        for b in profile.RULES[i + 1:]:
            met = any({a, b} <= codes for codes in together)
            require(met != apart(a, b), f"{a} and {b}: {'no case breaks both' if not met else 'met, but apart'}")
    require(not any(isinstance(t, dict) and "list" in t for t in TABLE["rules"].value["ext"].values())
            and TABLE["rules"].value["inline"] is None, "the rule-set kind's tables hold no list")
    # Every rule is the only code of some case, so leaving it out lets that
    # case through.
    for n, rule in enumerate(profile.RULES, 1):
        alone = [c["name"] for c in cases if [p["error"] for p in c["expect"]["problems"]] == [rule]]
        require(alone, f"rule {rule} is the only code of no case")
        require(any(name.startswith(f"B{n}-") for name in alone), f"B{n} is rule {rule}")
        obj = named[alone[0]]
        require(profile.check(obj, TABLE, without=rule) == [], f"without {rule}, {alone[0]} passes")
    # The four negative cases.
    for name, code in (("B17-boolean-count", "json-boolean"), ("B16-number-seq", "json-number"),
                       ("B18-wrong-type", "wrong-type"), ("B19-empty-value", "empty-value")):
        require([p["error"] for c in cases if c["name"] == name for p in c["expect"]["problems"]] == [code], name)
    return envelope(5, cases), named


# ---------------------------------------------------------------------------
# at.json, periods.json, lanes.json


def build_at():
    specs = [
        ("A1-no-prev", "2026-12-07T09:15:00.123Z", []),
        ("A2-later-prev", "2026-12-07T09:15:00.123Z", ["2026-12-07T09:16:00.000Z"]),
        ("A3-round-up", "2026-12-07T09:15:00.123Z", ["2026-12-07T09:15:00.1231Z"]),
        ("A4-truncate-read", "2026-12-07T09:15:00.123999999Z", []),
        ("A5-several", "2026-12-07T09:15:00.000Z",
         ["2026-12-07T09:14:00.000Z", "2026-12-07T09:15:00.5001Z", "2026-12-07T09:15:00.2Z"]),
        ("A6-carry-second", "2026-12-07T09:15:00.000Z", ["2026-12-07T09:15:59.9995Z"]),
        ("A7-carry-day", "2026-12-07T09:15:00.000Z", ["2026-12-07T23:59:59.9999Z"]),
        ("A8-carry-year", "2026-12-31T23:59:59.000Z", ["2026-12-31T23:59:59.999000001Z"]),
        ("A9-earlier-prev", "2026-12-07T09:15:00.123Z", ["2026-12-07T09:15:00.122999Z"]),
        ("A10-whole-second", "2026-12-07T09:15:00Z", []),
        ("A11-equal-prev", "2026-12-07T09:15:00.120Z", ["2026-12-07T09:15:00.123Z"]),
    ]
    cases = []
    for name, read, prevs in specs:
        r = profile.parse_at(read)
        ps = [profile.parse_at(p) for p in prevs]
        at = profile.deterministic_at(r, ps)
        t = profile.parse_at(at)
        require(profile.at_ok(at), f"{name}: three digits")
        require(t >= profile.truncate_millis(r) and all(t >= p for p in ps), f"{name}: never before a prev")
        require(t[1] % profile.MILLI == 0, f"{name}: whole milliseconds")
        cases.append({"name": name, "input": {"read": read, "prevs": prevs}, "expect": {"at": at}})
    want = {"A3-round-up": "2026-12-07T09:15:00.124Z", "A6-carry-second": "2026-12-07T09:16:00.000Z",
            "A7-carry-day": "2026-12-08T00:00:00.000Z", "A8-carry-year": "2027-01-01T00:00:00.000Z",
            "A4-truncate-read": "2026-12-07T09:15:00.123Z", "A9-earlier-prev": "2026-12-07T09:15:00.123Z"}
    for c in cases:
        if c["name"] in want:
            require(c["expect"]["at"] == want[c["name"]], f"{c['name']}: {c['expect']['at']}")
    return envelope(6, cases)


def build_periods():
    specs = [
        ("D1-zero", "1970-01-01T00:00:00.000Z"),
        ("D2-last-of-first", "1970-01-04T23:59:59.999Z"),
        ("D3-first-of-second", "1970-01-05T00:00:00.000Z"),
        ("D4-minus-one", "1969-12-31T23:59:59.000Z"),
        ("D5-minus-period", "1969-12-28T00:00:00.000Z"),
        ("D6-minus-period-one", "1969-12-27T23:59:59.000Z"),
        ("D7-day-end", "1970-01-01T23:59:59.999999999Z"),
        ("D8-day-start", "1970-01-02T00:00:00Z"),
        ("D9-minus-day", "1969-12-31T00:00:00.000Z"),
        ("D10-minus-day-one", "1969-12-30T23:59:59.000Z"),
        ("D11-year-zero", "0000-01-01T00:00:00.000Z"),
        ("D12-year-max", "9999-12-31T23:59:59.999Z"),
        ("D13-leap-day", "2028-02-29T12:00:00.000Z"),
        ("D14-today", "2026-12-07T09:15:00.123456Z"),
    ]
    cases = []
    for name, at in specs:
        t = profile.parse_at(at)
        cases.append({"name": name, "input": {"at": at},
                      "expect": {"secs": str(t[0]), "nanos": str(t[1]), "period": str(profile.period_of(t)),
                                 "day": str(profile.day_of(t))}})
    got = {c["name"]: c["expect"] for c in cases}
    for name, secs, period, day in (("D2-last-of-first", "345599", "0", "3"),
                                    ("D3-first-of-second", "345600", "1", "4"),
                                    ("D4-minus-one", "-1", "-1", "-1"),
                                    ("D5-minus-period", "-345600", "-1", "-4"),
                                    ("D6-minus-period-one", "-345601", "-2", "-5"),
                                    ("D7-day-end", "86399", "0", "0"), ("D8-day-start", "86400", "0", "1"),
                                    ("D9-minus-day", "-86400", "-1", "-1"),
                                    ("D10-minus-day-one", "-86401", "-1", "-2")):
        require((got[name]["secs"], got[name]["period"], got[name]["day"]) == (secs, period, day), name)
    for c in cases:
        require(profile.format_millis(profile.truncate_millis(profile.parse_at(c["input"]["at"])))
                == profile.format_millis((int(c["expect"]["secs"]), int(c["expect"]["nanos"]))), c["name"])
    return envelope(7, cases)


def build_lanes():
    cases = []
    for kind in profile.KINDS:
        obj = profile.to_object(EXAMPLES[kind], TABLE)
        cases.append({"name": f"L1-{kind}", "input": {"op": "assert", "schema_ref": obj["schema"]["ref"],
                                                       "ext_keys": list(obj["ext"])},
                      "expect": {"lane": profile.lane_of(obj)}})
    extra = [("L2-next-version", "assert", "pneuma/turn@2", ["pneuma/0"]),
             ("L3-capture", "assert", "pneuma/turn@1", ["capture/0", "pneuma/0"]),
             ("L4-create", "create", "pneuma/turn@1", ["pneuma/0"])]
    for name, op, ref, keys in extra:
        obj = {"op": op, "schema": {"ref": ref}, "ext": {key: {} for key in keys}}
        cases.append({"name": name, "input": {"op": op, "schema_ref": ref, "ext_keys": keys},
                      "expect": {"lane": profile.lane_of(obj)}})
    lanes = [c["expect"]["lane"] for c in cases]
    n = len(profile.KINDS)
    require(len(set(lanes[:n])) == n, "one lane per kind")
    require(lanes[n] == "assert:pneuma/turn" and lanes[n + 1] == lanes[n + 2] == "record", "L2-L4")
    return envelope(8, cases)


# ---------------------------------------------------------------------------
# idem.json

ID_KEY = hashlib.sha256(b"pneuma-synthetic-id-key").digest()


def carry(data, note=None):
    out = {"utf8_hex": data.hex()}
    if note:
        out["note"] = note
    return out


def witness_hash(label):
    return hashlib.sha256(b"pneuma-synthetic-witness:" + label.encode()).digest()


def split_message(message):
    """The fields of a message, read back by its layout."""
    label = profile.LABELS[0].encode() + b"\x00"
    require(message.startswith(label), "the message opens with its label and a zero byte")
    rest, fields = message[len(label):], []
    while rest:
        n = int.from_bytes(rest[:4], "big")
        require(len(rest) >= 4 + n, "a field's length fits")
        fields.append(rest[4:4 + n])
        rest = rest[4 + n:]
    return fields


def idem_case(name, key, form, **inp):
    """A case: its input as carried and its message and key, or its error."""
    carried = {"id_key_hex": key.hex(), "form": form}
    try:
        if form == "turn":
            tag, value = inp["delivery"]
            carried.update(client=inp["client"], session=carry(inp["session"]), turn=carry(inp["turn"]),
                           path=inp["path"],
                           delivery={"event": carry(value)} if tag == "event" else {"witness_hex": value.hex()})
            fields = profile.turn_fields(inp["client"], inp["session"], inp["turn"], inp["path"], (tag, value))
        else:
            carried.update(client=inp["client"], session=carry(inp["session"]), prompt=carry(inp["prompt"]))
            fields = profile.prompt_fields(inp["client"], inp["session"], inp["prompt"])
        message = profile.idem_message(fields)
        require(split_message(message) == fields, f"{name}: the message splits back into its fields")
        out = profile.idem_key(key, message)
    except profile.IdemError as err:
        return {"name": name, "input": carried, "error": err.code}
    require(re.fullmatch(r"[0-9a-f]{64}", out), f"{name}: 64 hex")
    return {"name": name, "input": carried, "expect": {"message_hex": message.hex(), "key": out}}


def build_idem():
    t = dict(client="claude-code", session=b"client-session-7", turn=b"client-turn-3", path="hook-stop")
    cases = [
        idem_case("K1-event", ID_KEY, "turn", delivery=("event", b"client-event-9"), **t),
        idem_case("K2-witness", ID_KEY, "turn", delivery=("witness", witness_hash("reply a")), **t),
        idem_case("K3-prompt", ID_KEY, "prompt", client="claude-code", session=b"client-session-7",
                  prompt=b"client-prompt-2"),
        idem_case("K4-stop-a", ID_KEY, "turn", delivery=("witness", witness_hash("reply a")), **t),
        idem_case("K4-stop-b", ID_KEY, "turn", delivery=("witness", witness_hash("reply a, edited")), **t),
        idem_case("K5-event-a", ID_KEY, "turn", delivery=("event", b"client-event-9"), **t),
        idem_case("K5-event-b", ID_KEY, "turn", delivery=("event", b"client-event-10"), **t),
        idem_case("K6-bytes-again", ID_KEY, "turn", delivery=("witness", witness_hash("reply a")), **t),
        idem_case("K7-event-again", ID_KEY, "turn", delivery=("event", b"client-event-9"), **t),
        idem_case("K8-prompt-as-turn", ID_KEY, "prompt", client="claude-code", session=b"client-session-7",
                  prompt=b"client-turn-3"),
        idem_case("K9-boundary-a", ID_KEY, "turn", client="claude-code", session=b"ab", turn=b"c",
                  path="hook-stop", delivery=("event", b"e")),
        idem_case("K9-boundary-b", ID_KEY, "turn", client="claude-code", session=b"a", turn=b"bc",
                  path="hook-stop", delivery=("event", b"e")),
        idem_case("K10-non-ascii", ID_KEY, "turn", client="desktop", session="séance-1".encode(),
                  turn="ターン".encode(), path="display-hook", delivery=("event", "év".encode())),
        idem_case("K11-short-key", ID_KEY[:31], "turn", delivery=("event", b"client-event-9"), **t),
        idem_case("K12-witness-length", ID_KEY, "turn", delivery=("witness", witness_hash("reply a")[:31]), **t),
        idem_case("K12-witness-long", ID_KEY, "turn", delivery=("witness", witness_hash("reply a") + b"\x00"), **t),
        idem_case("K13-empty-event", ID_KEY, "turn", delivery=("event", b""), **t),
        idem_case("K14-other-key", hashlib.sha256(b"pneuma-synthetic-id-key-2").digest(), "turn",
                  delivery=("event", b"client-event-9"), **t),
        idem_case("K15-path", ID_KEY, "turn", client="claude-code", session=b"client-session-7",
                  turn=b"client-turn-3", path="display-hook", delivery=("event", b"client-event-9")),
    ]
    by = {c["name"]: c for c in cases}

    def key(name):
        return by[name]["expect"]["key"]
    require(key("K4-stop-a") != key("K4-stop-b"), "two stops with different bytes are two records")
    require(key("K5-event-a") != key("K5-event-b"), "different client ids are two records")
    require(key("K6-bytes-again") == key("K2-witness"), "the same bytes again, with no client id, are one record")
    require(key("K7-event-again") == key("K1-event"), "the same client id again is one record")
    require(key("K1-event") != key("K2-witness"), "an event id and a witness hash never meet")
    require(key("K8-prompt-as-turn") != key("K3-prompt"), "prompt and turn keys are separate")
    require(key("K9-boundary-a") != key("K9-boundary-b"), "field boundaries are in the bytes")
    require(key("K13-empty-event") not in (key("K1-event"), key("K2-witness")), "an empty event id is a value")
    require(key("K14-other-key") != key("K1-event") and key("K15-path") != key("K1-event"), "key and path count")
    require(by["K11-short-key"].get("error") == "short-key", "K11")
    require(by["K12-witness-length"].get("error") == "bad-witness-hash", "K12: 31 bytes")
    require(by["K12-witness-long"].get("error") == "bad-witness-hash", "K12: 33 bytes")
    k1 = split_message(bytes.fromhex(by["K1-event"]["expect"]["message_hex"]))
    require(k1 == [b"turn", b"claude-code", b"client-session-7", b"client-turn-3", b"hook-stop", b"event",
                   b"client-event-9"], "K1: the layout")
    k3 = split_message(bytes.fromhex(by["K3-prompt"]["expect"]["message_hex"]))
    require(k3 == [b"prompt", b"claude-code", b"client-session-7", b"client-prompt-2"], "K3: the layout")
    return envelope(9, cases)


# ---------------------------------------------------------------------------
# The contract's tables


def table_rows(markdown, first):
    """The rows of the first table whose header's first cell is first."""
    lines = markdown.splitlines()
    for i, line in enumerate(lines):
        if line.lstrip().startswith("|") and cells(line)[0] == first:
            rows = []
            for row in lines[i + 2:]:
                if not row.lstrip().startswith("|"):
                    break
                rows.append(cells(row))
            return rows
    return None


def code(cell):
    m = re.fullmatch(r"`([^`]+)`", cell)
    return m.group(1) if m else None


def section(markdown, heading):
    """The text under a heading line, up to the next heading."""
    lines = markdown.splitlines()
    if heading not in lines:
        return None
    body = []
    for line in lines[lines.index(heading) + 1:]:
        if line.startswith("#"):
            break
        body.append(line)
    return "\n".join(body)


def ticked(text):
    """Every code span of a piece of text, in order."""
    return re.findall(r"`([^`]+)`", text)


def top_level(cell):
    """The items of a cell split at the commas outside parentheses."""
    items, depth, cur = [], 0, ""
    for ch in cell:
        depth += (ch == "(") - (ch == ")")
        if ch == "," and depth == 0:
            items.append(cur.strip())
            cur = ""
        else:
            cur += ch
    return items + [cur.strip()] if cur.strip() else items


# The words of the fields table that name a string type.
TYPE_WORDS = (("keyed hash", "keyed"), ("rule-set id", "set-id"), ("records", "record"), ("record", "record"),
              ("addresses", "address"), ("address", "address"), ("decimal", "decimal"), ("fraction", "fraction"),
              ("names", "name"), ("key", "key"))


def field_note_problems(where, t, note, previous):
    """What a field's note in parentheses says that its type does not: its
    listed names (an enum's values, or an object's fields), whether it is a
    list of at most one or a set, a set's bounds, and its string type."""
    out = []
    names = ticked(note)
    words = re.sub(r"`[^`]+`", "", note)
    is_list = isinstance(t, dict) and "list" in t
    base = t["list"] if is_list else t
    if "at most one" in words:
        if not (is_list and t["min"] == 0 and t["max"] == 1 and not t.get("set")):
            out.append(f"{where}: \"at most one\", but the schema says {t}")
    elif "set" in words.split() or "sets" in words.split():
        bounds = {"one to five": (1, 5), "two or more": (2, None)}
        lo, hi = next((b for w, b in bounds.items() if w in words), (0, None))
        if not (is_list and t.get("set") and t["min"] == lo and (hi is None or t["max"] == hi)):
            out.append(f"{where}: a set from {lo}{' to ' + str(hi) if hi else ''}, but the schema says {t}")
    elif is_list:
        out.append(f"{where}: the note does not say it is a list, but the schema says {t}")
    if names:
        if isinstance(base, dict) and "enum" in base:
            want = sorted(names + (previous or [])) if "those and" in words else names
            if want != base["enum"]:
                out.append(f"{where}: lists {names}; the schema's values are {base['enum']}")
        elif isinstance(base, dict) and "object" in base:
            if names != list(base["object"]):
                out.append(f"{where}: lists {names}; the schema's fields are {list(base['object'])}")
            if "each a decimal" in words and set(base["object"].values()) != {"decimal"}:
                out.append(f"{where}: each a decimal, but the schema says {base}")
        else:
            out.append(f"{where}: lists {names}, but the schema's type is {base}")
    else:
        typed = next((form for w, form in TYPE_WORDS if re.search(rf"\b{w}\b", words)), None)
        if typed is not None and base != typed:
            out.append(f"{where}: a {typed}, but the schema says {base}")
        if typed is None and not names:
            out.append(f"{where}: a note the check cannot read: ({note})")
    return out


def described(prose):
    """What the sentences under the fields table say a field is: "`x` is
    one of ...", "`x` is a set of ..." or "`x` is `{a, b}`", as {name:
    (form, names)}."""
    said = {}
    for m in re.finditer(r"`([a-z-]+)` is (one of|a set of) ((?:`[^`]+`(?:, | and )?)+)", prose):
        said[m.group(1)] = (m.group(2), ticked(m.group(3)))
    for m in re.finditer(r"`([a-z-]+)` is `\{([^`{}]*)\}`", prose):
        said[m.group(1)] = ("an object of", [f.strip() for f in m.group(2).split(",")])
    return said


def said_problems(kind, name, form, names, t):
    """A sentence under the table against the field's type in one of a
    kind's tables."""
    is_list = isinstance(t, dict) and "list" in t
    base = t["list"] if is_list else t
    if form == "an object of":
        ok = isinstance(t, dict) and "object" in t and list(t["object"]) == names
    else:
        is_set = is_list and t.get("set") is True
        ok = is_set == (form == "a set of") and isinstance(base, dict) and base.get("enum") == names
    return [] if ok else [f"section 2.1 says `{name}` is {form} {names}; {kind}'s schema says {t}"]


def cell_problems(where, cell, table, stamp, said=None):
    """A cell of the fields table against one table of a schema file:
    "empty", "none", "stamp", or its fields with their notes. A field with
    no note is a string of some form, or one that said, the sentences
    under the table, describes."""
    if cell == "none":
        return [] if table is None else [f"{where}: none, but the schema has a table"]
    if table is None:
        return [] if cell == "the normalised rule set" else [f"{where}: the schema has no table"]
    if cell == "empty":
        return [] if table == {} else [f"{where}: empty, but the schema has {list(table)}"]
    if cell == "stamp":
        return [] if list(table) == stamp else [f"{where}: the stamp, but the schema has {list(table)}"]
    out, fields, previous = [], [], None
    for item in top_level(cell):
        m = re.fullmatch(r"((?:`[^`]+`)(?: and `[^`]+`)*)(?: \((.*)\))?", item)
        if not m:
            out.append(f"{where}: cannot read {item!r}")
            continue
        for name in ticked(m.group(1)):
            fields.append(name)
            if m.group(2) is not None and name in table:
                out += field_note_problems(f"{where} {name}", table[name], m.group(2), previous)
            elif name in table and not isinstance(table[name], str) and name not in (said or {}):
                out.append(f"{where} {name}: the schema says {table[name]}, but no note or sentence says so")
            t = table.get(name)
            base = t["list"] if isinstance(t, dict) and "list" in t else t
            previous = base["enum"] if isinstance(base, dict) and "enum" in base else None
    if fields != list(table):
        out.append(f"{where}: lists {fields}; the schema's fields are {list(table)}")
    return out


def fields_problems(markdown):
    """The fields table of section 2.1, the prose under it and the stamp of
    section 3.4 against the schema files."""
    out = []
    stamp = [m.group(1) for m in re.finditer(r"^- `([a-z]+)`:", section(markdown, "### 3.4 The run stamp") or "",
                                             re.M)]
    rows = table_rows(markdown, "Kinds")
    if rows is None:
        return ["no table headed Kinds"]
    prose = section(markdown, "### 2.1 The 25 kinds") or ""
    said = described(prose)
    seen = []
    for r in rows:
        kinds = ticked(r[0])
        seen += kinds
        for kind in kinds:
            if kind not in TABLE or len(r) != 3:
                out.append(f"the fields table's row {r[0]} names no kind or has other than three cells")
                continue
            spec = TABLE[kind].value
            out += cell_problems(f"the fields table's {kind} data", r[1], spec["ext"], stamp, said)
            out += cell_problems(f"the fields table's {kind} inline", r[2], spec["inline"], stamp, said)
    if sorted(seen) != sorted(profile.KINDS):
        out.append(f"the fields table names {seen}, not each of the 25 kinds once")
    # The prose under it: each field it describes, in every table that has
    # the field, and in some table.
    for name, (form, names) in said.items():
        types = [(kind, table[name]) for kind in profile.KINDS
                 for table in (TABLE[kind].value["ext"], TABLE[kind].value["inline"] or {}) if name in table]
        if not types:
            out.append(f"section 2.1 describes `{name}`, which no schema has")
        for kind, t in types:
            out += said_problems(kind, name, form, names, t)
    m = re.search(r"six classes \(((?:`[^`]+`(?:, )?)+)\)", prose)
    classes = ticked(m.group(1)) if m else None
    for kind in profile.KINDS:
        screen = TABLE[kind].value["ext"].get("screen")
        if screen is not None and list(screen["object"]["redacted"]["object"]) != classes:
            out.append(f"section 2.1's screen classes are {classes}; {kind}'s schema says otherwise")
    return out


def subjects_problems(markdown):
    """The subject table of section 2.2 against the reference's forms."""
    out = []
    rows = table_rows(markdown, "Subject type")
    if rows is None:
        return ["no table headed Subject type"]
    seen = []
    for r in rows:
        types, key = ticked(r[0]), r[1]
        seen += types
        for t in types:
            ok = profile.SUBJECTS.get(t)
            if ok is None:
                out.append(f"section 2.2 names the subject type {t}, which the reference does not know")
                continue
            m = re.match(r"(\d+) lowercase hex", key)
            if m:
                n = int(m.group(1))
                good, bad = ["a" * n], ["a" * (n - 1), "a" * (n + 1), "A" * n]
            elif "`sha256:<64 hex>`" in key:
                good, bad = [h("x")], [h("x")[:-1], h("x").upper()]
            elif "two record ids joined by `,`, the lower by bytes first" in key:
                pair = sorted([h("x"), h("y")])
                good, bad = [",".join(pair)], [",".join(reversed(pair)), pair[0]]
            elif "`pneuma-rules-<name>/<n>`" in key:
                good, bad = [SET_DECAY], ["pneuma-rules-/0", "rules-decay/0"]
            else:
                out.append(f"section 2.2's key for {t} is a form the check cannot read: {key}")
                continue
            if not all(ok(g) for g in good) or any(ok(b) for b in bad):
                out.append(f"section 2.2's key for {t} ({key}) is not the reference's form")
    if sorted(seen) != sorted(profile.SUBJECTS):
        out.append(f"section 2.2 names the subject types {seen}; the reference's are {sorted(profile.SUBJECTS)}")
    return out


def actors_problems(markdown):
    """The actors of section 2.3 against the reference's forms."""
    out = []
    lines = re.findall(r"^- `([a-z]+)`: (.*)$", section(markdown, "### 2.3 Actors") or "", re.M)
    if sorted(kind for kind, _ in lines) != sorted(profile.ACTOR_KINDS):
        out.append(f"section 2.3 names the actors {[k for k, _ in lines]}; the reference's are "
                   f"{sorted(profile.ACTOR_KINDS)}")
    for kind, text in lines:
        forms = ticked(text)
        if kind == "service":
            if not text.startswith(f"exactly `{profile.SERVICE}`"):
                out.append(f"section 2.3's service is {forms[:1]}, not {profile.SERVICE}")
            continue
        for form in forms:
            m = re.fullmatch(r"([a-z]+):<(\d+) hex>", form)
            if not m:
                continue
            prefix, n = m.group(1), int(m.group(2))
            ok = profile.ACTOR_ID.get(prefix)
            if ok is None or not ok.fullmatch(f"{prefix}:" + "a" * n) \
                    or any(ok.fullmatch(f"{prefix}:" + "a" * w) for w in (n - 1, n + 1)):
                out.append(f"section 2.3's {kind} form `{form}` is not the reference's")
        if kind == "agent" and "`on_behalf_of` `human:<32 hex>`" not in text:
            out.append("section 2.3's agent does not act on behalf of a human id")
    return out


def contract_problems(markdown, files):
    out = fields_problems(markdown) + subjects_problems(markdown) + actors_problems(markdown)
    rows = table_rows(markdown, "Kind")
    if rows is None:
        out.append("no table headed Kind")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(profile.KINDS):
            out.append(f"the Kind table lists {got}; tools/ref/profile.py's KINDS is {list(profile.KINDS)}")
        for r in rows:
            kind = code(r[0])
            if kind not in TABLE or len(r) < 6:
                continue
            spec = TABLE[kind].value
            want = [", ".join(spec["subject"]), ", ".join(spec["actors"]), spec["content"], spec["at"], spec["prev"]]
            if [c.replace("`", "") for c in r[1:6]] != want:
                out.append(f"the Kind table's row {kind} is {r[1:6]}; its schema says {want}")
    rows = table_rows(markdown, "Rule")
    if rows is None:
        out.append("no table headed Rule")
    else:
        got = [code(r[1]) if len(r) > 1 else None for r in rows]
        if got != list(profile.RULES):
            out.append(f"the Rule table lists {got}; tools/ref/profile.py's RULES is {list(profile.RULES)}")
    return out


# ---------------------------------------------------------------------------
# Checks against CER


def pinned():
    m = PIN_RE.search((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    require(m is not None, "Cargo.toml pins evidence-core by rev")
    return m.group(1)


def evidence_command(cer):
    """CER's evidence command, built at the checkout into target/cer."""
    target = ROOT / "target" / "cer"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    base = ["cargo", "build", "--release", "--locked", "-p", "evidence-cli", "--manifest-path",
            str(Path(cer) / "Cargo.toml")]
    done = subprocess.run(base + ["--offline"], env=env, capture_output=True)
    if done.returncode != 0:
        done = subprocess.run(base, env=env, capture_output=True)
    require(done.returncode == 0, "building CER's evidence command failed:\n" + done.stderr.decode(errors="replace"))
    return target / "release" / "evidence"


def cer_checks(cer):
    head = subprocess.run(["git", "-C", cer, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    try:
        require(head == pinned(), f"CER at {cer} is at {head or 'no commit'}, not the pinned {pinned()}")
        exe = evidence_command(cer)

        def cli(*args):
            done = subprocess.run([str(exe), *args], capture_output=True, text=True)
            return done.returncode, done.stdout.strip()
        objects = build_objects()
        _, named = build_bad()
        n_ids = n_bad = 0
        with tempfile.TemporaryDirectory() as tmp:
            for case in objects["cases"]:
                if "canonical" not in case["expect"]:
                    continue
                path = Path(tmp) / f"{case['name']}.json"
                path.write_text(case["expect"]["canonical"], encoding="utf-8")
                code_, out = cli("id", str(path))
                require(code_ == 0 and out == case["expect"]["id"], f"{case['name']}: CER's id is {out}")
                code_, out = cli("verify", str(path))
                report = json.loads(out)
                inline = "inline" in json.loads(case["expect"]["canonical"])["content"]
                require(code_ == 0 and report["ok"] and report["content_checked"] == inline,
                        f"{case['name']}: CER's verify says {out}")
                n_ids += 1
            for name, obj in named.items():
                rid, text = profile.sealed_any(obj)
                path = Path(tmp) / f"{name}.json"
                path.write_text(text, encoding="utf-8")
                code_, out = cli("verify", str(path))
                report = json.loads(out)
                require(code_ == 0 and report["ok"] and report["id"] == rid,
                        f"{name}: a refused case must pass CER's own check first; CER says {out}")
                n_bad += 1
        for kind in profile.KINDS:
            path = profile.SCHEMAS / f"{kind}@1.json"
            code_, out = cli("file-hash", str(path))
            require(code_ == 0 and out == TABLE[kind].hash, f"{kind}: CER's file hash is {out}")
        node = node_checks(cer, objects, build_at(), build_periods())
    except Failed as err:
        raise SystemExit(f"profile: CER check failed: {err}") from None
    sys.stderr.write(f"CER checks passed: {n_ids} ids and verifies, {n_bad} refused objects that CER accepts, "
                     f"{len(profile.KINDS)} schema hashes; {node}\n")


NODE_SCRIPT = """
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const [dir] = process.argv.slice(1);
const ev = await import(pathToFileURL(dir + "/tools/reference/evidence.mjs"));
const log = await import(pathToFileURL(dir + "/tools/reference/log.mjs"));
const job = JSON.parse(readFileSync(0, "utf8"));
const out = {
  ids: job.objects.map((text) => ev.objectId(ev.parseStrict(text))),
  ats: job.ats.map(({ read, prevs }) =>
    log.formatMillis(log.serviceAt(log.parseTimestamp(read), prevs.map(log.parseTimestamp)))),
  secs: job.periods.map((at) => String(log.parseTimestamp(at).secs)),
};
process.stdout.write(JSON.stringify(out));
"""


def node_checks(cer, objects, ats, periods):
    """The same ids, deterministic ats and seconds from CER's JavaScript
    reference (CER tools/reference/evidence.mjs and log.mjs), run by Node.
    Returns what ran; without Node it says so and checks nothing."""
    texts = [c["expect"]["canonical"] for c in objects["cases"] if "canonical" in c["expect"]]
    job = {"objects": texts, "ats": [c["input"] for c in ats["cases"]],
           "periods": [c["input"]["at"] for c in periods["cases"]]}
    try:
        done = subprocess.run(["node", "--input-type=module", "-e", NODE_SCRIPT, "--", str(Path(cer).resolve())],
                              input=json.dumps(job), capture_output=True, text=True)
    except FileNotFoundError:
        return "Node not found, so CER's JavaScript reference did not run"
    require(done.returncode == 0, "CER's JavaScript reference failed:\n" + done.stderr)
    got = json.loads(done.stdout)
    want_ids = [json.loads(t)["id"] for t in texts]
    require(got["ids"] == want_ids, "CER's objectId differs from Python's id")
    require(got["ats"] == [c["expect"]["at"] for c in ats["cases"]], "CER's serviceAt and formatMillis differ")
    require(got["secs"] == [c["expect"]["secs"] for c in periods["cases"]], "CER's parseTimestamp differs")
    return f"Node: {len(want_ids)} ids, {len(got['ats'])} ats and {len(got['secs'])} times as CER's JavaScript gives them"


def claims():
    """The numbers the contract's "Claims" table quotes, recomputed."""
    require(profile.PERIOD_SECS == 4 * profile.DAY_SECS == 345_600, "a period is four days, 345,600 seconds")
    require(len(profile.KINDS) == 25 == len(set(profile.KINDS)), "25 kinds")
    require(len(profile.RULES) == 25 == len(set(profile.RULES)), "25 profile rules")
    uncited = 5 * 2 * 3 * 13 * 41 * 31 * 37
    cited = 5 * 2 * 3 * 7 * 11 * 2 * 3 * 13 * 677 * 661 * 673
    require(uncited == 18_340_530 and cited == 54_263_996_366_580, "design 3's two codes")
    require(2 * 3 * 7 * 11 == 462 and cited <= profile.SAFE_INT < cited * 462,
            "a Text+Actions code passes 2^53 - 1 at its second citation")
    require(profile.SAFE_INT == 9_007_199_254_740_991, "the largest decimal profile data holds")
    require(profile.MIN_KEY == 32 and profile.WITNESS_HASH == 32, "key lengths")


def build():
    try:
        claims()
        return {"objects.json": build_objects(), "bad.json": build_bad()[0], "at.json": build_at(),
                "periods.json": build_periods(), "lanes.json": build_lanes(), "idem.json": build_idem()}
    except Failed as err:
        raise SystemExit(f"profile: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "profile", build, cer_checks=cer_checks, errors=profile.ERRORS,
                      contract_checks=contract_problems))
