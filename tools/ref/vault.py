"""The vault's file layouts (docs/contracts/vault.md, sections 2 to 4):
pneuma-blob/0 and pneuma-keys/0, the seeded entropy stream that the vectors
draw from, the keyed witness hash and the content hash. Standard library
only; sealing goes through ref.xchacha.

This module holds layouts only. Writing files, the key store, rotation and
everything after F4.1 live in crates/pneuma-vault and are not mirrored here.

    Seeded          the seeded stream: SHA-256(seed || counter), in order
    blob_plain      the blob's plaintext; parse_blob_plain reads it back
    seal_blob       a blob file; open_blob reads one, checking each layer
    KeyFile         a key file's contents; seal_keys and open_keys
    ERRORS          the error codes vectors may carry, in the crate's order
"""

import hashlib
import hmac
import struct

from . import xchacha

BLOB_FORMAT = b"pneuma-blob/0"
KEYS_FORMAT = b"pneuma-keys/0"
KEY_LEN = 32
BLOB_ID_LEN = 16
SALT_LEN = 32
WITNESS_LEN = 32
IDEM_LEN = 32
NONCE_LEN = xchacha.XNONCE_LEN
TAG_LEN = xchacha.TAG_LEN
WRAP_LEN = NONCE_LEN + KEY_LEN + TAG_LEN
RECOVERY_LEN = 32
ROLES = ("witness", "id", "term", "snapshot")

BLOB_HEADER = len(BLOB_FORMAT) + 1 + BLOB_ID_LEN + NONCE_LEN
BLOB_MIN = BLOB_HEADER + TAG_LEN
PLAIN_MIN = SALT_LEN + WITNESS_LEN + 4
KEYS_HEADER = len(KEYS_FORMAT) + 1 + 8 + NONCE_LEN
BODY_MIN = RECOVERY_LEN + len(ROLES) * WRAP_LEN + 4
KEYS_MIN = KEYS_HEADER + BODY_MIN + TAG_LEN
ENTRY_LEN = BLOB_ID_LEN + WRAP_LEN

# VaultError's codes, in the order of the crate's VaultError::ALL
# (docs/contracts/vault.md, "Conformance").
ERRORS = (
    "short-key",
    "long-key",
    "bad-format",
    "bad-layout",
    "open-failed",
    "wrong-blob",
    "wrong-generation",
    "generation-overflow",
    "no-generation",
    "third-generation",
    "stale-generation",
    "delete-newest",
    "under-backup",
    "exists",
    "missing",
    "entropy",
    "io",
    "clock-behind",
    "blob-differs",
    "blob-mismatch",
    "record",
    "foreign-file",
    "store",
    "partly-held",
    "unknown-record",
    "bad-code",
)


class VaultError(ValueError):
    """A refusal with one of ERRORS as its code."""

    def __init__(self, code):
        assert code in ERRORS, code
        super().__init__(code)
        self.code = code


class Seeded:
    """The seeded stream: block i is SHA-256(seed || i as 8 bytes,
    big-endian), from i = 0, and draws take its bytes in order."""

    def __init__(self, seed):
        self.seed = bytes(seed)
        self.counter = 0
        self.buf = b""

    def draw(self, n):
        while len(self.buf) < n:
            self.buf += hashlib.sha256(self.seed + struct.pack(">Q", self.counter)).digest()
            self.counter += 1
        out, self.buf = self.buf[:n], self.buf[n:]
        return out


def key(b):
    """A key: exactly 32 bytes, or short-key or long-key."""
    if len(b) < KEY_LEN:
        raise VaultError("short-key")
    if len(b) > KEY_LEN:
        raise VaultError("long-key")
    return bytes(b)


def witness_hash(witness_key, witness):
    """HMAC-SHA256 under the witness key of the bytes before redaction."""
    return hmac.new(key(witness_key), witness, hashlib.sha256).digest()


def content_hash(plain):
    """content.hash: sha256: and the hex of the plaintext's SHA-256."""
    return "sha256:" + hashlib.sha256(plain).hexdigest()


# -- pneuma-blob/0 -----------------------------------------------------------

def blob_plain(salt, witness, idem, redacted):
    """salt (32) || witness hash (32) || count (4, big-endian) || each
    idempotency key (32) || the redacted bytes."""
    assert len(salt) == SALT_LEN and len(witness) == WITNESS_LEN
    assert all(len(k) == IDEM_LEN for k in idem)
    return salt + witness + struct.pack(">I", len(idem)) + b"".join(idem) + redacted


def parse_blob_plain(plain):
    """(salt, witness, [idem], redacted), or bad-layout."""
    if len(plain) < PLAIN_MIN:
        raise VaultError("bad-layout")
    (count,) = struct.unpack(">I", plain[64:68])
    end = PLAIN_MIN + count * IDEM_LEN
    if end > len(plain):
        raise VaultError("bad-layout")
    idem = [plain[PLAIN_MIN + i * IDEM_LEN:PLAIN_MIN + (i + 1) * IDEM_LEN] for i in range(count)]
    return plain[:32], plain[32:64], idem, plain[end:]


def blob_aad(blob_id, record):
    """format || 0 || blob id (16) || the record id's 71 ASCII bytes."""
    assert len(blob_id) == BLOB_ID_LEN
    rec = record.encode("ascii")
    assert len(rec) == 71 and rec.startswith(b"sha256:")
    return BLOB_FORMAT + b"\x00" + blob_id + rec


def seal_blob(blob_id, data_key, nonce, record, plain):
    """format || 0 || blob id || nonce (24) || XChaCha20-Poly1305 of the
    plaintext under the data key, with blob_aad."""
    sealed = xchacha.xseal(key(data_key), nonce, blob_aad(blob_id, record), plain)
    return BLOB_FORMAT + b"\x00" + blob_id + nonce + sealed


def blob_layout(file):
    """(blob id, nonce, sealed) of a blob file, or bad-format or
    bad-layout."""
    prefix = BLOB_FORMAT + b"\x00"
    if file[:len(prefix)] != prefix:
        raise VaultError("bad-format")
    if len(file) < BLOB_MIN:
        raise VaultError("bad-layout")
    at = len(prefix)
    return file[at:at + BLOB_ID_LEN], file[at + BLOB_ID_LEN:BLOB_HEADER], file[BLOB_HEADER:]


def open_blob(file, blob_id, record, data_key):
    """The parsed plaintext of a blob file, checking in the contract's
    order: the key, the format, the length, the blob id, the tag, then the
    plaintext's layout."""
    k = key(data_key)
    found, nonce, sealed = blob_layout(file)
    if found != blob_id:
        raise VaultError("wrong-blob")
    try:
        plain = xchacha.xopen(k, nonce, blob_aad(blob_id, record), sealed)
    except xchacha.OpenError:
        raise VaultError("open-failed") from None
    return parse_blob_plain(plain), plain


# -- pneuma-keys/0 -----------------------------------------------------------

class KeyFile:
    """A key file's contents: the generation, the four named keys, the
    recovery public key and the data keys by blob id."""

    def __init__(self, generation, named, recovery, data):
        assert set(named) == set(ROLES)
        self.generation = generation
        self.named = dict(named)
        self.recovery = recovery
        self.data = dict(data)


def keys_aad(generation):
    return KEYS_FORMAT + b"\x00" + struct.pack(">Q", generation)


def wrap_aad(generation, role, blob_id=b""):
    """The AAD of one wrapped key: format || 0 || generation (8) || role ||
    0 || the blob id, for a data key only."""
    return keys_aad(generation) + role.encode("ascii") + b"\x00" + blob_id


def keys_body(kf, kek, draw):
    """The body: the recovery public key, the four named wraps, the count
    and each (blob id, wrap) by ascending blob id. Each wrap is nonce (24)
    || XChaCha20-Poly1305 of the key under the KEK; draw(24) gives the
    nonces in body order."""
    out = bytearray(kf.recovery)
    for role in ROLES:
        nonce = draw(NONCE_LEN)
        out += nonce + xchacha.xseal(kek, nonce, wrap_aad(kf.generation, role), kf.named[role])
    out += struct.pack(">I", len(kf.data))
    for blob_id in sorted(kf.data):
        nonce = draw(NONCE_LEN)
        out += blob_id + nonce + xchacha.xseal(kek, nonce, wrap_aad(kf.generation, "data", blob_id), kf.data[blob_id])
    return bytes(out)


def seal_body(generation, kek, nonce, body):
    """format || 0 || generation (8, big-endian) || nonce (24) ||
    XChaCha20-Poly1305 of the body under the KEK, with keys_aad."""
    return keys_aad(generation) + nonce + xchacha.xseal(key(kek), nonce, keys_aad(generation), body)


def seal_keys(kf, kek, draw):
    """(body, file): the wrap nonces are drawn first, then the outer one."""
    body = keys_body(kf, key(kek), draw)
    return body, seal_body(kf.generation, kek, draw(NONCE_LEN), body)


def keys_generation(file):
    """The generation a key file's header names, or bad-format or
    bad-layout."""
    prefix = KEYS_FORMAT + b"\x00"
    if file[:len(prefix)] != prefix:
        raise VaultError("bad-format")
    if len(file) < KEYS_MIN:
        raise VaultError("bad-layout")
    (generation,) = struct.unpack(">Q", file[len(prefix):len(prefix) + 8])
    return generation


def _unwrap(kek, generation, role, wrap, blob_id=b""):
    try:
        return xchacha.xopen(kek, wrap[:NONCE_LEN], wrap_aad(generation, role, blob_id), wrap[NONCE_LEN:])
    except xchacha.OpenError:
        raise VaultError("open-failed") from None


def open_keys(file, generation, kek):
    """(KeyFile, body), checking in the contract's order: the KEK, the
    format, the length, the generation, the outer tag, the body's layout,
    then each wrap's tag."""
    kek = key(kek)
    found = keys_generation(file)
    if found != generation:
        raise VaultError("wrong-generation")
    try:
        body = xchacha.xopen(kek, file[KEYS_HEADER - NONCE_LEN:KEYS_HEADER], keys_aad(generation), file[KEYS_HEADER:])
    except xchacha.OpenError:
        raise VaultError("open-failed") from None
    # The header's length check leaves the body at least BODY_MIN bytes.
    (count,) = struct.unpack(">I", body[BODY_MIN - 4:BODY_MIN])
    if len(body) != BODY_MIN + count * ENTRY_LEN:
        raise VaultError("bad-layout")
    entries = [body[BODY_MIN + i * ENTRY_LEN:BODY_MIN + (i + 1) * ENTRY_LEN] for i in range(count)]
    ids = [e[:BLOB_ID_LEN] for e in entries]
    if any(a >= b for a, b in zip(ids, ids[1:])):
        raise VaultError("bad-layout")
    named = {}
    for i, role in enumerate(ROLES):
        at = RECOVERY_LEN + i * WRAP_LEN
        named[role] = _unwrap(kek, generation, role, body[at:at + WRAP_LEN])
    data = {e[:BLOB_ID_LEN]: _unwrap(kek, generation, "data", e[BLOB_ID_LEN:], e[:BLOB_ID_LEN]) for e in entries}
    return KeyFile(generation, named, body[:RECOVERY_LEN], data), body
