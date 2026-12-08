#!/usr/bin/env python3
"""Generate spikes/vectors/match/ from docs/contracts/match.md.

The contract is the source; tools/ref/match.py is its reference in Python,
standard library only, for the normalisations, citations and the text
view. Word boundaries come from Unicode's published WordBreakTest.txt for
17.0.0, kept at tools/ref/unicode/WordBreakTest.txt with its header: this
script checks the file's SHA-256 and first line before it converts it, and
that every one of its test lines becomes a case. The words cases are the
plan's golden counts and a few more, written by hand from UAX #29's rules.

Before anything is written it asserts the contract's claims and
properties: both normalisations are idempotent, the compare form holds no
CR and no two U+0020 together, the witness form starts and ends with
neither U+0020 nor LF, witness equality is equality of the witness forms;
the evidence set's two lists of steps are accepted; citations are
lowercase, 64 digits and once each; the text view of text parts is their
join, and a JSON array of strings gives its strings back. It asserts that
removing any normalisation step, citation rule or view rule changes some
case, and that every error code is some case's.

    python3 tools/make_match_vectors.py           write the files
    python3 tools/make_match_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract: matching reads no CER
object. A citation's id has CER's form, `sha256:` and 64 lowercase hex.
"""

import hashlib
import json
import random
import re
import sys

from ref import ROOT, match, reason, run
from ref.cases import cells

ABOUT = "docs/contracts/match.md"
WORD_BREAK = ROOT / "tools" / "ref" / "unicode" / "WordBreakTest.txt"
# Offsets and lengths beyond the envelope's decimal members ("Conformance").
DECIMALS = ("start", "end", "break")
# foundation.md 5.6's golden counts, in its order.
GOLDEN_COUNTS = (9, 4, 5, 8, 9, 1, 2)


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def envelope(where, cases):
    return {"about": f"{ABOUT} {where}", "contract": "match", "version": "1", "cases": cases}


def printable(value):
    return all(0x20 <= ord(c) <= 0x7e for c in value)


def text(value, note=None):
    """Text as the vectors carry it: printable ASCII as itself, any other
    text as a utf8_hex carrier."""
    if printable(value) and note is None:
        return value
    carrier = {"utf8_hex": value.encode("utf-8").hex()}
    if note is not None:
        carrier["note"] = note
    return carrier


def read_text(value):
    """The text a vector value carries: a string, a utf8_hex carrier, or a
    built text {"repeat": [[unit, times], ...]}."""
    if isinstance(value, dict) and "repeat" in value:
        return "".join(read_text(unit) * int(times) for unit, times in value["repeat"])
    if isinstance(value, dict):
        return bytes.fromhex(value["utf8_hex"]).decode("utf-8")
    return value


def built(*segments):
    """A built text: each (unit, times) as the vectors write it."""
    return {"repeat": [[text(unit), str(times)] for unit, times in segments]}


# ---------------------------------------------------------------------------
# word-break.json: Unicode's WordBreakTest.txt


def word_break_file():
    """The file's text, after its SHA-256 and first line are checked."""
    data = WORD_BREAK.read_bytes()
    got = hashlib.sha256(data).hexdigest()
    require(got == match.WORD_BREAK_SHA256,
            f"{WORD_BREAK.relative_to(ROOT)}: SHA-256 {got}, not {match.WORD_BREAK_SHA256}")
    content = data.decode("utf-8")
    require(content.split("\n", 1)[0] == match.WORD_BREAK_FIRST_LINE,
            f"{WORD_BREAK.relative_to(ROOT)}: the first line is not {match.WORD_BREAK_FIRST_LINE!r}")
    return content


def word_break_header(content):
    """The file's copyright and licence lines, in ASCII for the envelope's
    about: (C) for the copyright sign and (R) for the registered sign."""
    lines = content.split("\n")[:5]
    require(lines[2].startswith("# \u00a9 2025 Unicode\u00ae, Inc."), "the third line is Unicode's copyright")
    require(lines[4].startswith("# For terms of use and license, see "), "the fifth line names the terms of use")
    out = " ".join(line[2:] for line in lines).replace("\u00a9", "(C)").replace("\u00ae", "(R)")
    require(printable(out), "the header is printable ASCII once the two signs are spelled out")
    return out


def build_word_break():
    content = word_break_file()
    found = match.word_break_cases(content)
    footer = re.search(r"^# Lines: ([0-9]+)$", content, re.MULTILINE)
    require(footer is not None and int(footer.group(1)) == len(found) == 1944,
            f"WordBreakTest.txt has 1944 test lines, as its footer says; read {len(found)}")
    cases = []
    for number, string, breaks in found:
        require(breaks and breaks[0] == 0 and breaks[-1] == len(string.encode("utf-8")),
                f"line {number}: a boundary at both ends")
        require(breaks == sorted(set(breaks)), f"line {number}: boundaries increase")
        cases.append({"name": f"U1-line-{number}",
                      "input": {"text": text(string, f"WordBreakTest-17.0.0.txt line {number}")},
                      "expect": {"breaks": [str(b) for b in breaks]}})
    where = ("section 1.4: every test line of WordBreakTest-17.0.0.txt, Unicode 17.0.0, its code points as "
             "UTF-8 and each boundary as a byte offset. From the file's header: " + word_break_header(content))
    return envelope(where, cases)


# ---------------------------------------------------------------------------
# words.json: the golden counts and more, by hand

# (name, text, its words), written from UAX #29's rules; the generator
# finds each word's byte span in order.
GOLDEN = (
    ("U2-sentence", "The quick brown fox can't jump 32.3 feet, right?",
     ["The", "quick", "brown", "fox", "can't", "jump", "32.3", "feet", "right"]),
    ("U2-hyphens", "well-known e-mail", ["well", "known", "e", "mail"]),
    ("U2-versions-and-numbers", "v1.2.3 and 3,000.50 and 1e9", ["v1.2.3", "and", "3,000.50", "and", "1e9"]),
    ("U2-eight-han", "\u6211\u4eec\u4eca\u5929\u8ba8\u8bba\u53d1\u7968", list("\u6211\u4eec\u4eca\u5929\u8ba8\u8bba\u53d1\u7968")),
    ("U2-katakana-hiragana-kanji", "\u30ab\u30bf\u30ab\u30ca\u3068\u3072\u3089\u304c\u306a\u3068\u6f22\u5b57",
     ["\u30ab\u30bf\u30ab\u30ca", "\u3068", "\u3072", "\u3089", "\u304c", "\u306a", "\u3068", "\u6f22", "\u5b57"]),
    ("U2-long-vowel-mark", "\u30b3\u30fc\u30d2\u30fc", ["\u30b3\u30fc\u30d2\u30fc"]),
    ("U2-hangul", "\uc548\ub155\ud558\uc138\uc694 \uc138\uacc4", ["\uc548\ub155\ud558\uc138\uc694", "\uc138\uacc4"]),
)

MORE_WORDS = (
    ("U3-decimal", "3.14", ["3.14"]),
    ("U3-emoji", "\U0001f600 \U0001f44d\U0001f3fd", []),
    ("U3-punctuation", "?! -- ... (*)", []),
    ("U3-no-break-space", "a\u00a0b", ["a", "b"]),
    ("U3-em-space", "x\u2003y", ["x", "y"]),
    # Not "three" last: the words would end at 3, 7 and 13, all primes, and
    # the primes scan would read the case as a table of words and primes.
    ("U3-tab-and-line-feed", "one\ttwo\nfour", ["one", "two", "four"]),
    ("U3-combining-mark", "cafe\u0301 au lait", ["cafe\u0301", "au", "lait"]),
    ("U3-precomposed", "caf\u00e9 au lait", ["caf\u00e9", "au", "lait"]),
    ("U3-thai-clusters", "\u0e2a\u0e27\u0e31\u0e2a\u0e14\u0e35\u0e04\u0e23\u0e31\u0e1a",
     ["\u0e2a", "\u0e27\u0e31", "\u0e2a", "\u0e14\u0e35", "\u0e04", "\u0e23\u0e31", "\u0e1a"]),
    ("U3-abbreviation", "U.S.A. today", ["U.S.A", "today"]),
    ("U3-underscore", "snake_case_name", ["snake_case_name"]),
    ("U3-apostrophe", "don't stop", ["don't", "stop"]),
    ("U3-address", "https://example.com/a_b?x=1", ["https", "example.com", "a_b", "x", "1"]),
    ("U3-halfwidth-katakana", "\uff76\uff80\uff76\uff85", ["\uff76\uff80\uff76\uff85"]),
    ("U3-kanji-hiragana-katakana", "\u65e5\u672c\u8a9e\u306e\u30c6\u30ad\u30b9\u30c8",
     ["\u65e5", "\u672c", "\u8a9e", "\u306e", "\u30c6\u30ad\u30b9\u30c8"]),
    ("U4-empty", "", []),
    ("U4-only-spaces", "   \n\t \r\n", []),
    ("U4-one-letter", "a", ["a"]),
    ("U4-one-digit", "7", ["7"]),
)


def word_case(name, string, expected):
    spans, at = [], 0
    data = string.encode("utf-8")
    for word in expected:
        w = word.encode("utf-8")
        start = data.find(w, at)
        require(start >= 0, f"{name}: {word!r} is in the text, after the word before it")
        spans.append({"start": str(start), "end": str(start + len(w)), "text": text(word)})
        at = start + len(w)
    return {"name": name, "input": {"text": text(string)},
            "expect": {"word_count": str(len(expected)), "words": spans}}


def build_words():
    counts = tuple(len(words) for _, _, words in GOLDEN)
    require(counts == GOLDEN_COUNTS, f"the golden counts are foundation 5.6's {GOLDEN_COUNTS}, not {counts}")
    return envelope("section 1.5", [word_case(*c) for c in GOLDEN + MORE_WORDS])


# ---------------------------------------------------------------------------
# normalise.json and witness.json

NORMALISE = (
    # U5: line endings.
    ("U5-crlf", "compare", "a\r\nb"),
    ("U5-lone-cr", "compare", "a\rb"),
    ("U5-cr-cr-lf", "compare", "a\r\r\nb"),
    ("U5-lf-cr", "compare", "a\n\rb"),
    ("U5-crlf-alone", "compare", "\r\n"),
    ("U5-two-crlf", "compare", "a\r\n\r\nb"),
    ("U5-lf-runs-kept", "compare", "a\n\n\nb"),
    ("U5-spaces-around-crlf", "compare", "a \r\n b"),
    ("U5-cr-at-ends", "compare", "\rmiddle\r"),
    # U6: runs of U+0020.
    ("U6-two-spaces", "compare", "a  b"),
    ("U6-three-spaces", "compare", "a   b"),
    ("U6-runs-at-ends", "compare", "  a  "),
    ("U6-runs-beside-lf", "compare", "a  \n  b"),
    ("U6-tabs-kept", "compare", "a\t\tb"),
    ("U6-no-break-spaces-kept", "compare", "a\u00a0\u00a0b"),
    ("U6-ideographic-spaces-kept", "compare", "a\u3000\u3000b"),
    ("U6-space-tab-space", "compare", "a \t b"),
    ("U6-space-no-break-space-space", "compare", "a \u00a0 b"),
    ("U6-crlf-between-spaces", "compare", "a \r\n  \r b"),
    # U7: nothing else.
    ("U7-nfc", "compare", "caf\u00e9"),
    ("U7-nfd", "compare", "cafe\u0301"),
    ("U7-case", "compare", "MiXeD CaSe"),
    ("U7-ligature-and-width", "compare", "\ufb01ne \uff21\uff22"),
    ("U7-already-normal", "compare", "a b\nc"),
    ("U7-emoji-sequence", "compare", "\U0001f469\u200d\U0001f4bb  ok"),
    ("U7-empty", "compare", ""),
    # U8: the witness normalisation.
    ("U8-both-ends", "witness", " \n a  b \n "),
    ("U8-crlf-ends", "witness", "\r\n\r\nx\r\n"),
    ("U8-cr-ends", "witness", "\rx\r"),
    ("U8-tabs-not-trimmed", "witness", "\tx\t"),
    ("U8-blank", "witness", " \n \r\n "),
    ("U8-empty", "witness", ""),
    ("U8-inner-lines-kept", "witness", "a\n\nb"),
    ("U8-no-break-space-not-trimmed", "witness", " \u00a0x\u00a0 "),
    ("U8-space-runs-inside", "witness", "  a   b  "),
)


def normalise_case(name, norm, string):
    base = match.normalise(string, norm)
    without = {}
    for step in match.NORM_STEPS:
        other = match.normalise(string, norm, step)
        if other != base:
            without[step] = text(other)
    expect = {"normalised": text(base)}
    if without:
        expect["without"] = without
    return {"name": name, "input": {"norm": norm, "text": text(string)}, "expect": expect}


def evidence_lists():
    """The evidence set's compare_norm and witness_norm, from rules/evidence.toml."""
    rs = reason.parse_toml((ROOT / "rules" / "evidence.toml").read_text(encoding="utf-8"))
    cs = reason.compile_set(rs)
    out = {}
    for norm, param in match.NORM_PARAMS.items():
        require(param in cs.params, f"rules/evidence.toml has {param}")
        kind, enum, values = cs.params[param]
        require(kind == "enum" and enum == "norm", f"{param} is an enum list over norm")
        out[norm] = sorted(values)
    return out


def steps_case(name, norm, steps):
    problems = [{"problem": p, "step": s} for p, s in match.check_steps(norm, steps)]
    return {"name": name, "input": {"norm": norm, "steps": list(steps)}, "expect": {"problems": problems}}


def build_normalise():
    cases = [normalise_case(*c) for c in NORMALISE]
    lists = evidence_lists()
    compare, witness = list(match.NORMS["compare"]), list(match.NORMS["witness"])
    cases += [
        steps_case("U9-evidence-set-compare", "compare", lists["compare"]),
        steps_case("U9-evidence-set-witness", "witness", lists["witness"]),
        steps_case("U9-in-run-order", "witness", witness),
        steps_case("U9-trim-in-compare", "compare", compare + ["trim-u0020-lf"]),
        steps_case("U9-no-collapse", "compare", ["crlf-and-cr-to-lf"]),
        steps_case("U9-witness-no-trim", "witness", compare),
        steps_case("U9-unknown", "compare", compare + ["nfc"]),
        steps_case("U9-name-in-capitals", "compare", ["CRLF-AND-CR-TO-LF", "collapse-u0020"]),
        steps_case("U9-repeated", "compare", compare + ["collapse-u0020"]),
        steps_case("U9-repeated-problems", "compare", compare + ["nfc", "nfc", "trim-u0020-lf", "trim-u0020-lf"]),
        steps_case("U9-empty", "witness", []),
        steps_case("U9-every-problem", "compare", ["casefold", "trim-u0020-lf", "collapse-u0020"]),
    ]
    require(not cases[len(NORMALISE)]["expect"]["problems"] and not cases[len(NORMALISE) + 1]["expect"]["problems"],
            "the evidence set's own lists are accepted")
    return envelope("sections 2.2 to 2.4", cases)


WITNESS = (
    ("U10-trimmed", "x", " x \n"),
    ("U10-crlf", "a\r\nb", "a\nb"),
    ("U10-lone-cr", "a\rb", "a\nb"),
    ("U10-space-run", "a  b", "a b"),
    ("U10-blank", "", " \n \r\n "),
    ("U10-same", "the same reply", "the same reply"),
    ("U10-mixed-ends", "\n \n hello\n \n", "hello"),
    ("U10-crlf-and-trim", "\r\n  first line\r\nsecond  \r\n", "first line\nsecond"),
    ("U11-letter", "abc", "abd"),
    ("U11-case", "Abc", "abc"),
    ("U11-tab-for-space", "a\tb", "a b"),
    ("U11-no-break-space-for-space", "a\u00a0b", "a b"),
    ("U11-nfc-nfd", "caf\u00e9", "cafe\u0301"),
    ("U11-trailing-tab", "x\t", "x"),
    ("U11-line-for-space", "a\nb", "a b"),
    ("U11-blank-line", "a\n\nb", "a\nb"),
    ("U11-leading-no-break-space", "\u00a0x", "x"),
)


def witness_case(name, a, b):
    base = match.witness_equal(a, b)
    without = {}
    for step in match.NORM_STEPS:
        other = match.witness_equal(a, b, step)
        if other != base:
            without[step] = other
    expect = {"equal": base}
    if without:
        expect["without"] = without
    return {"name": name, "input": {"a": text(a), "b": text(b)}, "expect": expect}


def build_witness():
    cases = [witness_case(*c) for c in WITNESS]
    for c in cases:
        want = c["name"].startswith("U10")
        require(c["expect"]["equal"] == want, f"{c['name']}: equal is {want}")
    return envelope("section 2.3", cases)


# ---------------------------------------------------------------------------
# citations.json


def synthetic_id(n):
    return hashlib.sha256(f"synthetic record {n}".encode()).hexdigest()


H1, H2 = synthetic_id(1), synthetic_id(2)
P = match.CITATION_PREFIX


def one_upper(h):
    """h with its first letter digit in upper case."""
    i = next(i for i, c in enumerate(h) if c in "abcdef")
    return h[:i] + h[i].upper() + h[i + 1:]


CITATIONS = (
    # U12: the exact form.
    ("U12-in-a-sentence", f"See {P}{H1}."),
    ("U12-alone", f"{P}{H1}"),
    ("U12-in-parentheses", f"({P}{H1})"),
    ("U12-in-a-link", f"[the note]({P}{H1})"),
    ("U12-in-angle-brackets", f"<{P}{H1}>"),
    ("U12-in-underscores", f"_{P}{H1}_"),
    ("U12-path-after", f"{P}{H1}/part"),
    ("U12-beside-other-scripts", f"\u898b\u3066{P}{H1}\u3002"),
    ("U12-on-its-own-line", f"Sources:\r\n{P}{H1}\r\n"),
    # U13: what is not a citation.
    ("U13-upper-case-hex", f"{P}{H1.upper()}"),
    ("U13-one-upper-case-digit", f"{P}{one_upper(H1)}"),
    ("U13-63-digits", f"{P}{H1[:63]} end"),
    ("U13-non-hex-letter", f"{P}{H1[:63]}g end"),
    ("U13-65-digits", f"{P}{H1}a"),
    ("U13-cut-short-at-end", f"see {P}{H1[:10]}"),
    ("U13-letter-after", f"{P}{H1}g"),
    ("U13-upper-case-letter-after", f"{P}{H1}G"),
    ("U13-digit-after", f"{P}{H1}7"),
    ("U13-letter-before", f"x{P}{H1}"),
    ("U13-upper-case-letter-before", f"X{P}{H1}"),
    ("U13-hyphen-before", f"my-{P}{H1}"),
    ("U13-plus-before", f"a+{P}{H1}"),
    ("U13-dot-before", f"a.{P}{H1}"),
    ("U13-scheme-in-capitals", f"RECORD://sha256:{H1}"),
    ("U13-algorithm-in-capitals", f"record://SHA256:{H1}"),
    ("U13-one-slash", f"record:/sha256:{H1}"),
    ("U13-other-algorithm", f"record://sha512:{H1}{H2}"),
    ("U13-no-algorithm", f"record://{H1}"),
    ("U13-bare-id", f"sha256:{H1}"),
    ("U13-space-inside", f"{P} {H1}"),
    ("U13-run-together", f"{P}{H1}{P}{H2}"),
    # U14: repeats and order.
    ("U14-repeated", f"{P}{H1} and again {P}{H1}"),
    ("U14-first-citation-order", f"{P}{H2}, then {P}{H1}, then {P}{H2}"),
    ("U14-comma-between", f"{P}{H1},{P}{H2}"),
    ("U14-none", "No citation here."),
)


def citation_case(name, reply):
    base = match.citations(reply)
    without = {}
    for rule in match.CITATION_RULES:
        other = match.citations(reply, rule)
        if other != base:
            without[rule] = other
    expect = {"cited": base}
    if without:
        expect["without"] = without
    return {"name": name, "input": {"reply": text(reply)}, "expect": expect}


def build_citations():
    cases = [citation_case(*c) for c in CITATIONS]
    for c in cases:
        cited = c["expect"]["cited"]
        require(len(cited) == len(set(cited)), f"{c['name']}: each id once")
        for cid in cited:
            require(re.fullmatch(r"sha256:[0-9a-f]{64}", cid), f"{c['name']}: {cid} is an id")
        if c["name"].startswith("U13"):
            require(cited == [], f"{c['name']}: no citation")
    return envelope("section 3", cases)


# ---------------------------------------------------------------------------
# text-view.json

T, J = "text", "json"
# (name, parts, words): words is the view's word count, written by hand,
# or None where the case is about the view alone.
VIEWS = (
    # U15: text parts.
    ("U15-one-text", [(T, "Hello there")], 2),
    ("U15-as-captured", [(T, "a  b\r\nc ")], 3),
    ("U15-two-texts", [(T, "first"), (T, "second")], 2),
    ("U15-empty-text-kept", [(T, ""), (T, "second")], 1),
    ("U15-no-parts", [], 0),
    ("U15-json-shaped-text", [(T, '{"key": "value"}')], 2),
    # U16: nested objects.
    ("U16-nested-object", [(J, '{"outer": {"inner": "deep value", "n": 3}, "label": "top"}')], 3),
    ("U16-keys-in-order", [(J, '{"b": "second key first", "a": {"z": "inner", "y": "last"}}')], 5),
    ("U16-array-of-objects", [(J, '[{"k": "v1"}, {"k": "v2"}]')], 2),
    # U17: arrays and literals.
    ("U17-array-of-numbers", [(J, "[1, 2, 3.5, -4e2, 0, 1E+3]")], 0),
    ("U17-nested-arrays", [(J, '["alpha", ["beta", ["gamma"]]]')], 3),
    ("U17-literals", [(J, '[true, false, null, "x"]')], 1),
    ("U17-numbers-beside-strings", [(J, '{"count": 12, "items": ["one", 2, "three"]}')], 2),
    # U18: escapes.
    ("U18-line-feed-escape", [(J, '{"text": "line one\\nline two"}')], 4),
    ("U18-latin-escape", [(J, '{"text": "caf\\u00e9 ol\\u00e9"}')], 2),
    ("U18-escape-in-capitals", [(J, '"\\u00C9T\\u00C9"')], 1),
    ("U18-surrogate-pair", [(J, '"\\ud83d\\ude00 smile"')], 1),
    ("U18-short-escapes", [(J, '"q\\" b\\\\ s\\/ t\\t f\\f b\\b r\\r"')], None),
    ("U18-crlf-escape-kept", [(J, '"a\\r\\nb"')], 2),
    ("U18-escaped-key", [(J, '{"k\\u0065y": "v"}')], 1),
    # U19: no string values.
    ("U19-number", [(J, "42")], 0),
    ("U19-true", [(J, "true")], 0),
    ("U19-null", [(J, "null")], 0),
    ("U19-empty-object", [(J, "{}")], 0),
    ("U19-empty-array", [(J, "[]")], 0),
    ("U19-empty-containers", [(J, '{"a": [], "b": {}, "c": [[], {}]}')], 0),
    ("U19-between-texts", [(T, "before"), (J, "[1, 2]"), (T, "after")], 2),
    # U20: a part declared JSON that does not parse, kept as its bytes.
    ("U20-trailing-comma", [(J, '{"a": "b",}')], None),
    ("U20-single-quotes", [(J, "{'a': 'b'}")], None),
    ("U20-unclosed", [(J, '{"a": "b"')], None),
    ("U20-byte-order-mark", [(J, '\ufeff{"a": "b"}')], None),
    ("U20-lone-high-surrogate", [(J, '"\\ud800"')], None),
    ("U20-lone-low-surrogate", [(J, '"\\udc00"')], None),
    ("U20-high-then-not-low", [(J, '"\\ud800\\u0041"')], None),
    ("U20-not-a-number", [(J, "[NaN]")], None),
    ("U20-infinity", [(J, "[Infinity]")], None),
    ("U20-comment", [(J, '{"a": "b"} // note')], None),
    ("U20-leading-zero", [(J, "[01]")], None),
    ("U20-two-values", [(J, '"a" "b"')], None),
    ("U20-bad-escape", [(J, '"\\x41"')], None),
    ("U20-raw-tab-in-string", [(J, '"a\tb"')], None),
    ("U20-raw-line-feed-in-string", [(J, '"a\nb"')], None),
    ("U20-empty", [(J, "")], 0),
    ("U20-only-whitespace", [(J, "   ")], 0),
    ("U20-form-feed", [(J, '[\f"a"]')], None),
    ("U20-no-break-space", [(J, '[\u00a0"a"]')], None),
    ("U20-bad-numbers", [(J, "[1.]")], None),
    ("U20-fraction-without-integer", [(J, "[.5]")], None),
    ("U20-plus-sign", [(J, "[+1]")], None),
    ("U20-bare-minus", [(J, "[-]")], None),
    ("U20-empty-exponent", [(J, "[1e]")], None),
    ("U20-missing-colon", [(J, '{"a" "b"}')], None),
    ("U20-number-key", [(J, '{1: "a"}')], None),
    ("U20-missing-comma", [(J, '["a" "b"]')], None),
    ("U20-stray-close", [(J, ']')], None),
    ("U20-wrong-close", [(J, '{"a": "b"]')], None),
    ("U20-array-trailing-comma", [(J, '["a",]')], None),
    ("U20-array-closed-by-brace", [(J, '["a"}')], None),
    ("U20-empty-array-closed-by-brace", [(J, "[}")], None),
    ("U20-empty-object-closed-by-bracket", [(J, "{]")], None),
    ("U20-lone-surrogate-in-key", [(J, '{"\\ud800": "v"}')], None),
    ("U20-short-literal", [(J, "tru")], None),
    ("U20-literal-in-capitals", [(J, "True")], None),
    ("U20-text-after", [(J, '["a"]x')], None),
    ("U20-unquoted-key", [(J, '{a: "b"}')], None),
    ("U20-backslash-at-end", [(J, '"abc\\')], None),
    # U21: a string of 150,000 characters.
    ("U21-long-string", [(J, built(('["', 1), ("word ", 30000), ('"]', 1)))], 30000),
    # U22: what parses however large or odd.
    ("U22-repeated-key", [(J, '{"k": "first", "k": "second"}')], 2),
    ("U22-deep-nesting", [(J, built(("[", 10000), ('"deep"', 1), ("]", 10000)))], 1),
    ("U22-huge-numbers", [(J, '[1e400, -1e-400, 123456789012345678901234567890, "kept"]')], 1),
    ("U22-every-whitespace", [(J, ' \t\r\n{ "a" :\t"b" ,\n"c":[ ] } \r\n')], 1),
    ("U22-top-level-string", [(J, '"just this"')], 2),
    ("U22-empty-strings", [(J, '["", "x", ""]')], 1),
    ("U22-empty-key-and-value", [(J, '{"": ""}')], 0),
    ("U22-raw-non-ascii", [(J, '"na\u00efve \u65e5\u672c \U0001f600"')], 3),
    ("U22-delete-character", [(J, '"a\x7fb"')], None),
    # U23: a turn's parts together.
    ("U23-tool-call-and-result", [(T, "Run the tests"), (J, '{"command": "cargo test", "cwd": "/tmp/x"}'),
                                  (J, '{"exit": 0, "stdout": "ok 12 passed"}')], 10),
    ("U23-unparsed-beside-parsed", [(J, '{"a": "kept"}'), (J, "{broken"), (T, "end")], 3),
)


def read_parts(parts):
    return [(p["form"], read_text(p["text"])) for p in parts]


def simple_words(view):
    """The word count of a view of ASCII letters, digits, spaces and line
    feeds only, where UAX #29's words are the runs of letters and digits;
    None for any other view."""
    if re.fullmatch(r"[A-Za-z0-9 \n]*", view):
        return len(re.findall(r"[A-Za-z0-9]+", view))
    return None


def view_case(name, parts, words):
    written = [{"form": f, "text": t if isinstance(t, dict) else text(t)} for f, t in parts]
    ps = read_parts(written)
    base = match.text_view(ps)
    expect = {"view": text(base)}
    if name == "U21-long-string":
        require(len(base) == 150000 and base == "word " * 30000, "U21: the view is the 150,000 characters")
        expect = {"view": built(("word ", 30000))}
    elif name == "U22-deep-nesting":
        require(base == "deep", "U22: the deep string is the view")
    without = {}
    for rule in match.VIEW_RULES:
        other = match.text_view(ps, rule)
        if other != base:
            require(name != "U21-long-string", "U21 changes under no rule")
            without[rule] = text(other)
    simple = simple_words(base)
    if words is not None:
        require(simple is None or simple == words, f"{name}: {words} words by hand, {simple} as runs")
        expect["word_count"] = str(words)
    if without:
        expect["without"] = without
    return {"name": name, "input": {"parts": written}, "expect": expect}


def build_view():
    cases = [view_case(*c) for c in VIEWS]
    for c in cases:
        n = c["name"]
        ps = read_parts(c["input"]["parts"])
        if n.startswith("U20"):
            require(all(f == J for f, _ in ps), f"{n}: JSON parts only")
            require(match.json_pieces(ps[0][1]) is None, f"{n}: does not parse")
            require(match.text_view(ps) == ps[0][1], f"{n}: kept as its bytes")
        if n.startswith(("U16", "U17", "U18", "U19", "U21", "U22")):
            require(all(match.json_pieces(t) is not None for f, t in ps if f == J), f"{n}: parses")
    return envelope("section 4", cases)


# ---------------------------------------------------------------------------
# Claims and properties


def random_text(rng, alphabet, n):
    return "".join(rng.choice(alphabet) for _ in range(rng.randrange(n)))


def properties(files):
    rng = random.Random(20261207)
    alphabet = ["a", "b", " ", " ", "\r", "\n", "\t", "\u00a0", "\u00e9", "e\u0301"]
    samples = [random_text(rng, alphabet, 24) for _ in range(2000)]
    samples += [read_text(c["input"]["text"]) for c in files["normalise.json"]["cases"] if "text" in c["input"]]
    for s in samples:
        c, w = match.normalise(s), match.normalise(s, "witness")
        require(match.normalise(c) == c and match.normalise(w, "witness") == w, f"{s!r}: idempotent")
        require("\r" not in c and "  " not in c, f"{s!r}: no CR and no two spaces")
        require(not w.startswith((" ", "\n")) and not w.endswith((" ", "\n")), f"{s!r}: trimmed")
        require(w == c.strip(" \n"), f"{s!r}: the witness form is the compare form trimmed")
        require(len(c.encode()) <= len(s.encode()), f"{s!r}: never longer")
    for _ in range(2000):
        a, b = random_text(rng, alphabet, 8), random_text(rng, alphabet, 8)
        eq = match.witness_equal(a, b)
        require(eq == match.witness_equal(b, a), "witness equality is symmetric")
        require(eq == (match.normalise(a, "witness") == match.normalise(b, "witness")), "equality of forms")
    words = ["alpha", "", "two words", "caf\u00e9", "\U0001f600", 'q"uote', "back\\slash", "line\nfeed", "\u0000"]
    for _ in range(2000):
        strings = [rng.choice(words) for _ in range(rng.randrange(6))]
        doc = json.dumps(strings, ensure_ascii=rng.random() < 0.5)
        require(match.text_view([(J, doc)]) == "\n".join(strings), f"{doc}: an array of strings gives them back")
        texts = [rng.choice(words) for _ in range(rng.randrange(4))]
        require(match.text_view([(T, t) for t in texts]) == "\n".join(texts), "text parts are joined")
    for _ in range(500):
        n = rng.randrange(4)
        ids = [rng.choice([H1, H2, synthetic_id(3)]) for _ in range(n)]
        reply = " ".join(f"{P}{h}" for h in ids)
        want = []
        for h in ids:
            if "sha256:" + h not in want:
                want.append("sha256:" + h)
        require(match.citations(reply) == want, "citations once each, in order")


def removal(files):
    """Every step, citation rule and view rule changes some case."""
    found = set()
    for f in files.values():
        for c in f["cases"]:
            found |= set(c.get("expect", {}).get("without", {}))
    for part in match.NORM_STEPS + match.CITATION_RULES + match.VIEW_RULES:
        require(part in found, f"removing {part} changes no case")


def errors(files):
    given = {p["problem"] for c in files["normalise.json"]["cases"] for p in c["expect"].get("problems", [])}
    for code in match.ERRORS:
        require(code in given, f"no case gives {code}")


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


SEAMS = {"NormStep::ALL": "Norm::without", "CitationRule::ALL": "citations_without",
         "ViewRule::ALL": "text_view_without"}


def rule_list(part):
    if part in match.NORM_STEPS:
        return "NormStep::ALL"
    if part in match.CITATION_RULES:
        return "CitationRule::ALL"
    return "ViewRule::ALL"


def contract_problems(markdown, files):
    out = []
    every = {c["name"]: c for f in files.values() for c in f["cases"]}
    rows = table_rows(markdown, "Step")
    if rows is None:
        out.append("no table headed Step (section 2.1)")
    elif [code(r[0]) for r in rows] != list(match.NORM_STEPS):
        out.append(f"section 2.1 lists {[code(r[0]) for r in rows]}; the steps are {list(match.NORM_STEPS)}")
    rows = table_rows(markdown, "Part")
    if rows is None:
        out.append("no table headed Part")
    else:
        parts = [code(r[0]) for r in rows]
        every_part = list(match.NORM_STEPS + match.CITATION_RULES + match.VIEW_RULES)
        if parts != every_part:
            out.append(f"the Part table lists {parts}; the reference's parts are {every_part}")
        for r in rows:
            part, enum, seam = code(r[0]), code(r[1]), code(r[2])
            case = every.get(code(r[3])) if len(r) > 3 else None
            want = rule_list(part)
            if enum != want or seam != SEAMS[want]:
                out.append(f"the Part table's {part}: {enum} and {seam}, not {want} and {SEAMS[want]}")
            if case is None or part not in case.get("expect", {}).get("without", {}):
                out.append(f"the Part table's {part}: removing it does not change {r[3] if len(r) > 3 else '?'}")
    rows = table_rows(markdown, "Code")
    if rows is None:
        out.append("no table headed Code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(match.ERRORS):
            out.append(f"the Code table lists {got}; the reference's ERRORS is {list(match.ERRORS)}")
        for r in rows:
            c = every.get(code(r[2])) if len(r) > 2 else None
            if c is None or code(r[0]) not in [p["problem"] for p in c.get("expect", {}).get("problems", [])]:
                out.append(f"the Code table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    for needle in (match.WORD_BREAK_SHA256, match.WORD_BREAK_URL, match.TEXT_VIEW_VERSION):
        if needle not in markdown:
            out.append(f"the contract does not name {needle}")
    return out


def build():
    try:
        files = {"word-break.json": build_word_break(), "words.json": build_words(),
                 "normalise.json": build_normalise(), "witness.json": build_witness(),
                 "citations.json": build_citations(), "text-view.json": build_view()}
        properties(files)
        removal(files)
        errors(files)
        return files
    except Failed as err:
        raise SystemExit(f"match: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "match", build, errors=match.ERRORS, decimal_members=DECIMALS,
                      contract_checks=contract_problems))
