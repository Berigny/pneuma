"""The vault's file layouts (docs/contracts/vault.md, sections 2 to 4, 11.4
and 14 to 17): pneuma-blob/0, pneuma-keys/1 and /0, pneuma-snapshot/1,
pneuma-anchor/2, /1 and /0 and the recovery copy pneuma-recovery/0, the tombstone pneuma/erasure@1 an erasure
appends and the event pneuma/erasure-reapplied@1 a restored vault writes
when it re-applies one, the seeded entropy stream that the
vectors draw from, the keyed witness hash and the content hash. Standard
library only; sealing goes through ref.xchacha, the recovery copy's key
agreement through ref.x25519, the anchor file's log through ref.cerlog, and
the tombstone through ref.profile.

This module holds layouts, the anchor file's check against a log, and what
a tombstone lists from what an erasure found. Writing files, the key store,
rotation, the erasure's steps, restore and the rest of the vault live in
crates/pneuma-vault and are not mirrored here.

    Seeded          the seeded stream: SHA-256(seed || counter), in order
    blob_plain      the blob's plaintext; parse_blob_plain reads it back
    seal_blob       a blob file; open_blob reads one, checking each layer
    KeyFile         a key file's contents; seal_keys and open_keys
    seal_pieces     a snapshot sealed in pieces; open_pieces reads one
    seal_recovery   a recovery copy: a generation's KEK sealed to the
                    recovery public key; open_recovery reads one with the
                    recovery secret
    Anchor          an anchor file: anchor_of(log), to_bytes, parse_anchor,
                    signed_by, and check_anchor_file(log, anchor); the
                    tombstones it lists, each checked by tombstone_holds,
                    and the person's withdrawals and restores, each
                    checked by act_holds
    tombstone       the tombstone of an erasure: what remains and what was
                    removed, from what the erasure found
    reapplied_event the event naming a tombstone written again by a
                    restored vault (section 17)
    ERRORS          the error codes vectors may carry, in the crate's order
"""

import hashlib
import hmac
import json
import re
import struct

from . import cerlog, profile, x25519, xchacha

BLOB_FORMAT = b"pneuma-blob/0"
KEYS_FORMAT = b"pneuma-keys/1"
# The first key file format, without the store key's seed: still read, and
# written for a key file that holds none (contract reading 80).
KEYS_FORMAT_0 = b"pneuma-keys/0"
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
# A pneuma-keys/1 body adds the store key seed's wrap.
KEYS_MIN_1 = KEYS_MIN + WRAP_LEN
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
    "no-checkpoint",
    "already-erased",
    "wrong-key",
    "bad-role",
    "low-order-key",
    "damaged-log",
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


# -- pneuma-keys/1 and /0 ----------------------------------------------------

class KeyFile:
    """A key file's contents: the generation, the four named keys, the
    recovery public key, the data keys by blob id and the store key's seed,
    None for a pneuma-keys/0 file."""

    def __init__(self, generation, named, recovery, data, store=None):
        assert set(named) == set(ROLES)
        self.generation = generation
        self.named = dict(named)
        self.recovery = recovery
        self.data = dict(data)
        self.store = store

    def format(self):
        return KEYS_FORMAT if self.store is not None else KEYS_FORMAT_0


def keys_aad(generation, fmt=KEYS_FORMAT_0):
    return fmt + b"\x00" + struct.pack(">Q", generation)


def wrap_aad(generation, role, blob_id=b"", fmt=KEYS_FORMAT_0):
    """The AAD of one wrapped key: format || 0 || generation (8) || role ||
    0 || the blob id, for a data key only."""
    return keys_aad(generation, fmt) + role.encode("ascii") + b"\x00" + blob_id


def keys_body(kf, kek, draw):
    """The body: the recovery public key, the four named wraps, in a
    pneuma-keys/1 file the store key seed's wrap, the count and each (blob
    id, wrap) by ascending blob id. Each wrap is nonce (24) ||
    XChaCha20-Poly1305 of the key under the KEK; draw(24) gives the nonces
    in body order."""
    fmt = kf.format()
    out = bytearray(kf.recovery)
    for role in ROLES:
        nonce = draw(NONCE_LEN)
        out += nonce + xchacha.xseal(kek, nonce, wrap_aad(kf.generation, role, fmt=fmt), kf.named[role])
    if kf.store is not None:
        nonce = draw(NONCE_LEN)
        out += nonce + xchacha.xseal(kek, nonce, wrap_aad(kf.generation, "store", fmt=fmt), kf.store)
    out += struct.pack(">I", len(kf.data))
    for blob_id in sorted(kf.data):
        nonce = draw(NONCE_LEN)
        out += blob_id + nonce + xchacha.xseal(kek, nonce, wrap_aad(kf.generation, "data", blob_id, fmt),
                                                kf.data[blob_id])
    return bytes(out)


def seal_body(generation, kek, nonce, body, fmt=KEYS_FORMAT_0):
    """format || 0 || generation (8, big-endian) || nonce (24) ||
    XChaCha20-Poly1305 of the body under the KEK, with keys_aad."""
    return keys_aad(generation, fmt) + nonce + xchacha.xseal(key(kek), nonce, keys_aad(generation, fmt), body)


def seal_keys(kf, kek, draw):
    """(body, file): the wrap nonces are drawn first, then the outer one."""
    body = keys_body(kf, key(kek), draw)
    return body, seal_body(kf.generation, kek, draw(NONCE_LEN), body, kf.format())


def _keys_header(file):
    """(format, generation) of a key file's header, or bad-format or
    bad-layout."""
    for fmt, least in ((KEYS_FORMAT, KEYS_MIN_1), (KEYS_FORMAT_0, KEYS_MIN)):
        prefix = fmt + b"\x00"
        if file[:len(prefix)] == prefix:
            if len(file) < least:
                raise VaultError("bad-layout")
            (generation,) = struct.unpack(">Q", file[len(prefix):len(prefix) + 8])
            return fmt, generation
    raise VaultError("bad-format")


def keys_generation(file):
    """The generation a key file's header names, or bad-format or
    bad-layout."""
    return _keys_header(file)[1]


def _unwrap(kek, generation, role, wrap, blob_id=b"", fmt=KEYS_FORMAT_0):
    try:
        return xchacha.xopen(kek, wrap[:NONCE_LEN], wrap_aad(generation, role, blob_id, fmt), wrap[NONCE_LEN:])
    except xchacha.OpenError:
        raise VaultError("open-failed") from None


def open_keys(file, generation, kek):
    """(KeyFile, body), checking in the contract's order: the KEK, the
    format, the length, the generation, the outer tag, the body's layout,
    then each wrap's tag."""
    kek = key(kek)
    fmt, found = _keys_header(file)
    if found != generation:
        raise VaultError("wrong-generation")
    try:
        body = xchacha.xopen(kek, file[KEYS_HEADER - NONCE_LEN:KEYS_HEADER], keys_aad(generation, fmt),
                             file[KEYS_HEADER:])
    except xchacha.OpenError:
        raise VaultError("open-failed") from None
    # The header's length check leaves the body at least its format's
    # least body.
    least = BODY_MIN + (WRAP_LEN if fmt == KEYS_FORMAT else 0)
    (count,) = struct.unpack(">I", body[least - 4:least])
    if len(body) != least + count * ENTRY_LEN:
        raise VaultError("bad-layout")
    entries = [body[least + i * ENTRY_LEN:least + (i + 1) * ENTRY_LEN] for i in range(count)]
    ids = [e[:BLOB_ID_LEN] for e in entries]
    if any(a >= b for a, b in zip(ids, ids[1:])):
        raise VaultError("bad-layout")
    named = {}
    for i, role in enumerate(ROLES):
        at = RECOVERY_LEN + i * WRAP_LEN
        named[role] = _unwrap(kek, generation, role, body[at:at + WRAP_LEN], fmt=fmt)
    store = None
    if fmt == KEYS_FORMAT:
        at = RECOVERY_LEN + len(ROLES) * WRAP_LEN
        store = _unwrap(kek, generation, "store", body[at:at + WRAP_LEN], fmt=fmt)
    data = {e[:BLOB_ID_LEN]: _unwrap(kek, generation, "data", e[BLOB_ID_LEN:], e[:BLOB_ID_LEN], fmt) for e in entries}
    return KeyFile(generation, named, body[:RECOVERY_LEN], data, store), body


# -- pneuma-recovery/0 -------------------------------------------------------

# -- pneuma-snapshot/1: a snapshot sealed in pieces (section 11.4) -----------

SNAPSHOT_FORMAT = b"pneuma-snapshot/0"
PIECES_FORMAT = b"pneuma-snapshot/1"
PIECE_LEN = 65536
PIECE_PREFIX_LEN = NONCE_LEN - 5
SEALED_PIECE_LEN = PIECE_LEN + TAG_LEN


def pieces_lead(role, fmt=PIECES_FORMAT):
    """The header's bytes before the seq: the format id, a zero byte, the
    role and a zero byte."""
    return fmt + b"\x00" + role + b"\x00"


def pieces_header(role, seq, fmt=PIECES_FORMAT):
    """The header: the lead and the seq, eight bytes big-endian."""
    return pieces_lead(role, fmt) + struct.pack(">Q", seq)


def piece_nonce(prefix, number, last):
    """A piece's nonce, as STREAM chains pieces: the snapshot's prefix, the
    piece's number from 0 as four bytes big-endian, then 1 for the last
    piece and 0 for any other."""
    assert len(prefix) == PIECE_PREFIX_LEN
    return prefix + struct.pack(">I", number) + (b"\x01" if last else b"\x00")


def seal_piece(key, prefix, number, last, aad, piece):
    return xchacha.xseal(key, piece_nonce(prefix, number, last), aad, piece)


def seal_pieces(role, seq, context, body, key, prefix):
    """The header, the prefix, then the body in pieces of PIECE_LEN bytes
    and a last one of 1 to PIECE_LEN, each sealed under the snapshot key
    with the header and the context as its AAD. An empty body is one empty
    piece."""
    header = pieces_header(role, seq)
    aad = header + context
    count = max(1, -(-len(body) // PIECE_LEN))
    if count > 2 ** 32:
        raise VaultError("bad-layout")
    out = [header, prefix]
    for number in range(count):
        piece = body[number * PIECE_LEN:(number + 1) * PIECE_LEN]
        out.append(seal_piece(key, prefix, number, number == count - 1, aad, piece))
    return b"".join(out)


def open_pieces(file, role, context, key):
    """A snapshot sealed in pieces: (seq, body). bad-format for another
    format id or role, bad-layout when it ends before its first piece or
    holds bytes that are no whole piece, open-failed for a piece that is
    missing, moved, repeated, another snapshot's, altered or cut off."""
    lead = pieces_lead(role)
    if file[:len(lead)] != lead:
        raise VaultError("bad-format")
    at = len(lead) + 8 + PIECE_PREFIX_LEN
    if len(file) < at:
        raise VaultError("bad-layout")
    seq = struct.unpack(">Q", file[len(lead):len(lead) + 8])[0]
    prefix = file[len(lead) + 8:at]
    aad = pieces_header(role, seq) + context
    body = []
    number = 0
    while True:
        sealed = file[at:at + SEALED_PIECE_LEN]
        at += len(sealed)
        last = at == len(file)
        # A last piece holds at least one byte unless it is the only one.
        if len(sealed) < TAG_LEN or (len(sealed) == TAG_LEN and number != 0):
            raise VaultError("bad-layout")
        try:
            body.append(xchacha.xopen(key, piece_nonce(prefix, number, last), aad, sealed))
        except xchacha.OpenError:
            raise VaultError("open-failed") from None
        if last:
            return seq, b"".join(body)
        number += 1
        if number >= 2 ** 32:
            raise VaultError("bad-layout")


# -- pneuma-recovery/0 --------------------------------------------------------

RECOVERY_FORMAT = b"pneuma-recovery/0"
# The header: the format id, a zero byte, the generation and the ephemeral
# public key. It is the AAD.
RECOVERY_HEADER = len(RECOVERY_FORMAT) + 1 + 8 + RECOVERY_LEN
RECOVERY_FILE_LEN = RECOVERY_HEADER + NONCE_LEN + KEY_LEN + TAG_LEN


def recovery_aad(generation, ephemeral):
    """format || 0 || generation (8, big-endian) || the ephemeral public
    key (32): the copy's first bytes and its AAD."""
    return RECOVERY_FORMAT + b"\x00" + struct.pack(">Q", generation) + ephemeral


def recovery_wrap_key(shared, ephemeral, public):
    """HKDF-SHA256 (RFC 5869) of the agreed secret, salted with the
    ephemeral and recovery public keys, with the format id as info: one
    block, so HMAC(HMAC(salt, shared), info || 1)."""
    prk = hmac.new(ephemeral + public, shared, hashlib.sha256).digest()
    return hmac.new(prk, RECOVERY_FORMAT + b"\x01", hashlib.sha256).digest()


def agree(secret, public):
    """X25519 of a secret and a public key, or low-order-key when the
    public key is of small order and gives all zeros."""
    shared = x25519.x25519(key(secret), public)
    if shared == bytes(KEY_LEN):
        raise VaultError("low-order-key")
    return shared


def seal_recovery(generation, kek, public, draw):
    """A recovery copy of generation's KEK sealed to the recovery public
    key: draw(32) gives the ephemeral secret, then draw(24) the nonce.
    Returns (ephemeral secret, shared, wrap key, file)."""
    kek = key(kek)
    ephemeral_secret = draw(KEY_LEN)
    nonce = draw(NONCE_LEN)
    ephemeral = x25519.public_key(ephemeral_secret)
    shared = agree(ephemeral_secret, public)
    wrap_key = recovery_wrap_key(shared, ephemeral, public)
    head = recovery_aad(generation, ephemeral)
    return ephemeral_secret, shared, wrap_key, head + nonce + xchacha.xseal(wrap_key, nonce, head, kek)


def open_recovery(file, secret):
    """(generation, KEK), checking in the contract's order: the secret's
    length, the format id and zero byte, the file's length, the ephemeral
    key's order, then the tag."""
    secret = key(secret)
    prefix = RECOVERY_FORMAT + b"\x00"
    if file[:len(prefix)] != prefix:
        raise VaultError("bad-format")
    if len(file) != RECOVERY_FILE_LEN:
        raise VaultError("bad-layout")
    (generation,) = struct.unpack(">Q", file[len(prefix):len(prefix) + 8])
    ephemeral = file[len(prefix) + 8:RECOVERY_HEADER]
    shared = agree(secret, ephemeral)
    wrap_key = recovery_wrap_key(shared, ephemeral, x25519.public_key(secret))
    nonce = file[RECOVERY_HEADER:RECOVERY_HEADER + NONCE_LEN]
    try:
        kek = xchacha.xopen(wrap_key, nonce, file[:RECOVERY_HEADER], file[RECOVERY_HEADER + NONCE_LEN:])
    except xchacha.OpenError:
        raise VaultError("open-failed") from None
    return generation, kek


# -- pneuma-anchor/2, /1 and /0 ---------------------------------------------

ANCHOR_FORMAT = "pneuma-anchor/2"
ANCHOR_FORMAT_1 = "pneuma-anchor/1"
ANCHOR_FORMAT_0 = "pneuma-anchor/0"
ANCHOR_MEMBERS = ("acts", "checkpoint", "head", "log_id", "root", "signature", "size", "store_key", "tombstones",
                  "v")
ANCHOR_MEMBERS_1 = ("checkpoint", "head", "log_id", "root", "signature", "size", "store_key", "tombstones", "v")
ANCHOR_MEMBERS_0 = ("checkpoint", "head", "log_id", "root", "signature", "size", "store_key", "v")
TOMBSTONE_MEMBERS = ("entry", "id", "object", "proof", "seq")
ERASURE_REF = "pneuma/erasure@1"
ACT_REF = "pneuma/act@1"
# The person's acts an anchor file lists (reading 81).
LISTED_ACTS = ("restore", "withdraw")
MAX_SIZE = 2 ** 53 - 1
HASH = re.compile(r"sha256:[0-9a-f]{64}")
STORE_KEY = re.compile(r"ed25519:[A-Za-z0-9_-]{42}[AEIMQUYcgkosw048]")
SIZE = re.compile(r"[1-9][0-9]*")
# AnchorMismatch's codes, in the order the check runs them.
MISMATCHES = ("log-id", "signature", "size", "root")


class Anchor:
    """An anchor file's members: the log id, the store key, the checkpoint
    object's and the witness line's canonical texts, the checkpoint's size,
    head and root, the tombstones it lists: a list of dicts with seq (an
    int), id, entry, object and proof (a list of hash texts) for
    pneuma-anchor/2 and /1, None for pneuma-anchor/0; and the person's
    withdrawals and restores it lists, in the same layout, for
    pneuma-anchor/2, None for /1 and /0."""

    def __init__(self, log_id, store_key, checkpoint, signature, size, head, root, tombstones, acts=None):
        self.log_id, self.store_key = log_id, store_key
        self.checkpoint, self.signature = checkpoint, signature
        self.size, self.head, self.root = size, head, root
        self.tombstones = tombstones
        self.acts = acts

    def format(self):
        if self.tombstones is None:
            return ANCHOR_FORMAT_0
        return ANCHOR_FORMAT if self.acts is not None else ANCHOR_FORMAT_1

    def to_bytes(self):
        """Canonical JSON of the members: pneuma-anchor/2's ten with
        tombstone and act lists, every other member a string;
        pneuma-anchor/1's nine with a tombstone list; pneuma-anchor/0's
        eight without one."""
        value = {"v": self.format(),
                 "log_id": self.log_id, "store_key": self.store_key, "checkpoint": self.checkpoint,
                 "signature": self.signature, "size": str(self.size), "head": self.head, "root": self.root}
        if self.tombstones is not None:
            value["tombstones"] = [dict(t, seq=str(t["seq"])) for t in self.tombstones]
            if self.acts is not None:
                value["acts"] = [dict(t, seq=str(t["seq"])) for t in self.acts]
        return cerlog.canonical(value).encode("utf-8")

    def replace(self, **changes):
        out = Anchor(self.log_id, self.store_key, self.checkpoint, self.signature, self.size, self.head, self.root,
                     None if self.tombstones is None else [dict(t) for t in self.tombstones],
                     None if self.acts is None else [dict(t) for t in self.acts])
        for name, value in changes.items():
            setattr(out, name, value)
        return out


def is_listed_act(obj):
    """Whether an object is a withdrawal or restore by the person: a record
    of kind act the profile accepts, by a human, whose act is withdraw or
    restore."""
    if obj.get("schema", {}).get("ref") != ACT_REF or profile.check(obj):
        return False
    content = obj.get("content", {})
    inline = content.get("inline") if isinstance(content, dict) else None
    return obj.get("actor", {}).get("kind") == "human" and isinstance(inline, dict) \
        and inline.get("act") in LISTED_ACTS


def anchor_of(log):
    """The anchor file of a log's newest checkpoint, with every erasure
    tombstone among the entries it covers, and every withdrawal and restore
    by the person, each with its entry's canonical text and the inclusion
    proof of that entry; no-checkpoint when it has none."""
    if not log.checkpoints:
        raise VaultError("no-checkpoint")
    cid, size, tree, head, _ = log.checkpoints[-1]
    witness = [line for line in log.attestations[cid]
               if json.loads(line)["purpose"] == "witness" and json.loads(line)["key"] == log.key][0]
    leaves = log.leaves(size)
    tombstones, acts = [], []
    for entry, text, _ in log.entries[:size]:
        if entry["kind"] != "object":
            continue
        obj = log.objects[entry["ref"]]
        value = json.loads(obj)
        if value["schema"]["ref"] == ERASURE_REF:
            into = tombstones
        elif is_listed_act(value):
            into = acts
        else:
            continue
        proof = cerlog.inclusion_proof(leaves, entry["seq"] - 1)
        into.append({"seq": entry["seq"], "id": entry["ref"], "entry": text, "object": obj,
                     "proof": [cerlog.to_text(d) for d in proof]})
    return Anchor(log.log_id, log.key, log.objects[cid], witness, size, head, tree, tombstones, acts)


def _tombstone_list(value, size):
    """A pneuma-anchor/2 or /1 file's tombstones, or a /2 file's acts: a
    list of objects of exactly the
    five members, seq a decimal, id a hash, entry and object strings, proof
    a list of at most 64 hashes, seqs rising and at most the file's size;
    bad-layout otherwise."""
    if not isinstance(value, list):
        raise VaultError("bad-layout")
    out = []
    for t in value:
        if not isinstance(t, dict) or tuple(t) != TOMBSTONE_MEMBERS:
            raise VaultError("bad-layout")
        if not all(isinstance(t[m], str) for m in ("entry", "id", "object", "seq")) \
                or not SIZE.fullmatch(t["seq"]) or int(t["seq"]) > MAX_SIZE or not HASH.fullmatch(t["id"]) \
                or not isinstance(t["proof"], list) or len(t["proof"]) > 64 \
                or not all(isinstance(p, str) and HASH.fullmatch(p) for p in t["proof"]):
            raise VaultError("bad-layout")
        out.append(dict(t, seq=int(t["seq"])))
    if any(a["seq"] >= b["seq"] for a, b in zip(out, out[1:])) or (out and out[-1]["seq"] > size):
        raise VaultError("bad-layout")
    return out


def parse_anchor(data):
    """Read an anchor file: bad-format unless its JSON object has a string
    v of pneuma-anchor/2, /1 or /0; bad-layout unless it is canonical with
    exactly its format's members, each a string but tombstones and acts,
    the hashes and key in their forms, size a decimal from 1 to 2^53 - 1
    with no leading zero, the tombstones in /2 and /1 and the acts in /2
    in their layout."""
    try:
        value = json.loads(data.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        raise VaultError("bad-format") from None
    formats = {ANCHOR_FORMAT: ANCHOR_MEMBERS, ANCHOR_FORMAT_1: ANCHOR_MEMBERS_1, ANCHOR_FORMAT_0: ANCHOR_MEMBERS_0}
    version = value.get("v") if isinstance(value, dict) else None
    if not isinstance(version, str) or version not in formats:
        raise VaultError("bad-format")
    members = formats[version]
    if cerlog.canonical(value).encode("utf-8") != data or tuple(value) != members:
        raise VaultError("bad-layout")
    if not all(isinstance(value[m], str) for m in ANCHOR_MEMBERS_0):
        raise VaultError("bad-layout")
    if not all(HASH.fullmatch(value[m]) for m in ("log_id", "head", "root")) \
            or not STORE_KEY.fullmatch(value["store_key"]) \
            or not SIZE.fullmatch(value["size"]) or int(value["size"]) > MAX_SIZE:
        raise VaultError("bad-layout")
    size = int(value["size"])
    tombstones = _tombstone_list(value["tombstones"], size) if "tombstones" in value else None
    acts = _tombstone_list(value["acts"], size) if "acts" in value else None
    return Anchor(value["log_id"], value["store_key"], value["checkpoint"], value["signature"],
                  size, value["head"], value["root"], tombstones, acts)


def tombstone_holds(t, log_id, size, root_text):
    """Whether a listed tombstone holds with nothing but the file: its entry
    is a canonical object entry of the log at its seq naming its id; its
    object is canonical, sealed under that id and an erasure record the
    profile accepts; and its proof takes the entry's leaf hash to the root
    at leaf seq - 1 of a tree of `size` leaves."""
    return _line_holds(t, log_id, size, root_text,
                       lambda obj: obj.get("schema", {}).get("ref") == ERASURE_REF and not profile.check(obj))


def act_holds(t, log_id, size, root_text):
    """Whether a listed act holds with nothing but the file (reading 81):
    as a tombstone does, its object a withdrawal or restore by the
    person."""
    return _line_holds(t, log_id, size, root_text, is_listed_act)


def _line_holds(t, log_id, size, root_text, of_kind):
    """Whether a listed line holds: its entry is a canonical object entry
    of the log at its seq naming its id; its object is canonical, sealed
    under that id and of its list's kind; and its proof takes the entry's
    leaf hash to the root at leaf seq - 1 of a tree of `size` leaves."""
    try:
        entry = json.loads(t["entry"])
        obj = json.loads(t["object"])
    except ValueError:
        return False
    if not isinstance(entry, dict) or not isinstance(obj, dict) or cerlog.canonical(entry) != t["entry"]:
        return False
    if (entry.get("v"), entry.get("log"), entry.get("seq"), entry.get("kind"), entry.get("ref")) != \
            ("log-entry/0", log_id, t["seq"], "object", t["id"]):
        return False
    if cerlog.canonical(obj) != t["object"] or cerlog.seal(obj).get("id") != t["id"] or obj.get("id") != t["id"]:
        return False
    if not of_kind(obj):
        return False
    proof = [bytes.fromhex(p[len("sha256:"):]) for p in t["proof"]]
    return cerlog.verify_inclusion(cerlog.leaf_hash(t["entry"]), t["seq"] - 1, size, proof,
                                   bytes.fromhex(root_text[len("sha256:"):]))


def signed_by(anchor):
    """The signer whose witness line signs the anchor's checkpoint, checked
    with nothing but the file, or None: a witness attestation by the file's
    store key over the checkpoint object's id whose signature verifies; the
    object canonical and sealed under that id; a checkpoint, exactly as the
    store builds one, by that signer, of the file's log id, size, head and
    root."""
    try:
        line = json.loads(anchor.signature)
        obj = json.loads(anchor.checkpoint)
    except ValueError:
        return None
    if not isinstance(line, dict) or not isinstance(obj, dict):
        return None
    if set(line) != {"v", "object", "purpose", "signer", "key", "at", "sig"} or line.get("v") != "attestation/0":
        return None
    if line["purpose"] != "witness" or line["key"] != anchor.store_key or not cerlog.attestation_holds(line):
        return None
    if cerlog.canonical(obj) != anchor.checkpoint or cerlog.seal(obj).get("id") != obj.get("id") \
            or obj.get("id") != line["object"]:
        return None
    inline = obj.get("content", {}).get("inline") if isinstance(obj.get("content"), dict) else None
    if not isinstance(inline, dict) or tuple(sorted(inline)) != cerlog.CHECKPOINT_MEMBERS:
        return None
    prev = obj.get("prev")
    rebuilt = cerlog.checkpoint_object(inline["log"], inline["size"], inline["head"], inline["root"],
                                       obj.get("actor", {}).get("id"), obj.get("at"),
                                       prev[0] if isinstance(prev, list) and len(prev) == 1 else None)
    if not isinstance(prev, list) or len(prev) > 1 or cerlog.canonical(rebuilt) != anchor.checkpoint:
        return None
    if obj["actor"]["id"] != line["signer"]:
        return None
    if (inline["log"], inline["size"], inline["head"], inline["root"]) != \
            (anchor.log_id, anchor.size, anchor.head, anchor.root):
        return None
    if not all(tombstone_holds(t, anchor.log_id, anchor.size, anchor.root) for t in anchor.tombstones or []):
        return None
    if not all(act_holds(t, anchor.log_id, anchor.size, anchor.root) for t in anchor.acts or []):
        return None
    return line["signer"]


def check_anchor_file(log, anchor):
    """("equal", size), ("grown", size, proof) or ("mismatch", code): the
    log id; the signature line under the log's key and signer; then against
    the log's newest checkpoint, the root at equal size and a consistency
    proof from the anchor's size after growth."""
    if anchor.log_id != log.log_id:
        return ("mismatch", "log-id")
    if anchor.store_key != log.key or signed_by(anchor) != log.signer:
        return ("mismatch", "signature")
    if not log.checkpoints or log.checkpoints[-1][1] < anchor.size:
        return ("mismatch", "size")
    size = log.checkpoints[-1][1]
    leaves = log.leaves(size)
    old = bytes.fromhex(anchor.root[len("sha256:"):])
    if size == anchor.size:
        return ("equal", size) if cerlog.root(leaves) == old else ("mismatch", "root")
    proof = cerlog.consistency_proof(leaves, anchor.size)
    if cerlog.verify_consistency(anchor.size, size, old, cerlog.root(leaves), proof):
        return ("grown", size, proof)
    return ("mismatch", "root")


# -- The tombstone pneuma/erasure@1 ------------------------------------------

# What a tombstone may list as remaining and as removed, in the schema's
# order (schemas/pneuma/erasure@1.json).
REMAINS = ("attestations", "checkpoints", "copies", "entry", "events", "exports", "idem-key", "object")
REMOVED = ("blob", "data-key", "idem-rows", "index-rows", "similarity")
# What every erasure leaves, whatever it found: the record's object and its
# entry stay in the log, and exports and backups made before it lie outside
# the vault, which keeps no list of them (contract reading 51).
ALWAYS = ("entry", "exports", "object")
# What an erasure found in the log that names the record: the classes it
# lists only when it found them.
FOUND = ("attestations", "checkpoints", "events")


def tombstone(record, by, at, generation, found, copies, kept):
    """The tombstone of an erasure of `record` by the person `by`, at `at`,
    leaving the key file at `generation`: a record of kind erasure, as
    ref.profile seals it. `found` names the classes of FOUND the erasure
    found; `copies` are the matching copies that stay, listed as a set;
    `kept` is the key built from a client event id the map keeps, if any.
    remains lists ALWAYS, each class found, copies when there is one, and
    idem-key when a key is kept; removed lists all five classes. Refused
    as `record` when the profile refuses the record."""
    assert set(found) <= set(FOUND), found
    copies = sorted(set(copies), key=lambda c: c.encode("utf-8"))
    remains = set(ALWAYS) | set(found)
    if copies:
        remains.add("copies")
    if kept:
        remains.add("idem-key")
    rec = {
        "kind": "erasure",
        "subject": {"type": "record", "key": record},
        "actor": {"kind": "human", "id": by},
        "at": at,
        "prev": [],
        "content": {"inline": {
            "generation": str(generation),
            "remains": [c for c in REMAINS if c in remains],
            "removed": list(REMOVED),
            "copies": copies,
            "kept": [kept.hex()] if kept else [],
        }},
        "data": {},
    }
    obj = profile.to_object(rec)
    if profile.check(obj):
        raise VaultError("record")
    return rec


def reapplied_event(tombstone_id, seq, size, at):
    """The erasure-reapplied event of a tombstone a restored vault writes
    again (section 17.3): its subject the tombstone, its actor the
    ingester, its `at` the batch's time, and inline the tombstone's seq in
    the anchored log and the anchor file's size."""
    return {"kind": "erasure-reapplied", "subject": {"type": "record", "key": tombstone_id},
            "actor": {"kind": "service", "id": profile.SERVICE}, "at": at, "prev": [],
            "content": {"inline": {"seq": str(seq), "size": str(size)}}, "data": {}}
