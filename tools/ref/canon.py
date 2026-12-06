"""The writer of every vector file, and the canonical bytes behind ids.

Lifted from the codes-and-walks spike (tools/make_codes_walks_vectors.py,
`canonical` and `dump`), which keeps its own copy so that its vectors never
change under it. tools/ref/tests/test_canon.py checks the two agree byte for
byte on every file the spike writes.

    layout(value)     the file layout: two-space indent, members in the order
                      the generator built them, a final newline
    dumps(value)      check(value), then layout(value): what generators write
    canonical(value)  RFC 8785 bytes, members sorted, no whitespace
    digest(value)     "sha256:" + hex of the canonical bytes, as CER's
                      canon::digest gives it
    loads(text)       a JSON parse that reports duplicate members and
                      refuses NaN and the infinities

The checks are explicit, never `assert`, so `python3 -O` keeps them.
"""

import hashlib
import json
import re

# Integers that every JSON reader, JavaScript's included, holds exactly.
SAFE_INT = 2 ** 53 - 1

PRINTABLE = re.compile(r"[ -~]*")
# The spike's canonical form also leaves out the quote and the backslash.
CANONICAL_TEXT = re.compile(r'[ !#-\[\]-~]*')


class CanonError(ValueError):
    """A value the writer refuses, with the path to it."""

    def __init__(self, where, what):
        super().__init__(f"{where}: {what}")
        self.where = where
        self.what = what


def _walk(value, where, text_re, text_what):
    if isinstance(value, str):
        if not text_re.fullmatch(value):
            raise CanonError(where, text_what)
    elif isinstance(value, bool) or value is None:
        pass
    elif isinstance(value, int):
        if abs(value) > SAFE_INT:
            raise CanonError(where, "an integer beyond 2^53 - 1")
    elif isinstance(value, list):
        for i, item in enumerate(value):
            _walk(item, f"{where}[{i}]", text_re, text_what)
    elif isinstance(value, dict):
        for key, item in value.items():
            if not isinstance(key, str) or not text_re.fullmatch(key):
                raise CanonError(where, "a member name: " + text_what)
            _walk(item, f"{where}.{key}", text_re, text_what)
    else:
        raise CanonError(where, f"a {type(value).__name__}, which this writer does not take")


def check(value):
    """Refuse what a vector file may not hold: text that is not printable
    ASCII, integers beyond 2^53 - 1, floats and non-JSON values."""
    _walk(value, "$", PRINTABLE, "text that is not printable ASCII")


def layout(value):
    """The spike's file layout, with no checks."""
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def dumps(value):
    """The text of a vector file: checked, then laid out."""
    check(value)
    return layout(value)


def canonical(value):
    """RFC 8785 bytes for strings, integers, booleans, null, arrays and
    objects whose text is printable ASCII without a quote or backslash. For
    such values json.dumps with sorted keys and no spaces is exactly RFC
    8785, which is why the text is held to that range."""
    _walk(value, "$", CANONICAL_TEXT, "text that is not printable ASCII, or holds a quote or backslash")
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def sha256_hex(data):
    """"sha256:" + hex(sha256(data))."""
    return "sha256:" + hashlib.sha256(data).hexdigest()


def digest(value):
    """"sha256:" + hex(sha256(canonical(value)))."""
    return sha256_hex(canonical(value))


def loads(text):
    """Parse JSON text. Returns (value, duplicates): duplicates lists each
    member name that appeared twice in one object, which json.loads alone
    would drop silently. NaN and the infinities raise ValueError."""
    dups = []

    def pairs(items):
        out = {}
        for key, item in items:
            if key in out:
                dups.append(key)
            out[key] = item
        return out

    def constant(name):
        raise ValueError(f"{name} is not JSON")

    value = json.loads(text, object_pairs_hook=pairs, parse_constant=constant)
    return value, dups
