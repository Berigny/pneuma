#!/usr/bin/env python3
"""Generate spikes/vectors/recall/ from docs/contracts/recall.md.

The contract is the source; tools/ref/recall.py is its reference in Python,
standard library only. Before anything is written this script asserts what
each case is for: the terms and ids it states, the index rows each item
leaves, that a lookup of an unknown term leaves the index's bytes as they
were, each refusal, each filter, the order, the abstain reason the recall
set gives, and that no use fact holds a query word.

    python3 tools/make_recall_vectors.py           write the files
    python3 tools/make_recall_vectors.py --check   fail if a fresh run differs
"""

import hashlib
import sys

from ref import recall, run

ABOUT = "docs/contracts/recall.md"
CONTRACT = "recall"
DECIMAL_MEMBERS = ("limit", "cites", "read", "now", "written", "ticks", "score", "citations", "terms",
                   "of", "unknown")

# A synthetic term key, and another to show the ids change with it.
KEY = bytes(range(32))
OTHER_KEY = bytes(range(32, 64))
# Synthetic scopes and a session: no real project, client data or person.
SCOPE = "fcec1af98b54a6067d64de15f93a8566"
OTHER_SCOPE = "0f1e2d3c4b5a69788796a5b4c3d2e1f0"
SESSION = "7b7507c419c586a5dc06ada9c36aa1d9"
NOW = "2026-12-14T10:00:00Z"


def rid(name):
    """A synthetic record id: the SHA-256 of a name."""
    return "sha256:" + hashlib.sha256(name.encode("ascii")).hexdigest()


def text_value(text):
    """Printable ASCII as itself; anything else as a utf8_hex carrier."""
    if all(" " <= c <= "~" for c in text):
        return text
    return {"utf8_hex": text.encode("utf-8").hex()}


def lines(text):
    """The index's bytes as its lines, each without its LF."""
    check(text.endswith("\n"), "the index's bytes end in LF")
    return text[:-1].split("\n")


def check(cond, what):
    if not cond:
        raise AssertionError(what)


def envelope(section, cases):
    return {"about": f"{ABOUT} {section}", "contract": CONTRACT, "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# terms.json (section 1)

def terms_case(name, parts, key=KEY):
    view = recall.match.text_view(parts)
    ts = recall.terms(view)
    return {"name": name, "input": {"key_hex": key.hex(), "parts": [list(p) for p in parts]},
            "expect": {"view": text_value(view), "terms": ts, "ids": [recall.term_id(key, t) for t in ts]}}


def terms_file():
    cases = [
        terms_case("T1-words", [("text", "The quick brown fox can't jump 32.3 feet, right?")]),
        terms_case("T2-lowercase", [("text", "Alpha ALPHA alpha aLpHa")]),
        terms_case("T3-json-strings-only",
                   [("text", "Run the tool"),
                    ("json", '{"path":"src/main.rs","line":42,"ok":true,"note":"Fix Bug","n":null}')]),
        terms_case("T3-json-unparsed", [("json", "{not json: Kept")]),
        terms_case("T4-no-words", [("text", "--- !!! ...")]),
        terms_case("T4-empty", []),
        terms_case("T5-snake-and-dots", [("text", "snake_case_name v1.2.3 U.S.A well-known")]),
        terms_case("T6-other-key", [("text", "alpha beta")], key=OTHER_KEY),
    ]
    check(cases[1]["expect"]["terms"] == ["alpha"] * 4, "T2: four alphas")
    t3 = cases[2]["expect"]["terms"]
    check("path" not in t3 and "42" not in t3 and "true" not in t3 and "fix" in t3, "T3: string values only")
    check(cases[4]["expect"]["terms"] == [] and cases[5]["expect"]["terms"] == [], "T4: no terms")
    check(cases[7]["expect"]["ids"][0] != recall.term_id(KEY, "alpha"), "T6: another key, another id")
    return envelope("section 1", cases)


# ---------------------------------------------------------------------------
# index.json (section 2)

def item(seq, name, kind="turn", client="claude-code", scope=SCOPE, path="hook-stop", text=None,
         blob=True, erases=None):
    data = {}
    if client is not None:
        data["client"] = client
    if scope is not None:
        data["scope"] = scope
    if path is not None and kind == "turn":
        data["path"] = path
    out = {"seq": str(seq), "id": rid(name), "kind": kind, "data": data, "blob": blob}
    if text is not None:
        out["parts"] = [["text", text]]
    if erases is not None:
        out["erases"] = rid(erases)
    return out


def index_case(name, items, lookups=(), key=KEY):
    ix = recall.Index(key)
    for i in items:
        ix.apply(i)
    before = ix.bytes()
    found = []
    for scope, text in lookups:
        found.append({"client": scope[0], "scope": scope[1], "text": text,
                      "terms": [{"term": t, "records": None if ids is None else sorted(ids)}
                                for t, ids in recall.recall_terms(ix, scope, text)]})
    check(ix.bytes() == before, f"{name}: a lookup leaves the bytes as they were")
    check(ix.saved().count("sha256:") == len(ix.docs), f"{name}: the saved form spells each record id once")
    case = {"name": name, "input": {"key_hex": key.hex(), "items": items},
            "expect": {"lines": lines(before), "saved": lines(ix.saved())}}
    if lookups:
        case["input"]["lookups"] = [{"client": s[0], "scope": s[1], "text": t} for s, t in lookups]
        case["expect"]["lookups"] = [{"terms": f["terms"]} for f in found]
    return case


def index_file():
    a, b = ("claude-code", SCOPE), ("codex-cli", SCOPE)
    cases = [
        index_case("I1-one-turn", [item(1, "a", text="Alpha beta alpha")]),
        index_case("I2-scopes-apart", [
            item(1, "a", text="shared word"),
            item(2, "b", client="codex-cli", text="shared other"),
            item(3, "c", scope=OTHER_SCOPE, text="shared"),
        ], lookups=[(a, "shared other"), (b, "shared other")]),
        index_case("I3-kinds", [
            item(1, "a", text="turn words"),
            item(2, "n", kind="note", text="note words"),
            item(3, "d", kind="decision", text="decision words"),
            item(4, "s", kind="supersession", text="supersession words"),
            item(5, "u", kind="use", blob=False),
            item(6, "x", blob=False, text="inline turn"),
            item(7, "y", client=None, text="no client"),
            item(8, "p", kind="prompt", text="prompt words"),
        ]),
        index_case("I4-erasure", [
            item(1, "a", text="only here and shared"),
            item(2, "b", text="shared"),
            item(3, "e", kind="erasure", blob=False, client=None, scope=None, erases="a"),
            item(4, "f", kind="erasure", blob=False, client=None, scope=None, erases="never-held"),
        ], lookups=[(a, "only shared")]),
        index_case("I5-no-text", [item(1, "a", text="--- ..."), item(2, "b")]),
        index_case("I6-unknown-term-lookup", [item(1, "a", text="known words here")],
                   lookups=[(a, "unknown"), (a, "known unknown KNOWN"), (b, "known")]),
        index_case("I7-paste-path", [item(1, "a", path="paste", text="pasted words")]),
    ]
    i4 = "\n".join(cases[3]["expect"]["lines"])
    check(rid("a") not in i4 and recall.term_id(KEY, "only") not in i4, "I4: the erased record's rows go")
    i6 = cases[5]["expect"]["lookups"]
    check(i6[0]["terms"][0]["records"] is None and i6[2]["terms"][0]["records"] is None,
          "I6: unknown here, and unknown in another scope")
    try:
        recall.Index(KEY).apply(item(0, "a"))
    except recall.RecallFailure as err:
        check(err.code == "seq-order", "I8: seq-order")
    else:
        raise AssertionError("I8: seq 0 is refused")
    cases.append({"name": "I8-seq-order", "input": {"key_hex": KEY.hex(),
                                                    "items": [item(2, "a", text="x"), item(2, "b", text="y")]},
                  "error": "seq-order"})
    return envelope("section 2", cases)


# ---------------------------------------------------------------------------
# refusals.json (section 3.2)

def refusal_case(name, limit="20", cites=None):
    q = {"limit": limit}
    if cites is not None:
        q["cites"] = cites
    return {"name": name, "input": q, "expect": {"refused": recall.refusals(q)}}


def refusals_file():
    cases = [
        refusal_case("F1-limit-zero", limit="0"),
        refusal_case("F2-limit-above-20", limit="21"),
        refusal_case("F3-limit-and-cites-in-range", limit="20", cites="16"),
        refusal_case("F3-cites-zero", limit="1", cites="0"),
        refusal_case("F4-cites-above-16", cites="17"),
        refusal_case("F4-cites-huge", cites="99999999999999999999999"),
        refusal_case("F5-bad-cites-leading-zero", cites="02"),
        refusal_case("F5-bad-cites-empty", cites=""),
        refusal_case("F5-bad-cites-sign", cites="+1"),
        refusal_case("F5-bad-cites-letters", cites="two"),
        refusal_case("F6-every-refusal-in-order", limit="21", cites="17"),
    ]
    want = {"F1": ["limit-zero"], "F2": ["limit-above-20"], "F3": [], "F4": ["cites-above-16"],
            "F5": ["bad-cites"], "F6": ["limit-above-20", "cites-above-16"]}
    for c in cases:
        check(c["expect"]["refused"] == want[c["name"].split("-")[0]], f"{c['name']}: refusals")
    return envelope("section 3.2", cases)


# ---------------------------------------------------------------------------
# queries.json (sections 3.3, 4 and 5)

def cand(name, grade="established", score="120", seq=None, place="b1", also=(), kind="turn", path="hook-stop",
         matched=None, written="5198", ticks="0", erased=False, withdrawn=False, citations="0", terms="1"):
    c = {"record": rid(name), "seq": seq, "kind": kind, "written": written, "grade": grade, "score": score,
         "ticks": ticks, "erased": erased, "withdrawn": withdrawn, "also": list(also), "citations": citations,
         "terms": terms}
    if kind == "turn":
        c["path"] = path
        if path in ("paste", "import"):
            c["matched"] = bool(matched)
    if place is not None:
        c["place"] = place
    return c


def query_case(name, cands, now="5198", limit="20", place=None, includes=None, cites=None, of="1",
               unknown="0", fails=()):
    for i, c in enumerate(cands, 1):
        if c["seq"] is None:
            c["seq"] = str(i)
    s = {"read": "20", "now": now, "limit": limit, "of": of, "unknown": unknown}
    for k, v in (("place", place), ("includes", includes), ("cites", cites)):
        if v is not None:
            s[k] = v
    expect = recall.answer(s, cands, set(rid(f) for f in fails))
    inp = dict(s, candidates=cands, fails=sorted(rid(f) for f in fails))
    return {"name": name, "input": inp, "expect": expect}


def ids(case):
    return [h["record"] for h in case["expect"]["hits"]]


def queries_file():
    q = []
    q.append(query_case("Q1-hit-with-why", [cand("B", also=["b6"])]))
    q.append(query_case("Q2-tier-then-id", [
        cand("t2", grade="thin", score="60"), cand("t1", grade="thin", score="48"),
        cand("e", grade="established"), cand("d", grade="durable", score="160"),
        cand("x", grade="disputed", score="70")]))
    q.append(query_case("Q3-unknown-terms-alone", [], of="2", unknown="2"))
    q.append(query_case("Q3-unknown-terms-with-hit", [cand("B", terms="1")], of="2", unknown="1"))
    q.append(query_case("Q4-place-core-abstains", [cand("B")], place="b0"))
    q.append(query_case("Q5-place-pair-not-open", [cand("B", place="b12")], place="b12"))
    q.append(query_case("Q5-place-kind-not-open", [cand("B", place="b1-s3")], place="b1-s3"))
    q.append(query_case("Q5-place-not-an-address", [cand("B")], place="b27"))
    q.append(query_case("Q5-unknown-place-outranks-unknown-terms", [cand("B")], place="b0", of="2", unknown="1"))
    q.append(query_case("Q6-under-own-block", [cand("B", place="b1-s3"), cand("C", place="b2")], place="b1"))
    q.append(query_case("Q6-under-other-block", [cand("B")], place="b2"))
    q.append(query_case("Q6-no-place-in-force", [cand("B", place=None)], place="b1"))
    q.append(query_case("Q7-includes-by-also", [cand("B", also=["b6"]), cand("C")], includes="b6"))
    q.append(query_case("Q7-includes-by-pair", [cand("B", place="b12-s2"), cand("C", place="b2")],
                        includes="b1"))
    q.append(query_case("Q7-includes-unknown", [cand("B")], includes="b12"))
    q.append(query_case("Q8-cites", [cand("one", citations="1"), cand("three", citations="3"),
                                     cand("two", citations="2")], cites="2"))
    q.append(query_case("Q8-cites-sixteen", [cand("B", citations="20")], cites="16"))
    q.append(query_case("Q9-limit-stops-checks", [
        cand("a1", grade="durable"), cand("a2", grade="durable"), cand("a3"), cand("a4")],
        limit="2", fails=("a1",)))
    q.append(query_case("Q10-skips-listed", [
        cand("thin-old", grade="thin", written="5197"),
        cand("disputed-old", grade="disputed", written="5196"),
        cand("faded", ticks="9"),
        cand("collapsed", grade="collapsed"),
        cand("paste", path="paste", matched=False),
        cand("erased", erased=True),
        cand("withdrawn", withdrawn=True)]))
    q.append(query_case("Q10-withdrawn-beside-hit", [cand("A", withdrawn=True), cand("B")]))
    q.append(query_case("Q10-withdrawn-alone", [cand("A", grade="durable", withdrawn=True)]))
    q.append(query_case("Q10-skip-beside-hit", [cand("A", grade="thin", written="5197"), cand("B")]))
    q.append(query_case("Q10-skip-not-matched-not-listed", [cand("A", grade="thin", written="5197", place="b2")],
                        place="b1"))
    q.append(query_case("Q11-none-verified", [cand("B"), cand("C", grade="thin")], fails=("B", "C")))
    q.append(query_case("Q12-model-kinds", [cand("n", kind="note", grade="thin"),
                                            cand("p", path="paste", matched=True)]))
    q.append(query_case("Q13-no-candidates", []))
    q.append(query_case("Q14-written-after-now-beside-a-hit", [cand("later", written="5199"), cand("B")]))
    q.append(query_case("Q14-written-after-now-alone", [cand("later", grade="durable", written="5199")]))
    by = {c["name"]: c for c in q}
    check(ids(by["Q2-tier-then-id"])[0] == rid("d") and by["Q2-tier-then-id"]["expect"]["hits"][-1]["record"]
          in (rid("t1"), rid("t2"), rid("x")), "Q2: durable first")
    for name in ("Q4-place-core-abstains", "Q5-place-pair-not-open", "Q5-place-kind-not-open",
                 "Q5-place-not-an-address", "Q5-unknown-place-outranks-unknown-terms", "Q7-includes-unknown"):
        e = by[name]["expect"]
        check(e["abstain"] == "unknown-place" and e["hits"] == [] and e["checked"] == [], f"{name}: unknown place")
    check(by["Q3-unknown-terms-alone"]["expect"]["abstain"] == "unknown-terms", "Q3: unknown-terms")
    check(by["Q3-unknown-terms-with-hit"]["expect"]["abstain"] is None, "Q3: a hit overturns it")
    check(ids(by["Q6-under-own-block"]) == [rid("B")], "Q6: under b1")
    check(ids(by["Q7-includes-by-pair"]) == [rid("B")], "Q7: b12 holds Text")
    check(sorted(ids(by["Q8-cites"])) == sorted([rid("two"), rid("three")]), "Q8: at least 2")
    w = by["Q10-withdrawn-beside-hit"]["expect"]
    check(ids(by["Q10-withdrawn-beside-hit"]) == [rid("B")] and w["why_not"] == ["withdrawn"]
          and w["checked"] == [rid("B")], "Q10: a withdrawn record is skipped, never checked, and said so")
    w = by["Q10-withdrawn-alone"]["expect"]
    check(w["abstain"] == "no-match" and w["why_not"] == ["no-match", "withdrawn"] and w["checked"] == [],
          "Q10: a withdrawn Durable record alone abstains no-match")
    q9 = by["Q9-limit-stops-checks"]["expect"]
    check(len(q9["hits"]) == 2 and len(q9["checked"]) == 3, "Q9: two hits after three checks")
    check(by["Q10-skips-listed"]["expect"]["why_not"] == ["no-match"] + list(recall.SKIPS), "Q10: every skip")
    check("rolled-off" in by["Q10-skip-beside-hit"]["expect"]["why_not"], "Q10: listed beside a hit")
    check("rolled-off" not in by["Q10-skip-not-matched-not-listed"]["expect"]["why_not"], "Q10: unmatched")
    check(by["Q11-none-verified"]["expect"]["abstain"] == "none-verified", "Q11: none-verified")
    check(len(ids(by["Q12-model-kinds"])) == 2, "Q12: a note and a matched paste")
    check(by["Q13-no-candidates"]["expect"]["abstain"] == "no-match", "Q13: no-match")
    q14 = by["Q14-written-after-now-beside-a-hit"]["expect"]
    check(ids(by["Q14-written-after-now-beside-a-hit"]) == [rid("B")] and q14["checked"] == [rid("B")]
          and q14["why_not"] == [], "Q14: a later record is skipped, unchecked and unlisted")
    q14 = by["Q14-written-after-now-alone"]["expect"]
    check(q14["abstain"] == "no-match" and q14["checked"] == [] and q14["why_not"] == ["no-match"],
          "Q14: a later record alone matches nothing")
    return envelope("sections 3.3, 4 and 5", q)


# ---------------------------------------------------------------------------
# use.json (section 7)

def use_case(name, hits, client="claude-code", session=SESSION, now=NOW):
    caller = {"client": client, "scope": SCOPE, "session": session}
    inp = {"caller": caller, "now": now, "hits": hits}
    try:
        rid_, text = recall.use_fact(caller, now, hits)
    except recall.RecallFailure as err:
        return {"name": name, "input": inp, "error": err.code}
    return {"name": name, "input": inp, "expect": {"id": rid_, "canonical": text}}


def use_file():
    cases = [
        use_case("U1-hits", [rid("B"), rid("A")]),
        use_case("U2-abstained", []),
        use_case("U3-at-truncated", [rid("B")], now="2026-12-14T10:00:00.123456789Z"),
        use_case("U4-bad-client", [], client="vim"),
        use_case("U4-bad-session", [], session="not-a-session"),
    ]
    for c in cases[:3]:
        text = c["expect"]["canonical"]
        for word in ("query", "alpha", "fox"):
            check(word not in text, f"{c['name']}: no query word")
    check(cases[0]["expect"]["canonical"].index(rid("A")) < cases[0]["expect"]["canonical"].index(rid("B")),
          "U1: the hits as a set, in byte order")
    check(".123Z" in cases[2]["expect"]["canonical"], "U3: at is truncated to the millisecond")
    return envelope("section 7", cases)


def build():
    return {"terms.json": terms_file(), "index.json": index_file(), "refusals.json": refusals_file(),
            "queries.json": queries_file(), "use.json": use_file()}


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build, errors=recall.ERRORS, decimal_members=DECIMAL_MEMBERS))
