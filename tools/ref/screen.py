"""The declared grammar for the secret screen (docs/contracts/screen.md).

Standard library only. The functions here are the first implementation of the
six classes, the placeholder exclusions, scan order, redaction to a fixed point
(at most 3 passes), leftovers with looser lengths, and scan_without.
"""

from __future__ import annotations

from collections import namedtuple
from enum import Enum

VERSION = 1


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

_PRIVATE_KEY_HEADERS = (
    b"-----BEGIN RSA PRIVATE KEY-----",
    b"-----BEGIN DSA PRIVATE KEY-----",
    b"-----BEGIN EC PRIVATE KEY-----",
    b"-----BEGIN OPENSSH PRIVATE KEY-----",
    b"-----BEGIN PRIVATE KEY-----",
)

_PROVIDER_PREFIXES = (b"sk-", b"sk-proj-")
_PROVIDER_CHARS = set(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-")
_PROVIDER_MIN = 32
_PROVIDER_MAX = 64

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
_SECRET_VALUE_MAX = 2048

_DUMMY_WORDS = {b"example", b"dummy", b"test", b"fake", b"sample", b"placeholder", b"redacted"}

_LEFT_PROVIDER_MIN = 20
_LEFT_PROVIDER_MAX = 128
_LEFT_BEARER_MIN = 4
_LEFT_BEARER_MAX = 2048
_LEFT_JWT_MIN = 20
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


def _find_line(b: bytes, start: int, prefix: bytes) -> int:
    """Return the start of the next line at or after `start` with `prefix`."""
    i = start
    n = len(b)
    while i < n:
        ls = _line_start(b, i)
        if b[ls:].startswith(prefix):
            return ls
        i = _line_end(b, ls)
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
        for header in _PRIVATE_KEY_HEADERS:
            if line.startswith(header):
                matched = header
                i = ls
                break
        if matched is None:
            i += 1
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
        # Search for any private-key footer line after the header.
        footer_pos = _find_line(b, after_header, b"-----END ")
        if footer_pos == -1:
            # No footer at all: the contract says run to the end.
            end = n
            i = n
        else:
            footer_line_end = _line_end(b, footer_pos)
            footer_line = b[footer_pos:footer_line_end].rstrip(b"\r\n")
            if not footer_line.startswith(footer_prefix) or not footer_line.endswith(b" PRIVATE KEY-----"):
                # A mismatched footer refuses the block.
                i = footer_line_end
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
                body = b[i + len(prefix):j]
                if pmin <= total <= pmax and not _is_placeholder(b, i + len(prefix), j) and bytes(body) not in _DUMMY_WORDS:
                    hits.append(Hit(Class.ProviderKey, i, j))
                i = j
                found = True
                break
        if not found:
            i += 1
    return hits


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
        at = b.find(b"@", i + scheme_len)
        if at == -1:
            i += 1
            continue
        userinfo_start = i + scheme_len
        userinfo_end = at
        userinfo = b[userinfo_start:userinfo_end]
        # Exactly one colon separating non-empty username and password.
        colon = userinfo.find(b":")
        if colon == -1 or colon == 0 or colon == len(userinfo) - 1:
            i += 1
            continue
        # No second colon and password has no forbidden bytes.
        if b"@" in userinfo or b"/" in userinfo:
            i += 1
            continue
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


def _scan_jwt(b: bytes, jmin: int, jmax: int = 2048) -> list[Hit]:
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
        if jmin <= total <= jmax and (dot1 - i) > 0 and (dot2 - dot1) > 1 and (j - dot2) > 1:
            hits.append(Hit(Class.Jwt, i, j))
        i = j
    return hits


def _scan_secret_assign(b: bytes, vmin: int, vmax: int = 2048) -> list[Hit]:
    hits = []
    i = 0
    n = len(b)
    while i < n:
        name = None
        for cand in _SECRET_NAMES:
            if b[i:].startswith(cand):
                name = cand
                break
        if name is None:
            i += 1
            continue
        j = i + len(name)
        # Optional spaces around = or :.
        while j < n and b[j] == ord(" "):
            j += 1
        if j >= n or b[j] not in (ord("="), ord(":")):
            i += 1
            continue
        j += 1
        while j < n and b[j] == ord(" "):
            j += 1
        val_start = j
        while j < n and b[j] in _SECRET_VALUE_CHARS:
            j += 1
        val_len = j - val_start
        if vmin <= val_len <= vmax and not _is_placeholder(b, val_start, j):
            hits.append(Hit(Class.SecretAssign, i, j))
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
    last_end = -1
    for h in raw:
        if h.start >= last_end:
            out.append(h)
            last_end = h.end
    return out


def _scan_inner(b: bytes, classes: tuple[Class, ...]) -> list[Hit]:
    raw = []
    for c in classes:
        raw.extend(_SCANNERS[c](b))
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
        # Replace from the end so earlier offsets stay valid.
        for h in reversed(hits):
            label = f"[redacted:{h.class_.value}]".encode("ascii")
            counts[h.class_] += 1
            current[h.start:h.end] = label
    return {"bytes": bytes(current), "counts": counts, "passes": passes, "fixed": fixed}


def leftovers(b: bytes) -> dict[Class, int]:
    """Run the six classes with looser length ranges on `b` and return counts."""
    raw = []
    raw.extend(_scan_private_key(b, loose=True))
    raw.extend(_scan_provider_key(b, _LEFT_PROVIDER_MIN, _LEFT_PROVIDER_MAX))
    raw.extend(_scan_url_userinfo(b))
    raw.extend(_scan_bearer(b, _LEFT_BEARER_MIN, _LEFT_BEARER_MAX))
    raw.extend(_scan_jwt(b, _LEFT_JWT_MIN))
    raw.extend(_scan_secret_assign(b, _LEFT_SECRET_VALUE_MIN))
    counts = {c: 0 for c in Class.ALL}
    for h in _choose_hits(raw):
        counts[h.class_] += 1
    return counts
