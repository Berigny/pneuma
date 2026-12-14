"""The declared grammar for the secret screen (docs/contracts/screen.md).

Standard library only. The functions here are the first implementation of the
six classes, the placeholder exclusions, scan order, redaction to a fixed point
(at most 3 passes), leftovers with looser lengths, and scan_without.
"""

from __future__ import annotations

import re
from collections import namedtuple
from enum import Enum

# Screen v2 (contract section 5): v1's six classes, with JSON string values
# decoded, secret names matched without case and inside quotes, indented
# private-key blocks, and provider keys up to 256 bytes.
VERSION = 2


class Class(Enum):
    PrivateKey = "private-key"
    ProviderKey = "provider-key"
    UrlUserinfo = "url-userinfo"
    Bearer = "bearer"
    Jwt = "jwt"
    SecretAssign = "secret-assign"

    @classmethod
    def from_name(cls, name: str) -> Class | None:
        for c in cls.ALL:
            if c.value == name:
                return c
        return None


Class.ALL = tuple(Class)


class Pattern(Enum):
    PrivateKey = "private-key"
    ProviderKey = "provider-key"
    UrlUserinfo = "url-userinfo"
    Bearer = "bearer"
    Jwt = "jwt"
    SecretAssign = "secret-assign"
    All = "all"

    def class_(self) -> Class | None:
        return Class.from_name(self.value)


Pattern.ALL = tuple(Pattern)


Hit = namedtuple("Hit", ["class_", "start", "end"])


# ---------------------------------------------------------------------------
# Character sets and constants

# A header line begins with `-----BEGIN ` and ends with ` PRIVATE KEY-----`
# (contract 1.1), so every kind of private key is caught, `ENCRYPTED` too.
_HEADER_START = b"-----BEGIN "
_KEY_END = b" PRIVATE KEY-----"

_PROVIDER_PREFIXES = (b"sk-", b"sk-proj-")
_PROVIDER_CHARS = set(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-")
_PROVIDER_MIN = 32
_PROVIDER_MAX = 256

_URL_SCHEMES = (b"http://", b"https://", b"ftp://", b"ftps://", b"ssh://", b"git://", b"sftp://")
_URL_PASSWORD_FORBIDDEN = set(b"@/ \t\n\r\f\v")

_BEARER_LITERALS = (
    b"Authorization: Bearer ",
    b"Authorization: Basic ",
    b"Bearer ",
    b"Basic ",
)
_BEARER_CHARS = set(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=_-")
_BEARER_MIN = 8
_BEARER_MAX = 1024

_JWT_CHARS = set(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-")
_JWT_MIN = 30

_SECRET_NAMES = (b"key", b"token", b"secret", b"password")
_SECRET_VALUE_CHARS = set(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_!@#$%^&*+-/=.~")
_SECRET_VALUE_MIN = 8
_QUOTES = (ord('"'), ord("'"))

_DUMMY_WORDS = {b"example", b"dummy", b"test", b"fake", b"sample", b"placeholder", b"redacted"}

_LEFT_PROVIDER_MIN = 20
_LEFT_PROVIDER_MAX = 512
_LEFT_BEARER_MIN = 4
_LEFT_BEARER_MAX = 2048
_LEFT_JWT_MIN = 20
_LEFT_JWT_MAX = 2048
_LEFT_SECRET_VALUE_MAX = 2048
_LEFT_SECRET_VALUE_MIN = 4


# ---------------------------------------------------------------------------
# Placeholders


def _is_shell_variable(b: bytes, start: int, end: int) -> bool:
    """A $ followed by [A-Za-z0-9_]."""
    if end - start < 2:
        return False
    if b[start] != ord("$"):
        return False
    for i in range(start + 1, end):
        c = b[i]
        if not (c == ord("_") or (ord("0") <= c <= ord("9")) or (ord("A") <= c <= ord("Z")) or (ord("a") <= c <= ord("z"))):
            return False
    return True


def _is_angle_placeholder(b: bytes, start: int, end: int) -> bool:
    """A <...> with no whitespace or > inside."""
    if end - start < 3:
        return False
    if b[start] != ord("<") or b[end - 1] != ord(">"):
        return False
    for i in range(start + 1, end - 1):
        c = b[i]
        if c == ord(">") or c == ord(" ") or c < 0x20 or c > 0x7E:
            return False
    return True


def _is_dummy_word(b: bytes, start: int, end: int) -> bool:
    return bytes(b[start:end]) in _DUMMY_WORDS


def _is_placeholder(b: bytes, start: int, end: int) -> bool:
    return (
        _is_shell_variable(b, start, end)
        or _is_angle_placeholder(b, start, end)
        or _is_dummy_word(b, start, end)
    )


# ---------------------------------------------------------------------------
# Line handling


def _line_start(b: bytes, at: int) -> int:
    """Byte offset of the start of the line containing `at`."""
    i = at
    while i > 0 and b[i - 1] not in (ord("\n"), ord("\r")):
        i -= 1
    return i


def _line_end(b: bytes, at: int) -> int:
    """Byte offset just past the end of the line containing `at`."""
    i = at
    n = len(b)
    while i < n and b[i] not in (ord("\n"), ord("\r")):
        i += 1
    while i < n and b[i] in (ord("\n"), ord("\r")):
        i += 1
    return i


def _blanks(line: bytes) -> int:
    """The number of blanks (space and tab) that begin `line`: an indented
    private-key block's header and footer lines may have them."""
    return len(line) - len(line.lstrip(b" \t"))


def _find_footer(b: bytes, start: int) -> int:
    """Return the start, past its leading blanks, of the next private-key
    footer line at or after `start`: a line that begins, after any blanks,
    with -----END and ends with PRIVATE KEY-----. Other -----END lines are
    not footers."""
    i = start
    n = len(b)
    while i < n:
        ls = _line_start(b, i)
        le = _line_end(b, ls)
        bare = b[ls:le].rstrip(b"\r\n")
        at = _blanks(bare)
        if bare[at:].startswith(b"-----END ") and bare.endswith(_KEY_END):
            return ls + at
        i = le
    return -1


# ---------------------------------------------------------------------------
# Class scanners


def _scan_private_key(b: bytes, loose: bool = False) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        matched = None
        ls = _line_start(b, i)
        line_end = _line_end(b, ls)
        line = b[ls:line_end]
        bare = line.rstrip(b"\r\n")
        at = _blanks(bare)
        if bare[at:].startswith(_HEADER_START) and bare.endswith(_KEY_END):
            matched = bare[at:]
            # The hit starts past the blanks, so an indented block keeps them.
            i = ls + at
        if matched is None:
            i = line_end
            continue

        start = i
        after_header = _line_end(b, start)
        if loose:
            # In loose mode any private-key header line is a leftover hit.
            end = line_end
            i = line_end
            hits.append(Hit(Class.PrivateKey, start, end))
            continue

        footer_prefix = b"-----END " + matched[len(b"-----BEGIN "):]
        # Search for the next footer line after the header: one that begins
        # with -----END and ends with PRIVATE KEY----- (contract 1.1).
        footer_pos = _find_footer(b, after_header)
        if footer_pos == -1:
            # No footer at all: the contract says run to the end.
            end = n
            i = n
        else:
            footer_line_end = _line_end(b, footer_pos)
            footer_line = b[footer_pos:footer_line_end].rstrip(b"\r\n")
            # The footer names the same kind of key as the header (contract 1.1).
            if footer_line != footer_prefix:
                # A mismatched footer refuses the block; go on from the line
                # after its header, so a header between the two starts a
                # block of its own.
                i = after_header
                continue
            end = footer_line_end
            i = end
        hits.append(Hit(Class.PrivateKey, start, end))
    return hits


def _scan_provider_key(b: bytes, pmin: int, pmax: int) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        found = False
        for prefix in _PROVIDER_PREFIXES:
            if b[i:].startswith(prefix):
                j = i + len(prefix)
                while j < n and b[j] in _PROVIDER_CHARS:
                    j += 1
                total = j - i
                # No placeholder fits the body's characters at this length, so
                # none is checked (contract 2.1).
                if pmin <= total <= pmax:
                    hits.append(Hit(Class.ProviderKey, i, j))
                i = j
                found = True
                break
        if not found:
            i += 1
    return hits


_AT_OR_SLASH = re.compile(rb"[@/]")


def _scan_url_userinfo(b: bytes) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        scheme_len = 0
        for scheme in _URL_SCHEMES:
            if b[i:].startswith(scheme):
                scheme_len = len(scheme)
                break
        if scheme_len == 0:
            i += 1
            continue
        # The userinfo ends at the next @ and holds no /: stop at whichever
        # comes first, which keeps the scan linear. With neither left, no
        # later URL can hit.
        stop = _AT_OR_SLASH.search(b, i + scheme_len)
        if stop is None:
            break
        at = stop.start()
        if b[at] == ord("/"):
            i += 1
            continue
        userinfo_start = i + scheme_len
        userinfo_end = at
        userinfo = b[userinfo_start:userinfo_end]
        # The first colon separates a non-empty username and password; a
        # later colon is part of the password (contract 1.3).
        colon = userinfo.find(b":")
        if colon == -1 or colon == 0 or colon == len(userinfo) - 1:
            i += 1
            continue
        # No forbidden byte in the password.
        password = userinfo[colon + 1:]
        if any(c in _URL_PASSWORD_FORBIDDEN for c in password):
            i += 1
            continue
        if _is_placeholder(b, userinfo_start + colon + 1, userinfo_end):
            i += 1
            continue
        end = at + 1
        hits.append(Hit(Class.UrlUserinfo, i, end))
        i = end
    return hits


def _scan_bearer(b: bytes, vmin: int, vmax: int) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        matched = None
        for lit in _BEARER_LITERALS:
            if b[i:].startswith(lit):
                matched = lit
                break
        if matched is None:
            i += 1
            continue
        j = i + len(matched)
        start_val = j
        while j < n and b[j] in _BEARER_CHARS:
            j += 1
        val_len = j - start_val
        if vmin <= val_len <= vmax and not _is_placeholder(b, start_val, j):
            hits.append(Hit(Class.Bearer, i, j))
        i = j
    return hits


def _scan_jwt(b: bytes, jmin: int, jmax: int | None = None) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        if not b[i:].startswith(b"eyJ"):
            i += 1
            continue
        dot1 = -1
        dot2 = -1
        j = i + 3
        while j < n and b[j] in _JWT_CHARS:
            j += 1
        if j >= n or b[j] != ord("."):
            i += 1
            continue
        dot1 = j
        j += 1
        while j < n and b[j] in _JWT_CHARS:
            j += 1
        if j >= n or b[j] != ord("."):
            i += 1
            continue
        dot2 = j
        j += 1
        while j < n and b[j] in _JWT_CHARS:
            j += 1
        total = j - i
        if jmin <= total and (jmax is None or total <= jmax) and (dot1 - i) > 0 and (dot2 - dot1) > 1 and (j - dot2) > 1:
            hits.append(Hit(Class.Jwt, i, j))
        i = j
    return hits


def _scan_secret_assign(b: bytes, vmin: int, vmax: int | None = None) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        name = None
        for cand in _SECRET_NAMES:
            # A name matches in any case: DB_PASSWORD, Token (contract 1.6).
            if bytes(b[i:i + len(cand)]).lower() == cand:
                name = cand
                break
        if name is None:
            i += 1
            continue
        j = i + len(name)
        # The quote that closes a quoted name: "password": ...
        if j < n and b[j] in _QUOTES:
            j += 1
        # Optional spaces around = or :.
        while j < n and b[j] == ord(" "):
            j += 1
        if j >= n or b[j] not in (ord("="), ord(":")):
            i += 1
            continue
        j += 1
        while j < n and b[j] == ord(" "):
            j += 1
        # A quoted value's hit is the value alone, so the quotes around it
        # stay balanced and a JSON part stays JSON.
        quoted = j < n and b[j] in _QUOTES
        if quoted:
            j += 1
        val_start = j
        while j < n and b[j] in _SECRET_VALUE_CHARS:
            j += 1
        val_len = j - val_start
        if vmin <= val_len and (vmax is None or val_len <= vmax) and not _is_placeholder(b, val_start, j):
            hits.append(Hit(Class.SecretAssign, val_start if quoted else i, j))
        i = j
    return hits


_SCANNERS = {
    Class.PrivateKey: lambda b: _scan_private_key(b),
    Class.ProviderKey: lambda b: _scan_provider_key(b, _PROVIDER_MIN, _PROVIDER_MAX),
    Class.UrlUserinfo: lambda b: _scan_url_userinfo(b),
    Class.Bearer: lambda b: _scan_bearer(b, _BEARER_MIN, _BEARER_MAX),
    Class.Jwt: lambda b: _scan_jwt(b, _JWT_MIN),
    Class.SecretAssign: lambda b: _scan_secret_assign(b, _SECRET_VALUE_MIN),
}

# The looser ranges of leftovers (contract 3.2).
_LEFT_SCANNERS = {
    Class.PrivateKey: lambda b: _scan_private_key(b, loose=True),
    Class.ProviderKey: lambda b: _scan_provider_key(b, _LEFT_PROVIDER_MIN, _LEFT_PROVIDER_MAX),
    Class.UrlUserinfo: lambda b: _scan_url_userinfo(b),
    Class.Bearer: lambda b: _scan_bearer(b, _LEFT_BEARER_MIN, _LEFT_BEARER_MAX),
    Class.Jwt: lambda b: _scan_jwt(b, _LEFT_JWT_MIN, _LEFT_JWT_MAX),
    Class.SecretAssign: lambda b: _scan_secret_assign(b, _LEFT_SECRET_VALUE_MIN, _LEFT_SECRET_VALUE_MAX),
}


# ---------------------------------------------------------------------------
# JSON strings (contract 1.8)

_SIMPLE_ESCAPES = {ord('"'): b'"', ord("\\"): b"\\", ord("/"): b"/", ord("b"): b"\x08",
                   ord("f"): b"\x0c", ord("n"): b"\n", ord("r"): b"\r", ord("t"): b"\t"}
_HEX = set(b"0123456789abcdefABCDEF")


def _unit_at(b: bytes, at: int) -> int | None:
    """The code unit of a \\uXXXX escape at `at`, if one is there."""
    e = b[at:at + 6]
    if len(e) < 6 or e[0] != ord("\\") or e[1] != ord("u") or not all(c in _HEX for c in e[2:]):
        return None
    return int(bytes(e[2:]), 16)


def _escape_at(b: bytes, at: int):
    """One escape at `at` (a backslash): (the bytes it decodes to, its
    length), or None if it is not a JSON escape."""
    if at + 1 >= len(b):
        return None
    c = b[at + 1]
    if c in _SIMPLE_ESCAPES:
        return _SIMPLE_ESCAPES[c], 2
    if c != ord("u"):
        return None
    hi = _unit_at(b, at)
    if hi is None:
        return None
    if 0xD800 <= hi <= 0xDBFF:
        lo = _unit_at(b, at + 6)
        if lo is None or not 0xDC00 <= lo <= 0xDFFF:
            return None
        return chr(0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)).encode("utf-8"), 12
    if 0xDC00 <= hi <= 0xDFFF:
        return None
    return chr(hi).encode("utf-8"), 6


def _json_strings(b: bytes):
    """Every JSON string in `b`, left to right, as (value, spans): a ", then
    bytes other than ", \\ and those below U+0020, or JSON escapes, then a
    ". spans[k] is the range of the bytes that encode the value's byte k. A
    " that does not begin one is passed over, and the search goes on from
    the byte that ended it."""
    n = len(b)
    out = []
    i = 0
    while i < n:
        if b[i] != ord('"'):
            i += 1
            continue
        value, spans = bytearray(), []
        j = i + 1
        closed = False
        while j < n and b[j] >= 0x20:
            c = b[j]
            if c == ord('"'):
                closed = True
                break
            if c == ord("\\"):
                got = _escape_at(b, j)
                if got is None:
                    break
                dec, length = got
                for x in dec:
                    value.append(x)
                    spans.append((j, j + length))
                j += length
                continue
            value.append(c)
            spans.append((j, j + 1))
            j += 1
        if closed:
            if value:
                out.append((bytes(value), spans))
            i = j + 1
        else:
            i = j
    return out


# ---------------------------------------------------------------------------
# Public API


def _choose_hits(raw: list[Hit]) -> list[Hit]:
    """Sort by length (shortest first), then start, and skip overlaps.

    Shortest-first lets an inner secret be reported before the outer secret
    that contains it, so redacting the inner may leave the outer for the next
    pass.
    """
    raw = sorted(raw, key=lambda h: (h.end - h.start, h.start))
    out = []
    for h in raw:
        # Skip a hit only when it overlaps a chosen one, wherever that lies.
        if all(h.end <= o.start or h.start >= o.end for o in out):
            out.append(h)
    return out


def _scan_inner(b: bytes, classes: tuple[Class, ...], scanners=None) -> list[Hit]:
    """The hits of `classes` in `b`: those in its bytes as they stand, then
    those in each JSON string's decoded value, mapped back to the bytes that
    encode them (contract 1.8), with overlaps resolved (contract 1.7)."""
    scanners = scanners or _SCANNERS
    b = bytes(b)
    raw = []
    for c in classes:
        raw.extend(scanners[c](b))
    for value, spans in _json_strings(b):
        inner = []
        for c in classes:
            inner.extend(scanners[c](value))
        for h in _choose_hits(inner):
            raw.append(Hit(h.class_, spans[h.start][0], spans[h.end - 1][1]))
    return _choose_hits(raw)


def scan(b: bytes) -> list[Hit]:
    """Return every non-overlapping hit of the six classes."""
    return _scan_inner(b, Class.ALL)


def scan_without(b: bytes, p: Pattern) -> list[Hit]:
    """Return hits of every class except the one named by `p`; `Pattern.All`
    removes every class and returns an empty list."""
    if p is Pattern.All:
        return []
    c = p.class_()
    classes = tuple(x for x in Class.ALL if x is not c)
    return _scan_inner(b, classes)


def redact(b: bytes) -> dict:
    """Redact to a fixed point, at most 3 passes.

    Returns a dict with `bytes`, `counts` (Class -> int), `passes` and `fixed`.
    """
    current = bytearray(b)
    counts = {c: 0 for c in Class.ALL}
    passes = 0
    fixed = False
    for _ in range(3):
        hits = _scan_inner(current, Class.ALL)
        if not hits:
            fixed = True
            break
        passes += 1
        # Replace from the last start back, so earlier offsets stay valid.
        for h in sorted(hits, key=lambda h: h.start, reverse=True):
            label = f"[redacted:{h.class_.value}]".encode("ascii")
            counts[h.class_] += 1
            current[h.start:h.end] = label
    return {"bytes": bytes(current), "counts": counts, "passes": passes, "fixed": fixed}


def leftovers(b: bytes) -> dict[Class, int]:
    """Run the six classes with looser length ranges on `b` and return counts."""
    counts = {c: 0 for c in Class.ALL}
    for h in _scan_inner(b, Class.ALL, _LEFT_SCANNERS):
        counts[h.class_] += 1
    return counts
