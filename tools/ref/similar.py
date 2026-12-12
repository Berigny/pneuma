"""The integer test model of pneuma-similar, in Python (docs/contracts/similar.md).

Standard library only. This is the first implementation of the test model,
its exact hundredths, the search order and the index file; the crate
pneuma-similar is the second, and where the two disagree the contract
decides. Section numbers below are the contract's.

    ascii_words(text)                 the words of an ASCII text (1.2)
    words(text)                       the same, after the compare normalisation
    bucket(word)                      a word's bucket, 0 to 63 (1.3)
    entry_of_words(words, max_words)  the 64 counts of a list of words (1.3)
    entry(text, max_words)            the 64 counts of an ASCII text (1.3)
    hundredths(a, b)                  exact hundredths of two entries (2)
    search(entries, q, floor, limit)  the ordered list (3)
    version(max_words)                the model's version text (1.4)
    index_bytes(version, entries)     the index file (5.2)

Python's own Unicode tables are another version than the crate's 17.0.0,
so this reference splits words only in ASCII text, by the ASCII rows of
UAX #29's default rules; the generator checks it against every ASCII test
line of Unicode's WordBreakTest.txt, and gives the words of other text by
hand. Every check is explicit, never `assert`, so `python3 -O` keeps them.
"""

import hashlib
import math

from . import match

# The fixed label hashed before each word (section 1.3).
LABEL = b"pneuma-similar-test/1"
BUCKETS = 64
# The most words one entry may hold, and the default of the test model
# (section 1.5): 2^24, so every product of section 2 fits in 128 bits.
MAX_WORDS = 1 << 24
UNICODE = "17.0.0"
# The first line of an index file (section 5.2).
INDEX_HEADER = "pneuma-similar-index/1"
# The model's error codes, as ModelError::ALL names them (section 1.6).
MODEL_ERRORS = ("too-many-words", "unavailable")
# The notices of a query (section 4).
NOTICES = ("model-failed", "model-changed")
# The default limit of inferred[] (section 3).
LIMIT = 5


class ModelFailure(ValueError):
    """The model cannot give an entry: `code` is one of MODEL_ERRORS."""

    def __init__(self, code):
        super().__init__(code)
        self.code = code


# ---------------------------------------------------------------------------
# Section 1.2: words of ASCII text, by UAX #29's ASCII rows

def _class(c):
    """The Word_Break property of an ASCII character at Unicode 17.0.0."""
    if "A" <= c <= "Z" or "a" <= c <= "z":
        return "ALetter"
    if "0" <= c <= "9":
        return "Numeric"
    return {
        "\r": "CR",
        "\n": "LF",
        "\x0b": "Newline",
        "\x0c": "Newline",
        " ": "WSegSpace",
        "'": "Single_Quote",
        '"': "Double_Quote",
        ".": "MidNumLet",
        ":": "MidLetter",
        ",": "MidNum",
        ";": "MidNum",
        "_": "ExtendNumLet",
    }.get(c, "Other")


_MID_LETTER = ("MidLetter", "MidNumLet", "Single_Quote")
_MID_NUM = ("MidNum", "MidNumLet", "Single_Quote")


def _breaks_between(classes, i):
    """Whether UAX #29 breaks between classes[i - 1] and classes[i]. No
    ASCII character is Extend, Format, ZWJ, Katakana, Hebrew_Letter or
    Regional_Indicator, so rules WB3c, WB4, WB7a-WB7c, WB13 and WB15-WB16
    never apply."""
    before, after = classes[i - 1], classes[i]
    ahead = classes[i + 1] if i + 1 < len(classes) else None
    behind = classes[i - 2] if i >= 2 else None
    if before == "CR" and after == "LF":  # WB3
        return False
    if before in ("CR", "LF", "Newline") or after in ("CR", "LF", "Newline"):  # WB3a, WB3b
        return True
    if before == "WSegSpace" and after == "WSegSpace":  # WB3d
        return False
    if before == "ALetter" and after == "ALetter":  # WB5
        return False
    if before == "ALetter" and after in _MID_LETTER and ahead == "ALetter":  # WB6
        return False
    if behind == "ALetter" and before in _MID_LETTER and after == "ALetter":  # WB7
        return False
    if before in ("Numeric", "ALetter") and after in ("Numeric", "ALetter") and "Numeric" in (before, after):
        return False  # WB8, WB9, WB10
    if behind == "Numeric" and before in _MID_NUM and after == "Numeric":  # WB11
        return False
    if before == "Numeric" and after in _MID_NUM and ahead == "Numeric":  # WB12
        return False
    if before in ("ALetter", "Numeric", "ExtendNumLet") and after == "ExtendNumLet":  # WB13a
        return False
    if before == "ExtendNumLet" and after in ("ALetter", "Numeric"):  # WB13b
        return False
    return True  # WB999


def ascii_breaks(text):
    """Every word boundary of an ASCII text, as offsets: 0, each break, and
    the text's length; an empty text has the one boundary 0."""
    if not text.isascii():
        raise ValueError("the reference splits only ASCII text into words")
    classes = [_class(c) for c in text]
    out = [0]
    for i in range(1, len(text)):
        if _breaks_between(classes, i):
            out.append(i)
    if text:
        out.append(len(text))
    return out


def ascii_words(text):
    """The words of an ASCII text, in order: the segments between two
    neighbouring boundaries that hold a letter or a digit (section 1.2)."""
    b = ascii_breaks(text)
    segments = [text[s:e] for s, e in zip(b, b[1:])]
    return [s for s in segments if any(c.isascii() and c.isalnum() for c in s)]


def words(text):
    """The words the test model counts: those of the compare normalisation
    of the text (section 1.2)."""
    return ascii_words(match.normalise(text, "compare"))


# ---------------------------------------------------------------------------
# Section 1.3: buckets and entries

def bucket(word):
    """SHA-256 of the label, a zero byte and the word's UTF-8 bytes, read
    as a big-endian number, modulo 64: the low six bits of its last byte."""
    digest = hashlib.sha256(LABEL + b"\x00" + word.encode("utf-8")).digest()
    return int.from_bytes(digest, "big") % BUCKETS


def entry_of_words(ws, max_words=MAX_WORDS):
    """The 64 counts of a list of words, or ModelFailure("too-many-words")
    when there are more than max_words."""
    if len(ws) > max_words:
        raise ModelFailure("too-many-words")
    counts = [0] * BUCKETS
    for w in ws:
        counts[bucket(w)] += 1
    return counts


def entry(text, max_words=MAX_WORDS):
    """The 64 counts of an ASCII text."""
    return entry_of_words(words(text), max_words)


def version(max_words=MAX_WORDS):
    """The test model's version text: the model, the Unicode version of its
    words and its settings (section 1.4)."""
    if not 0 <= max_words <= MAX_WORDS:
        raise ValueError("max_words lies in 0 to 2^24")
    return f"pneuma-similar-test/1 unicode={UNICODE} buckets={BUCKETS} max-words={max_words}"


def version_hash(text):
    """The folder name of a model's indexes: the lowercase hex SHA-256 of
    its version text (section 5.1)."""
    return hashlib.sha256(text.encode("ascii")).hexdigest()


# ---------------------------------------------------------------------------
# Section 2: exact hundredths

def _sums(a, b):
    n = max(len(a), len(b))
    a = list(a) + [0] * (n - len(a))
    b = list(b) + [0] * (n - len(b))
    dot = sum(x * y for x, y in zip(a, b))
    return dot, sum(x * x for x in a), sum(y * y for y in b)


def hundredths(a, b):
    """The largest h in 0 to 100 with h^2 |a|^2 |b|^2 <= 10,000 (a.b)^2,
    and 0 when either entry has no words (section 2)."""
    dot, aa, bb = _sums(a, b)
    if aa == 0 or bb == 0:
        return 0
    return math.isqrt(10_000 * dot * dot // (aa * bb))


def hundredths_by_search(a, b):
    """The same, by trying every h from 100 down: the contract's words
    taken literally, to check hundredths()."""
    dot, aa, bb = _sums(a, b)
    if aa == 0 or bb == 0:
        return 0
    for h in range(100, -1, -1):
        if h * h * aa * bb <= 10_000 * dot * dot:
            return h
    raise ValueError("no h in 0 to 100")


# ---------------------------------------------------------------------------
# Section 3: search

def search(entries, q, floor, limit):
    """[(record id, h)] for every entry with h at least floor, by h
    descending, then by record id ascending as bytes, at most limit."""
    scored = [(hundredths(q, e), rid) for rid, e in entries.items()]
    kept = [(h, rid) for h, rid in scored if h >= floor]
    kept.sort(key=lambda p: (-p[0], p[1].encode("utf-8")))
    return [(rid, h) for h, rid in kept[:limit]]


# ---------------------------------------------------------------------------
# Section 5.2: the index file

def valid_id(rid):
    """A record id the index holds: one or more bytes from ! to ~."""
    return bool(rid) and all("!" <= c <= "~" for c in rid)


def index_bytes(version_text, entries):
    """The index file: its header, the version text, then one line per
    entry in record-id order, the id and each count after a space; every
    line ends in LF."""
    lines = [INDEX_HEADER, version_text]
    for rid in sorted(entries, key=lambda r: r.encode("utf-8")):
        if not valid_id(rid):
            raise ValueError(f"{rid!r} is no record id the index holds")
        lines.append(" ".join([rid] + [str(c) for c in entries[rid]]))
    return ("\n".join(lines) + "\n").encode("ascii")
