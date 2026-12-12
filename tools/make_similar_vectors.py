#!/usr/bin/env python3
"""Generate spikes/vectors/similar/ from docs/contracts/similar.md.

The contract is the source; tools/ref/similar.py is its reference in Python,
standard library only. Before anything is written this script asserts that
the reference's ASCII words agree with every ASCII test line of Unicode's
WordBreakTest.txt, that the exact hundredths equal the contract's words
taken literally on every pair it writes and on every pair of small entries,
that a float form misses the pinned boundary, and that each search case
keeps the order the contract states.

    python3 tools/make_similar_vectors.py           write the files
    python3 tools/make_similar_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract.
"""

import itertools
import math
import sys

from ref import ROOT, match, run, similar

ABOUT = "docs/contracts/similar.md"
CONTRACT = "similar"
WORD_BREAK = ROOT / "tools" / "ref" / "unicode" / "WordBreakTest.txt"
DECIMAL_MEMBERS = ("max_words",)


def text_value(text):
    """Printable ASCII as itself; anything else as a utf8_hex carrier."""
    if all(" " <= c <= "~" for c in text):
        return text
    return {"utf8_hex": text.encode("utf-8").hex()}


def strings(counts):
    return [str(c) for c in counts]


# ---------------------------------------------------------------------------
# Words with known buckets

def pseudo_words():
    """Lowercase pseudo-words in a fixed order: qa, qb, ..., qz, qaa, ..."""
    letters = "abcdefghijklmnopqrstuvwxyz"
    for n in itertools.count(1):
        for tail in itertools.product(letters, repeat=n):
            yield "q" + "".join(tail)


def words_in_buckets(count):
    """`count` pseudo-words, each in a bucket of its own, in the order found."""
    seen, out = set(), []
    for w in pseudo_words():
        b = similar.bucket(w)
        if b not in seen:
            seen.add(b)
            out.append(w)
            if len(out) == count:
                return out
    raise AssertionError("unreachable")


W = words_in_buckets(8)


def text_of(counts):
    """A text whose entry has counts[i] of W[i]'s bucket, and no other."""
    return " ".join(w for w, n in zip(W, counts) for _ in range(n))


# ---------------------------------------------------------------------------
# model.json

ASCII_TEXTS = (
    ("L2-sentence", "The quick brown fox can't jump 32.3 feet, right?"),
    ("L2-versions-and-numbers", "v1.2.3 and 3,000.50 and 1e9"),
    ("L2-repeats", "the cat and the hat and the bat"),
    ("L2-joined", "snake_case_name U.S.A a:b well-known"),
    ("L2-line-ends", "one\r\ntwo\rthree\n  four    five"),
    ("L2-empty", ""),
    ("L2-no-words", "  \r\n -- ?! ... ,,,  "),
    ("L2-case-kept", "Word word WORD"),
)

# Text outside ASCII, with its words written by hand from UAX #29's rules,
# as the match contract's U2 gives them (docs/contracts/match.md, 1.5).
HAND_TEXTS = (
    ("L3-katakana-hiragana-kanji", "カタカナとひらがなと漢字",
     ["カタカナ", "と", "ひ", "ら", "が", "な", "と", "漢", "字"]),
    ("L3-hangul", "안녕하세요 세계", ["안녕하세요", "세계"]),
    ("L3-accent", "café au lait", ["café", "au", "lait"]),
)


def words_case(name, text, ws=None):
    if ws is None:
        ws = similar.words(text)
    counts = similar.entry_of_words(ws)
    return {
        "name": name,
        "input": {"text": text_value(text)},
        "expect": {
            "words": [{"text": text_value(w), "bucket": similar.bucket(w)} for w in ws],
            "counts": strings(counts),
        },
    }


# Pairs of entries given as counts: (name, a, b, hundredths).
PAIRS = (
    ("L6-identical", [1, 2, 3], [1, 2, 3], 100),
    ("L6-scaled", [1, 2, 3], [2, 4, 6], 100),
    ("L6-disjoint", [1, 0, 2], [0, 5, 0], 0),
    ("L6-first-empty", [0, 0, 0], [1, 2, 3], 0),
    ("L6-second-empty", [4, 0, 0], [0, 0, 0], 0),
    ("L6-both-empty", [0, 0], [0, 0], 0),
    ("L6-exact-half", [1, 0, 0, 0], [1, 1, 1, 1], 50),
    ("L6-float-boundary", [0, 1, 0, 1], [1, 1, 0, 0], 50),
    ("L6-just-below", [1, 0], [1, 1], 70),
    ("L6-just-below-100", [100, 1], [100, 0], 99),
    ("L6-shorter-entry", [3, 4], [3, 4, 0, 0], 100),
    ("L6-longer-entry", [3, 4, 5], [3, 4], 70),
    ("L6-large-counts", [16777216, 0], [8388608, 8388608], 70),
)

# Pairs of texts through the model: (name, a, b).
TEXT_PAIRS = (
    ("L7-same-text", "the cat sat", "the cat sat"),
    ("L7-same-words-reordered", "sat cat the", "the cat sat"),
    ("L7-shared-word", "the cat sat on the mat", "a cat ran"),
    ("L7-no-shared-word", text_of([1, 1, 0, 0]), text_of([0, 0, 1, 1])),
    ("L7-float-boundary", text_of([0, 1, 0, 1]), text_of([1, 1, 0, 0])),
    ("L7-empty-query", "", "the cat sat"),
)


def float_form(a, b):
    """The hundredths a float form would give: 100 times the cosine as
    (a.b / (|a| |b|)), rounded down."""
    dot, aa, bb = similar._sums(a, b)
    return math.floor(dot / (math.sqrt(aa) * math.sqrt(bb)) * 100)


def model_file():
    v = similar.version()
    cases = [{
        "name": "L1-version",
        "input": {"max_words": str(similar.MAX_WORDS)},
        "expect": {"version": v, "hash": similar.version_hash(v)},
    }, {
        "name": "L1-version-small-limit",
        "input": {"max_words": "3"},
        "expect": {"version": similar.version(3), "hash": similar.version_hash(similar.version(3))},
    }]
    cases += [words_case(name, text) for name, text in ASCII_TEXTS]
    for name, text, ws in HAND_TEXTS:
        if text.isascii() or not all(w in text for w in ws):
            raise AssertionError(f"{name}: hand words must be words of a text outside ASCII")
        cases.append(words_case(name, text, ws))
    # The model refuses more words than its limit, and takes exactly that many.
    four = "one two three four"
    try:
        similar.entry(four, 3)
    except similar.ModelFailure as err:
        refused = err.code
    else:
        raise AssertionError("L4: four words under a limit of 3 must fail")
    cases.append({"name": "L4-too-many-words", "input": {"text": four, "max_words": "3"}, "error": refused})
    three = "one two three"
    cases.append({
        "name": "L5-at-the-limit",
        "input": {"text": three, "max_words": "3"},
        "expect": {"counts": strings(similar.entry(three, 3))},
    })
    for name, a, b, want in PAIRS:
        got = similar.hundredths(a, b)
        if got != want or got != similar.hundredths_by_search(a, b) or got != similar.hundredths(b, a):
            raise AssertionError(f"{name}: hundredths {got}, want {want}")
        cases.append({"name": name, "input": {"a_counts": strings(a), "b_counts": strings(b)},
                      "expect": {"hundredths": got}})
    if float_form([0, 1, 0, 1], [1, 1, 0, 0]) != 49:
        raise AssertionError("L6-float-boundary: the float form must miss the boundary")
    for name, a, b in TEXT_PAIRS:
        h = similar.hundredths(similar.entry(a), similar.entry(b))
        cases.append({"name": name, "input": {"a": text_value(a), "b": text_value(b)},
                      "expect": {"hundredths": h}})
    entries = {"rec-b": "the cat sat", "rec-a": "a cat ran", "rec-C": ""}
    index = similar.index_bytes(v, {rid: similar.entry(t) for rid, t in entries.items()})
    cases.append({
        "name": "L8-index-file",
        "input": {"entries": [{"id": rid, "text": t} for rid, t in entries.items()]},
        "expect": {"file": {"utf8_hex": index.hex()}},
    })
    return {"about": f"{ABOUT} sections 1, 2 and 5", "contract": CONTRACT, "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# ties.json

def search_case(name, entries, query, floor, limit, max_words=None, query_max_words=None):
    """A search through the model: entries is [(id, text)] in the order
    given; the build skips an entry the model refuses."""
    build_max = similar.MAX_WORDS if max_words is None else max_words
    query_max = build_max if query_max_words is None else query_max_words
    built, skipped = {}, []
    for rid, text in entries:
        try:
            built[rid] = similar.entry(text, build_max)
        except similar.ModelFailure as err:
            skipped.append({"id": rid, "error": err.code})
    expect = {}
    if similar.version(query_max) != similar.version(build_max):
        expect["hits"], expect["notice"] = [], "model-changed"
    else:
        try:
            q = similar.entry(query, query_max)
        except similar.ModelFailure as err:
            expect["hits"], expect["notice"], expect["why"] = [], "model-failed", err.code
        else:
            expect["hits"] = [{"id": rid, "hundredths": h} for rid, h in similar.search(built, q, floor, limit)]
    if skipped:
        expect["skipped"] = skipped
    inp = {"entries": [{"id": rid, "text": text_value(t)} for rid, t in entries],
           "query": text_value(query), "floor": floor, "limit": limit}
    if max_words is not None:
        inp["max_words"] = str(max_words)
    if query_max_words is not None:
        inp["query_max_words"] = str(query_max_words)
    return {"name": name, "input": inp, "expect": expect}


SAME = "the cat sat on the mat"
TIES = [("r9", SAME), ("r10", SAME), ("a", SAME), ("B", SAME), ("r1", SAME)]
GRADED = [
    ("g-low", text_of([1, 0, 0, 0, 1, 1, 1, 1])),
    ("g-high", text_of([1, 1, 1, 0])),
    ("g-mid", text_of([1, 1, 0, 1, 1])),
    ("g-same", text_of([1, 1, 1, 1])),
    ("g-none", text_of([0, 0, 0, 0, 1])),
    ("g-high-2", text_of([1, 1, 1, 0])),
]
QUERY = text_of([1, 1, 1, 1])
SHORT = [("y", "two three"), ("x", "one two")]


def ties_file():
    cases = [
        search_case("L9-ties-by-id", TIES, SAME, 0, 5),
        search_case("L10-order", GRADED, QUERY, 0, 10),
        search_case("L11-floor-at-a-score", GRADED, QUERY, 75, 10),
        search_case("L11-floor-full", GRADED, QUERY, 100, 10),
        search_case("L11-floor-one", GRADED, QUERY, 1, 10),
        search_case("L12-limit-zero", GRADED, QUERY, 0, 0),
        search_case("L12-limit-two", GRADED, QUERY, 0, 2),
        search_case("L12-default-limit", GRADED, QUERY, 0, similar.LIMIT),
        search_case("L13-empty-query", TIES, "", 0, 3),
        search_case("L13-empty-query-floor-one", TIES, "", 1, 5),
        search_case("L13-empty-index", [], QUERY, 0, 5),
        search_case("L14-model-fails", SHORT, "one two three four", 0, 5, max_words=3),
        search_case("L14-model-takes-the-limit", SHORT, "one two three", 0, 5, max_words=3),
        search_case("L15-model-changed", SHORT, "one two", 0, 5, max_words=3, query_max_words=4),
        search_case("L16-entry-skipped", [("long", "one two three four"), ("short", "one two")], "one two", 0, 5,
                    max_words=3),
    ]
    by = {c["name"]: c["expect"] for c in cases}
    ties = [h["id"] for h in by["L9-ties-by-id"]["hits"]]
    if ties != ["B", "a", "r1", "r10", "r9"] or {h["hundredths"] for h in by["L9-ties-by-id"]["hits"]} != {100}:
        raise AssertionError(f"L9: ties break by id as bytes, got {ties}")
    order = [(h["hundredths"], h["id"]) for h in by["L10-order"]["hits"]]
    if order != sorted(order, key=lambda p: (-p[0], p[1])) or len({h for h, _ in order}) < 4:
        raise AssertionError(f"L10: order by hundredths, then id, over several scores: {order}")
    if not any(h == 75 for h, _ in order):
        raise AssertionError("L11: some entry scores exactly the floor")
    if [h["id"] for h in by["L11-floor-full"]["hits"]] != ["g-same"] or by["L12-limit-zero"]["hits"]:
        raise AssertionError("L11, L12: a floor of 100 keeps the equal entry only; a limit of 0 keeps none")
    if len(by["L12-default-limit"]["hits"]) != similar.LIMIT or len(GRADED) <= similar.LIMIT:
        raise AssertionError("L12: more entries than the default limit")
    if [h["hundredths"] for h in by["L13-empty-query"]["hits"]] != [0, 0, 0]:
        raise AssertionError("L13: an empty query scores 0 with every entry")
    if [h["id"] for h in by["L14-model-takes-the-limit"]["hits"]] != ["x", "y"] or any(
            "skipped" in by[n] for n in ("L14-model-fails", "L15-model-changed")):
        raise AssertionError("L14, L15: both entries are built; only the query differs")
    if by["L14-model-fails"]["notice"] != "model-failed" or by["L15-model-changed"]["notice"] != "model-changed":
        raise AssertionError("L14, L15: notices")
    if by["L16-entry-skipped"]["skipped"] != [{"id": "long", "error": "too-many-words"}]:
        raise AssertionError("L16: the long entry is skipped")
    return {"about": f"{ABOUT} sections 3 and 4", "contract": CONTRACT, "version": "1", "cases": cases}


# ---------------------------------------------------------------------------

def check_reference():
    """The reference's words and hundredths, before anything is built."""
    lines = match.word_break_cases(WORD_BREAK.read_text(encoding="utf-8"))
    ascii_lines = [(n, s, b) for n, s, b in lines if s.isascii()]
    for number, string, breaks in ascii_lines:
        if similar.ascii_breaks(string) != breaks:
            raise AssertionError(f"WordBreakTest.txt line {number}: ASCII boundaries differ")
    if len(ascii_lines) != 477:
        raise AssertionError(f"WordBreakTest.txt has 477 ASCII test lines; read {len(ascii_lines)}")
    for a in itertools.product(range(4), repeat=3):
        for b in itertools.product(range(4), repeat=3):
            if similar.hundredths(a, b) != similar.hundredths_by_search(a, b):
                raise AssertionError(f"hundredths {a} {b}")
    if len(set(similar.bucket(w) for w in W)) != len(W):
        raise AssertionError("each pseudo-word has a bucket of its own")


def build():
    check_reference()
    return {"model.json": model_file(), "ties.json": ties_file()}


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build, errors=similar.MODEL_ERRORS, decimal_members=DECIMAL_MEMBERS))
