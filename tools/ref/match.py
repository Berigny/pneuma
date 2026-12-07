"""The byte checks of pneuma-match, part 1, in Python (docs/contracts/match.md).

Standard library only. This is the reference that spikes/vectors/match/
comes from for the normalisations, citations and the text view; the crate
pneuma-match is the second implementation, and where the two disagree the
contract decides. Word boundaries have no Python here: Python's own Unicode
tables are another version than the crate's 17.0.0, so the vectors take
them from Unicode's published WordBreakTest.txt instead (section 1.4).
Section numbers below are the contract's.

    normalise(text, norm, without)      the compare and witness normalisations (2)
    check_steps(norm, names)            an evidence set's list of steps (2.4)
    citations(reply, without)           the ids a reply cites (3)
    json_pieces(text, keep)             a JSON part's pieces, or None (4.2)
    text_view(parts, without)           the text view of a record's parts (4)
    word_break_cases(text)              WordBreakTest.txt, read (1.4)

The JSON reader here is written apart from the crate's: it splits the text
into tokens with regular expressions and checks their order with a stack,
and decodes strings by hand, where the crate walks bytes and lets
serde_json decode. Every check is explicit, never `assert`, so
`python3 -O` keeps them.
"""

import re

# The steps of the two normalisations, in the order they run, as the
# evidence set names them (section 2.1).
NORM_STEPS = ("crlf-and-cr-to-lf", "collapse-u0020", "trim-u0020-lf")
NORMS = {"compare": NORM_STEPS[:2], "witness": NORM_STEPS}
NORM_PARAMS = {"compare": "compare_norm", "witness": "witness_norm"}
# Why a list of steps is refused (section 2.4), in the order of MatchError::ALL.
ERRORS = ("unknown-step", "step-not-applied", "step-not-named")

CITATION_PREFIX = "record://sha256:"
CITATION_RULES = ("lowercase-hex", "ends-after-the-id", "scheme-starts-here", "once-each")

FORMS = ("text", "json")
TEXT_VIEW_VERSION = "pneuma-text-view/0"
VIEW_RULES = ("keys-left-out", "numbers-left-out", "literals-left-out", "unescaped", "line-between-pieces",
              "bytes-if-unparsed")

# What the word-break file's first line must read, and the bytes it must
# hash to (section 1.4).
WORD_BREAK_FIRST_LINE = "# WordBreakTest-17.0.0.txt"
WORD_BREAK_SHA256 = "1de23a75f37904abc7d206239ee8d34f8fdf0fb4ab32a7174dfbabbde25419b2"
WORD_BREAK_URL = ("https://raw.githubusercontent.com/unicode-org/unicodetools/main/unicodetools/data/ucd/"
                  "17.0.0/auxiliary/WordBreakTest.txt")
UNICODE_VERSION = (17, 0, 0)

ASCII_LETTERS_DIGITS = frozenset("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789")
SCHEME = ASCII_LETTERS_DIGITS | frozenset("+-.")
LOWER_HEX = frozenset("0123456789abcdef")
ANY_HEX = LOWER_HEX | frozenset("ABCDEF")


class MatchFailure(ValueError):
    """A call outside what the contract defines."""


# ---------------------------------------------------------------------------
# Section 2: the normalisations


def normalise(text, norm="compare", without=None):
    """The text under the compare or witness normalisation, with the step
    `without` left out if given (section 2)."""
    if norm not in NORMS:
        raise MatchFailure(f"no normalisation {norm!r}")
    if without is not None and without not in NORM_STEPS:
        raise MatchFailure(f"no step {without!r}")
    steps = [s for s in NORMS[norm] if s != without]
    if "crlf-and-cr-to-lf" in steps:
        text = text.replace("\r\n", "\n").replace("\r", "\n")
    if "collapse-u0020" in steps:
        text = re.sub("  +", " ", text)
    if "trim-u0020-lf" in steps:
        text = text.strip(" \n")
    return text


def witness_equal(a, b, without=None):
    """Whether two texts are equal after the witness normalisation (2.3)."""
    return normalise(a, "witness", without) == normalise(b, "witness", without)


def check_steps(norm, names):
    """The problems with an evidence set's list of steps for `norm`, as
    [(problem, step)]: each name once in list order, then each step not
    named in the order of NORM_STEPS (section 2.4). Empty when accepted."""
    out, seen = [], []
    for name in names:
        if name in seen:
            continue
        seen.append(name)
        if name not in NORM_STEPS:
            out.append(("unknown-step", name))
        elif name not in NORMS[norm]:
            out.append(("step-not-applied", name))
    for step in NORMS[norm]:
        if step not in seen:
            out.append(("step-not-named", step))
    return out


# ---------------------------------------------------------------------------
# Section 3: citations


def citations(reply, without=None):
    """The ids the reply cites, `sha256:<hex>`, in the order of their first
    citation, with the rule `without` left out if given (section 3)."""
    if without is not None and without not in CITATION_RULES:
        raise MatchFailure(f"no citation rule {without!r}")
    on = {r for r in CITATION_RULES if r != without}
    digits = LOWER_HEX if "lowercase-hex" in on else ANY_HEX
    out = []
    seen = set()  # beside the list, so many distinct ids cost no more than a pass
    at = reply.find(CITATION_PREFIX)
    while at >= 0:
        nxt = reply.find(CITATION_PREFIX, at + len(CITATION_PREFIX))
        start = at + len(CITATION_PREFIX)
        hexed = reply[start:start + 64]
        after = reply[start + 64:start + 65]
        ok = len(hexed) == 64 and all(c in digits for c in hexed)
        if "scheme-starts-here" in on and at > 0 and reply[at - 1] in SCHEME:
            ok = False
        if "ends-after-the-id" in on and after in ASCII_LETTERS_DIGITS:
            ok = False
        cited = "sha256:" + hexed
        if ok and not ("once-each" in on and cited in seen):
            out.append(cited)
            seen.add(cited)
        at = nxt
    return out


# ---------------------------------------------------------------------------
# Section 4: the text view

# A JSON text's tokens (RFC 8259, section 2), whitespace between them. A
# string is a quote, then characters that are no quote, backslash or
# control character, or a backslash and any character, then a quote; its
# escapes are checked when it is decoded. [0-9] is ASCII only.
_TOKEN = re.compile(r"""
    [ \t\n\r]*
    (?:
      (?P<punct>[{}\[\]:,])
    | (?P<string>"(?:[^"\\\x00-\x1f]|\\[\s\S])*")
    | (?P<number>-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)
    | (?P<literal>true|false|null)
    )""", re.VERBOSE)
_WHITESPACE = re.compile(r"[ \t\n\r]*")
_ESCAPES = {'"': '"', "\\": "\\", "/": "/", "b": "\b", "f": "\f", "n": "\n", "r": "\r", "t": "\t"}


def _tokens(text):
    """(kind, text) for each token, or None when some text is no token."""
    out, at = [], 0
    while True:
        m = _TOKEN.match(text, at)
        if m is None:
            end = _WHITESPACE.match(text, at).end()
            return out if end == len(text) else None
        kind = m.lastgroup
        out.append((kind, m.group(kind)))
        at = m.end()


def _hex4(body, i):
    quad = body[i:i + 4]
    if len(quad) != 4 or any(c not in ANY_HEX for c in quad):
        return None
    return int(quad, 16)


def decode_string(token):
    """A string token's characters, or None when an escape is not RFC
    8259's or a surrogate escape stands outside a pair (section 4.2)."""
    body = token[1:-1]
    out, i = [], 0
    while i < len(body):
        c = body[i]
        if c != "\\":
            out.append(c)
            i += 1
            continue
        e = body[i + 1]
        if e in _ESCAPES:
            out.append(_ESCAPES[e])
            i += 2
            continue
        if e != "u":
            return None
        cp = _hex4(body, i + 2)
        i += 6
        if cp is None or 0xDC00 <= cp <= 0xDFFF:
            return None
        if 0xD800 <= cp <= 0xDBFF:
            low = _hex4(body, i + 2) if body[i:i + 2] == "\\u" else None
            if low is None or not 0xDC00 <= low <= 0xDFFF:
                return None
            cp = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00)
            i += 6
        out.append(chr(cp))
    return "".join(out)


def json_pieces(text, keep=()):
    """A JSON part's pieces in document order (section 4.2): its string
    values, decoded, and what `keep` adds of "keys", "numbers", "literals"
    and "raw" (strings as written between their quotes); or None when the
    text is not one JSON value with only whitespace around it."""
    tokens = _tokens(text)
    if tokens is None:
        return None
    out, stack, expect = [], [], "value"

    def string_piece(token):
        decoded = decode_string(token)
        if decoded is None:
            return None
        return token[1:-1] if "raw" in keep else decoded

    for kind, token in tokens:
        if expect in ("value", "value-or-close"):
            if expect == "value-or-close" and token == "]":
                stack.pop()
            elif token in ("{", "["):
                stack.append(token)
                expect = "key-or-close" if token == "{" else "value-or-close"
                continue
            elif kind == "string":
                piece = string_piece(token)
                if piece is None:
                    return None
                out.append(piece)
            elif kind == "number":
                if "numbers" in keep:
                    out.append(token)
            elif kind == "literal":
                if "literals" in keep:
                    out.append(token)
            else:
                return None
        elif expect in ("key", "key-or-close"):
            if expect == "key-or-close" and token == "}":
                stack.pop()
            elif kind == "string":
                piece = string_piece(token)
                if piece is None:
                    return None
                if "keys" in keep:
                    out.append(piece)
                expect = "colon"
                continue
            else:
                return None
        elif expect == "colon":
            if token != ":":
                return None
            expect = "value"
            continue
        elif expect == "comma-or-close":
            closer = "}" if stack[-1] == "{" else "]"
            if token == ",":
                expect = "key" if stack[-1] == "{" else "value"
                continue
            if token != closer:
                return None
            stack.pop()
        else:
            return None
        expect = "comma-or-close" if stack else "end"
    return out if expect == "end" else None


def text_view(parts, without=None):
    """The text view of [(form, text)] (section 4), with the rule `without`
    left out if given."""
    if without is not None and without not in VIEW_RULES:
        raise MatchFailure(f"no view rule {without!r}")
    keep = {"keys-left-out": "keys", "numbers-left-out": "numbers", "literals-left-out": "literals",
            "unescaped": "raw"}
    kept = (keep[without],) if without in keep else ()
    pieces = []
    for form, text in parts:
        if form == "text":
            pieces.append(text)
        elif form == "json":
            found = json_pieces(text, kept)
            if found is not None:
                pieces += found
            elif without != "bytes-if-unparsed":
                pieces.append(text)
        else:
            raise MatchFailure(f"no form {form!r}")
    return ("" if without == "line-between-pieces" else "\n").join(pieces)


# ---------------------------------------------------------------------------
# Section 1.4: Unicode's word-break test file


def word_break_cases(text):
    """[(line number, string, [break offsets in UTF-8 bytes])] for each test
    line of WordBreakTest.txt: hex code points, with a division sign where
    a boundary is and a multiplication sign where none is. The comment
    after '#' is left out."""
    out = []
    for number, line in enumerate(text.split("\n"), 1):
        body = line.split("#", 1)[0].strip(" \t")
        if not body:
            continue
        string, breaks = "", []
        for item in body.split(" "):
            if item == "\u00f7":
                breaks.append(len(string.encode("utf-8")))
            elif item == "\u00d7":
                pass
            elif re.fullmatch(r"[0-9A-F]{4,6}", item):
                string += chr(int(item, 16))
            else:
                raise MatchFailure(f"line {number}: {item!r} is no code point or mark")
        out.append((number, string, breaks))
    return out
