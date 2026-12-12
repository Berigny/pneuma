"""ChaCha20, HChaCha20, Poly1305 and their two AEADs, in Python, standard
library only (docs/contracts/vault.md, section 1).

    chacha20_block   RFC 8439 section 2.3
    chacha20         RFC 8439 section 2.4, the stream cipher
    poly1305         RFC 8439 section 2.5
    hchacha20        draft-irtf-cfrg-xchacha-03 section 2.2
    seal, open_      AEAD_CHACHA20_POLY1305, RFC 8439 section 2.8, with a
                     12-byte nonce
    xseal, xopen     AEAD_XChaCha20_Poly1305, draft-irtf-cfrg-xchacha-03
                     section 2.3, with a 24-byte nonce

The vault's generator seals its seeded blob and key-file vectors with this
module, and the crate must give the same bytes from the same seed; the
published vectors of section 1 check this module in
tools/ref/tests/test_xchacha.py. It is a reference for vectors only: it is
not constant-time and never handles a real key.
"""

import hmac
import struct

KEY_LEN = 32
NONCE_LEN = 12
XNONCE_LEN = 24
TAG_LEN = 16

_MASK = 0xFFFFFFFF
_SIGMA = struct.unpack("<4I", b"expand 32-byte k")
_P1305 = (1 << 130) - 5


class OpenError(ValueError):
    """The tag did not match: wrong key, nonce or AAD, or altered bytes."""


def _rotl(v, n):
    return ((v << n) & _MASK) | (v >> (32 - n))


def _quarter(s, a, b, c, d):
    s[a] = (s[a] + s[b]) & _MASK
    s[d] = _rotl(s[d] ^ s[a], 16)
    s[c] = (s[c] + s[d]) & _MASK
    s[b] = _rotl(s[b] ^ s[c], 12)
    s[a] = (s[a] + s[b]) & _MASK
    s[d] = _rotl(s[d] ^ s[a], 8)
    s[c] = (s[c] + s[d]) & _MASK
    s[b] = _rotl(s[b] ^ s[c], 7)


def _rounds(state):
    s = list(state)
    for _ in range(10):
        _quarter(s, 0, 4, 8, 12)
        _quarter(s, 1, 5, 9, 13)
        _quarter(s, 2, 6, 10, 14)
        _quarter(s, 3, 7, 11, 15)
        _quarter(s, 0, 5, 10, 15)
        _quarter(s, 1, 6, 11, 12)
        _quarter(s, 2, 7, 8, 13)
        _quarter(s, 3, 4, 9, 14)
    return s


def _check(name, value, length):
    if not isinstance(value, (bytes, bytearray)) or len(value) != length:
        raise ValueError(f"{name} must be {length} bytes")


def chacha20_block(key, counter, nonce):
    """One 64-byte block: RFC 8439 section 2.3."""
    _check("key", key, KEY_LEN)
    _check("nonce", nonce, NONCE_LEN)
    state = list(_SIGMA) + list(struct.unpack("<8I", key)) + [counter & _MASK] + list(struct.unpack("<3I", nonce))
    mixed = _rounds(state)
    return struct.pack("<16I", *[(x + y) & _MASK for x, y in zip(mixed, state)])


def chacha20(key, counter, nonce, data):
    """The stream cipher: RFC 8439 section 2.4."""
    out = bytearray()
    for i in range(0, len(data), 64):
        block = chacha20_block(key, counter + i // 64, nonce)
        out += bytes(x ^ y for x, y in zip(data[i:i + 64], block))
    return bytes(out)


def poly1305(key, msg):
    """The one-time authenticator: RFC 8439 section 2.5."""
    _check("key", key, KEY_LEN)
    r = int.from_bytes(key[:16], "little") & 0x0FFFFFFC0FFFFFFC0FFFFFFC0FFFFFFF
    s = int.from_bytes(key[16:], "little")
    acc = 0
    for i in range(0, len(msg), 16):
        chunk = msg[i:i + 16] + b"\x01"
        acc = ((acc + int.from_bytes(chunk, "little")) * r) % _P1305
    return ((acc + s) & ((1 << 128) - 1)).to_bytes(16, "little")


def hchacha20(key, nonce16):
    """The subkey of XChaCha20: draft-irtf-cfrg-xchacha-03 section 2.2."""
    _check("key", key, KEY_LEN)
    _check("nonce", nonce16, 16)
    state = list(_SIGMA) + list(struct.unpack("<8I", key)) + list(struct.unpack("<4I", nonce16))
    s = _rounds(state)
    return struct.pack("<8I", *(s[0:4] + s[12:16]))


def _pad16(n):
    return b"\x00" * (-n % 16)


def _tag(key, nonce, aad, ciphertext):
    otk = chacha20_block(key, 0, nonce)[:32]
    mac = (aad + _pad16(len(aad)) + ciphertext + _pad16(len(ciphertext))
           + struct.pack("<QQ", len(aad), len(ciphertext)))
    return poly1305(otk, mac)


def seal(key, nonce, aad, plaintext):
    """AEAD_CHACHA20_POLY1305 (RFC 8439 section 2.8): ciphertext || tag."""
    _check("key", key, KEY_LEN)
    _check("nonce", nonce, NONCE_LEN)
    ciphertext = chacha20(key, 1, nonce, plaintext)
    return ciphertext + _tag(key, nonce, aad, ciphertext)


def open_(key, nonce, aad, sealed):
    """The plaintext of seal's output, or OpenError."""
    _check("key", key, KEY_LEN)
    _check("nonce", nonce, NONCE_LEN)
    if len(sealed) < TAG_LEN:
        raise OpenError("shorter than a tag")
    ciphertext, tag = sealed[:-TAG_LEN], sealed[-TAG_LEN:]
    if not hmac.compare_digest(_tag(key, nonce, aad, ciphertext), tag):
        raise OpenError("tag does not match")
    return chacha20(key, 1, nonce, ciphertext)


def _subkey(key, xnonce):
    _check("key", key, KEY_LEN)
    _check("nonce", xnonce, XNONCE_LEN)
    return hchacha20(key, xnonce[:16]), b"\x00\x00\x00\x00" + xnonce[16:]


def xseal(key, xnonce, aad, plaintext):
    """AEAD_XChaCha20_Poly1305 (draft-irtf-cfrg-xchacha-03 section 2.3)."""
    subkey, nonce = _subkey(key, xnonce)
    return seal(subkey, nonce, aad, plaintext)


def xopen(key, xnonce, aad, sealed):
    """The plaintext of xseal's output, or OpenError."""
    subkey, nonce = _subkey(key, xnonce)
    return open_(subkey, nonce, aad, sealed)
