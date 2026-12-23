#!/usr/bin/env python3
"""Generate spikes/vectors/vault/ from docs/contracts/vault.md, parts 1
and 3.

The contract is the source. tools/ref/xchacha.py is a Python ChaCha20,
HChaCha20 and Poly1305, checked against the published vectors in its tests
and again here; tools/ref/vault.py holds the layouts. This script copies the
published AEAD vectors (RFC 8439 section 2.8.2, draft-irtf-cfrg-xchacha-03
appendix A.3.1), seals the blob and key-file vectors from seeded streams,
and asserts, before anything is written, that every sealed file opens to
what was sealed, parses back to its layout, and that each refusal gives its
code. The anchor file's vectors (section 14) play scripted logs on
tools/ref/cerlog.py, a model of the evidence store's MemLog signed with
tools/ref/ed25519.py, and crates/pneuma-vault/tests/vectors.rs plays each
script on the store's own MemLog and compares the bytes. The tombstone's vectors (section 15) give
the record an erasure appends from what it found, sealed by tools/ref/profile.py.
The recovery copy's vectors (section 16) seal a generation's KEK to a
recovery public key from a seed through tools/ref/x25519.py, which its tests
check against RFC 7748, and open each back with the recovery secret.

    python3 tools/make_vault_vectors.py           write the files
    python3 tools/make_vault_vectors.py --check   fail if a fresh run differs
"""

import hashlib
import json
import re
import sys

from ref import cerlog, ed25519, profile, run, vault, x25519, xchacha
from ref.vault import ROLES, Seeded, VaultError

ABOUT = "docs/contracts/vault.md"
CONTRACT = "vault"

# -- Section 1: the published AEAD vectors, copied exactly -------------------

# RFC 8439 section 2.8.2 and draft-irtf-cfrg-xchacha-03 appendix A.3.1 share
# the key, AAD and plaintext.
PUB_KEY = bytes.fromhex("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f")
PUB_AAD = bytes.fromhex("50515253c0c1c2c3c4c5c6c7")
PUB_TEXT = (b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, "
            b"sunscreen would be it.")
# RFC 8439 section 2.8.2: the 32-bit fixed-common part 07000000, then the IV.
RFC_NONCE = bytes.fromhex("070000004041424344454647")
RFC_CIPHERTEXT = bytes.fromhex(
    "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d6"
    "3dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b36"
    "92ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc"
    "3ff4def08e4b7a9de576d26586cec64b6116")
RFC_TAG = bytes.fromhex("1ae10b594f09e26a7e902ecbd0600691")
# draft-irtf-cfrg-xchacha-03 appendix A.3.1.
X_NONCE = bytes.fromhex("404142434445464748494a4b4c4d4e4f5051525354555657")
X_CIPHERTEXT = bytes.fromhex(
    "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb"
    "731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b452"
    "2f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff9"
    "21f9664c97637da9768812f615c68b13b52e")
X_TAG = bytes.fromhex("c0875924c1c7987947deafd8780acf49")


def text(b, note=""):
    out = {"utf8_hex": b.hex()}
    if note:
        out["note"] = note
    return out


def refused(code, fn):
    try:
        fn()
    except VaultError as err:
        assert err.code == code, f"expected {code}, got {err.code}"
        return code
    raise AssertionError(f"expected {code}, got no refusal")


def flip(b, at):
    out = bytearray(b)
    out[at] ^= 0x01
    return bytes(out)


def aead_cases():
    assert xchacha.seal(PUB_KEY, RFC_NONCE, PUB_AAD, PUB_TEXT) == RFC_CIPHERTEXT + RFC_TAG
    assert xchacha.xseal(PUB_KEY, X_NONCE, PUB_AAD, PUB_TEXT) == X_CIPHERTEXT + X_TAG
    assert xchacha.xopen(PUB_KEY, X_NONCE, PUB_AAD, X_CIPHERTEXT + X_TAG) == PUB_TEXT
    sealed = X_CIPHERTEXT + X_TAG

    def x_open(k, aad, s):
        return lambda: _x_open(k, aad, s)

    def seal_case(name, aead, nonce, ciphertext, tag):
        return {"name": name,
                "input": {"aead": aead, "key": PUB_KEY.hex(), "nonce": nonce.hex(), "aad": PUB_AAD.hex(),
                          "plaintext": text(PUB_TEXT)},
                "expect": {"ciphertext": ciphertext.hex(), "tag": tag.hex()}}

    def open_case(name, k, aad, s, code):
        return {"name": name,
                "input": {"aead": "xchacha20-poly1305", "key": k.hex(), "nonce": X_NONCE.hex(), "aad": aad.hex(),
                          "sealed": s.hex()},
                "error": refused(code, x_open(k, aad, s))}

    return [
        seal_case("V1-rfc8439-2.8.2", "chacha20-poly1305", RFC_NONCE, RFC_CIPHERTEXT, RFC_TAG),
        seal_case("V2-xchacha-draft-a.3.1", "xchacha20-poly1305", X_NONCE, X_CIPHERTEXT, X_TAG),
        open_case("V3-tag-altered", PUB_KEY, PUB_AAD, flip(sealed, len(sealed) - 16), "open-failed"),
        open_case("V4-aad-altered", PUB_KEY, flip(PUB_AAD, 0), sealed, "open-failed"),
        open_case("V5-key-31-bytes", PUB_KEY[:31], PUB_AAD, sealed, "short-key"),
        open_case("V6-key-33-bytes", PUB_KEY + b"\x00", PUB_AAD, sealed, "long-key"),
    ]


def _x_open(k, aad, s):
    k = vault.key(k)
    try:
        return xchacha.xopen(k, X_NONCE, aad, s)
    except xchacha.OpenError:
        raise VaultError("open-failed") from None


# -- Section 3: blobs --------------------------------------------------------

def seed(label):
    return hashlib.sha256(b"synthetic seed " + label).digest()


def record_id(label):
    return "sha256:" + hashlib.sha256(b"synthetic record " + label).hexdigest()


def idem(label):
    return hashlib.sha256(b"synthetic idempotency key " + label).digest()


WITNESS_KEY = hashlib.sha256(b"synthetic witness key").digest()


def make_blob(s, witness, idem_keys, redacted, record):
    """Seal one blob as the crate does: the salt first, then the blob id,
    the data key and the nonce."""
    stream = Seeded(s)
    salt = stream.draw(vault.SALT_LEN)
    plain = vault.blob_plain(salt, vault.witness_hash(WITNESS_KEY, witness), idem_keys, redacted)
    blob_id, data_key, nonce = stream.draw(16), stream.draw(32), stream.draw(24)
    return plain, blob_id, data_key, nonce, vault.seal_blob(blob_id, data_key, nonce, record, plain)


def blob_case(name, label, witness, idem_keys, redacted):
    s, record = seed(label), record_id(label)
    plain, blob_id, data_key, nonce, file = make_blob(s, witness, idem_keys, redacted, record)
    (salt, wh, got_idem, got_bytes), opened = vault.open_blob(file, blob_id, record, data_key)
    assert opened == plain and got_idem == idem_keys and got_bytes == redacted
    assert wh == vault.witness_hash(WITNESS_KEY, witness)
    case = {"name": name,
            "input": {"seed": s.hex(), "witness_key": WITNESS_KEY.hex(), "record": record,
                      "witness": text(witness), "idem_keys": [k.hex() for k in idem_keys],
                      "redacted": text(redacted)},
            "expect": {"salt": salt.hex(), "witness_hash": wh.hex(), "plaintext": plain.hex(),
                       "content_hash": vault.content_hash(plain), "blob_id": blob_id.hex(),
                       "data_key": data_key.hex(), "nonce": nonce.hex(), "file": file.hex()}}
    return case, (file, blob_id, record, data_key, nonce)


def open_blob_case(name, file, blob_id, record, data_key, code):
    return {"name": name,
            "input": {"file": file.hex(), "blob_id": blob_id.hex(), "record": record, "data_key": data_key.hex()},
            "error": refused(code, lambda: vault.open_blob(file, blob_id, record, data_key))}


def blob_cases():
    v7, (file, blob_id, record, data_key, nonce) = blob_case(
        "V7-turn-one-key", b"V7", b"The reply as the hook delivered it.\n",
        [idem(b"V7")], b"The reply as the hook delivered it.\n")
    v8, _ = blob_case("V8-two-keys-empty-bytes", b"V8", b"", [idem(b"V8a"), idem(b"V8b")], b"")
    v9, _ = blob_case("V9-no-keys", b"V9", b"A note: token=[redacted:secret-assign]",
                      [], b"A note: [redacted:secret-assign]")
    other = bytes(15) + b"\x01"
    bad_count = vault.blob_plain(bytes(32), bytes(32), [idem(b"V15")], b"")
    bad_count = bad_count[:64] + (2).to_bytes(4, "big") + bad_count[68:]
    short_plain = bytes(67)
    cases = [
        v7, v8, v9,
        open_blob_case("V10-other-record", file, blob_id, record_id(b"other"), data_key, "open-failed"),
        open_blob_case("V11-other-data-key", file, blob_id, record, flip(data_key, 31), "open-failed"),
        open_blob_case("V12-other-format", file.replace(b"pneuma-blob/0", b"pneuma-blob/1", 1), blob_id, record,
                       data_key, "bad-format"),
        open_blob_case("V13-cut-to-69-bytes", file[:vault.BLOB_MIN - 1], blob_id, record, data_key, "bad-layout"),
        open_blob_case("V14-other-blob-id", file, other, record, data_key, "wrong-blob"),
        open_blob_case("V15-count-past-the-end", vault.seal_blob(blob_id, data_key, nonce, record, bad_count),
                       blob_id, record, data_key, "bad-layout"),
        open_blob_case("V16-plaintext-67-bytes", vault.seal_blob(blob_id, data_key, nonce, record, short_plain),
                       blob_id, record, data_key, "bad-layout"),
        open_blob_case("V17-data-key-31-bytes", file, blob_id, record, data_key[:31], "short-key"),
        open_blob_case("V18-file-byte-altered", flip(file, len(file) - 1), blob_id, record, data_key, "open-failed"),
        open_blob_case("V19-file-of-format-id-only", file[:13], blob_id, record, data_key, "bad-format"),
        {"name": "V20-witness-key-31-bytes",
         "input": {"witness_key": WITNESS_KEY[:31].hex(), "witness": text(b"bytes")},
         "error": refused("short-key", lambda: vault.witness_hash(WITNESS_KEY[:31], b"bytes"))},
        open_blob_case("V39-blob-cut-to-70-bytes", file[:vault.BLOB_MIN], blob_id, record, data_key, "open-failed"),
    ]
    # The plaintext's layout round-trips, and a count that fits is read.
    assert vault.parse_blob_plain(vault.blob_plain(bytes(32), bytes(32), [], b"x"))[3] == b"x"
    return cases


# -- Section 4: key files ----------------------------------------------------

RECOVERY = hashlib.sha256(b"synthetic recovery public key").digest()


def data_keys(*labels):
    return {hashlib.sha256(b"synthetic blob id " + lb).digest()[:16]: hashlib.sha256(b"synthetic data key " + lb).digest()
            for lb in labels}


# The store key's seed a pneuma-keys/1 file seals (reading 80).
KEYS_STORE_SEED = hashlib.sha256(b"synthetic key file store seed").digest()


def create(s, data, store=None):
    """create_keys: the KEK, then the witness, id, term and snapshot keys,
    then the wrap nonces in body order and the outer nonce. With the store
    key's seed, which is given and never drawn, a pneuma-keys/1 file."""
    stream = Seeded(s)
    kek = stream.draw(32)
    named = {role: stream.draw(32) for role in ROLES}
    kf = vault.KeyFile(1, named, RECOVERY, data, store)
    body, file = vault.seal_keys(kf, kek, stream.draw)
    return kf, kek, body, file


def expect_keys(kf, kek, body, file):
    got, got_body = vault.open_keys(file, kf.generation, kek)
    assert got_body == body and got.named == kf.named and got.data == kf.data and got.recovery == kf.recovery
    assert got.store == kf.store
    assert vault.keys_generation(file) == kf.generation
    out = {"generation": str(kf.generation), "kek": kek.hex()}
    out.update({f"{role}_key": kf.named[role].hex() for role in ROLES})
    out["recovery"] = kf.recovery.hex()
    out["data"] = [{"blob_id": b.hex(), "key": kf.data[b].hex()} for b in sorted(kf.data)]
    if kf.store is not None:
        out["store_seed"] = kf.store.hex()
    out["body"] = body.hex()
    out["file"] = file.hex()
    return out


def open_keys_case(name, file, generation, kek, code):
    return {"name": name,
            "input": {"file": file.hex(), "generation": str(generation), "kek": kek.hex()},
            "error": refused(code, lambda: vault.open_keys(file, generation, kek))}


def keys_cases():
    s21 = seed(b"V21")
    kf21, kek21, body21, file21 = create(s21, {})
    data = data_keys(b"c", b"a", b"b")
    s22 = seed(b"V22")
    kf22, kek22, body22, file22 = create(s22, data)
    # The next generation drops one data key, as an erasure would: a new
    # KEK, then a new snapshot key, then the nonces.
    s23 = seed(b"V23")
    dropped = sorted(data)[1]
    stream = Seeded(s23)
    kek23 = stream.draw(32)
    named = dict(kf22.named, snapshot=stream.draw(32))
    kf23 = vault.KeyFile(2, named, RECOVERY, {b: k for b, k in data.items() if b != dropped})
    body23, file23 = vault.seal_keys(kf23, kek23, stream.draw)
    assert kf23.named["witness"] == kf22.named["witness"] and kf23.named["snapshot"] != kf22.named["snapshot"]

    def sealed_body(body, gen=1, kek=kek22):
        return vault.seal_body(gen, kek, bytes(range(24)), body)

    ids = sorted(data)
    entry = vault.BODY_MIN
    first, second = body22[entry:entry + vault.ENTRY_LEN], body22[entry + vault.ENTRY_LEN:entry + 2 * vault.ENTRY_LEN]
    swapped_order = body22[:entry] + second + first + body22[entry + 2 * vault.ENTRY_LEN:]
    twice = body22[:entry] + first + first + body22[entry + 2 * vault.ENTRY_LEN:]
    # Two wraps' blob ids exchanged: the ids stay in order, but each wrap's
    # AAD names the other id.
    crossed = (body22[:entry] + ids[0] + second[16:] + ids[1] + first[16:] + body22[entry + 2 * vault.ENTRY_LEN:])
    cases = [
        {"name": "V21-new-file-no-data-keys", "input": {"seed": s21.hex(), "recovery": RECOVERY.hex(), "data": []},
         "expect": expect_keys(kf21, kek21, body21, file21)},
        {"name": "V22-new-file-three-data-keys",
         "input": {"seed": s22.hex(), "recovery": RECOVERY.hex(),
                   "data": [{"blob_id": b.hex(), "key": k.hex()} for b, k in data.items()]},
         "expect": expect_keys(kf22, kek22, body22, file22)},
        {"name": "V23-next-generation-drops-a-key",
         "input": {"file": file22.hex(), "generation": "1", "kek": kek22.hex(), "seed": s23.hex(),
                   "drop": dropped.hex()},
         "expect": expect_keys(kf23, kek23, body23, file23)},
        open_keys_case("V24-other-kek", file22, 1, flip(kek22, 0), "open-failed"),
        open_keys_case("V25-generation-2-read-as-1", file23, 1, kek23, "wrong-generation"),
        open_keys_case("V26-other-format", file22.replace(b"pneuma-keys/0", b"pneuma-keys/9", 1), 1, kek22,
                       "bad-format"),
        open_keys_case("V27-cut-to-45-bytes", file22[:45], 1, kek22, "bad-layout"),
        open_keys_case("V28-cut-below-the-least-body", file21[:vault.KEYS_MIN - 1], 1, kek21, "bad-layout"),
        open_keys_case("V29-data-keys-out-of-order", sealed_body(swapped_order), 1, kek22, "bad-layout"),
        open_keys_case("V30-blob-id-twice", sealed_body(twice), 1, kek22, "bad-layout"),
        open_keys_case("V31-wraps-crossed", sealed_body(crossed), 1, kek22, "open-failed"),
        open_keys_case("V32-trailing-byte", sealed_body(body22 + b"\x00"), 1, kek22, "bad-layout"),
        open_keys_case("V33-count-one-short", sealed_body(body22[:entry - 4] + (2).to_bytes(4, "big")
                                                          + body22[entry:]), 1, kek22, "bad-layout"),
        open_keys_case("V34-kek-31-bytes", file22, 1, kek22[:31], "short-key"),
        open_keys_case("V35-kek-33-bytes", file22, 1, kek22 + b"\x00", "long-key"),
        open_keys_case("V36-body-byte-altered", flip(file22, vault.KEYS_HEADER), 1, kek22, "open-failed"),
        open_keys_case("V37-named-wrap-altered", sealed_body(flip(body22, vault.RECOVERY_LEN + 30)), 1, kek22,
                       "open-failed"),
        open_keys_case("V38-sealed-for-generation-2", sealed_body(body22, gen=2), 2, kek22, "open-failed"),
    ]
    cases += keys_1_cases(data)
    assert ids[0] < ids[1] < ids[2]
    return cases


def keys_1_cases(data):
    """Reading 80: pneuma-keys/1, the store key's seed wrapped after the
    four named keys. V40 is what create_keys writes; V41 the next
    generation of such a file holding three data keys, which keeps the
    seed; then what open refuses of it."""
    s40 = seed(b"V40")
    kf40, kek40, body40, file40 = create(s40, {}, KEYS_STORE_SEED)
    assert file40.startswith(b"pneuma-keys/1\x00") and len(body40) == len(create(s40, {})[2]) + vault.WRAP_LEN
    held, kek_held, _, file_held = create(seed(b"V41 held"), data, KEYS_STORE_SEED)
    s41 = seed(b"V41")
    dropped = sorted(data)[0]
    stream = Seeded(s41)
    kek41 = stream.draw(32)
    named = dict(held.named, snapshot=stream.draw(32))
    kf41 = vault.KeyFile(2, named, RECOVERY, {b: k for b, k in data.items() if b != dropped}, held.store)
    body41, file41 = vault.seal_keys(kf41, kek41, stream.draw)
    store_wrap = vault.RECOVERY_LEN + len(ROLES) * vault.WRAP_LEN
    return [
        {"name": "V40-new-file-with-the-store-key",
         "input": {"seed": s40.hex(), "recovery": RECOVERY.hex(), "store_seed": KEYS_STORE_SEED.hex(),
                   "data": []},
         "expect": expect_keys(kf40, kek40, body40, file40)},
        {"name": "V41-next-generation-keeps-the-store-key",
         "input": {"file": file_held.hex(), "generation": "1", "kek": kek_held.hex(), "seed": s41.hex(),
                   "drop": dropped.hex()},
         "expect": expect_keys(kf41, kek41, body41, file41)},
        open_keys_case("V42-cut-below-the-least-store-key-body", file40[:vault.KEYS_MIN_1 - 1], 1, kek40,
                       "bad-layout"),
        open_keys_case("V43-store-key-wrap-altered",
                       vault.seal_body(1, kek40, bytes(range(24)), flip(body40, store_wrap + 30), vault.KEYS_FORMAT),
                       1, kek40, "open-failed"),
        open_keys_case("V44-store-key-body-under-format-0", vault.seal_body(1, kek40, bytes(range(24)), body40), 1,
                       kek40, "bad-layout"),
    ]


# -- Section 14: the anchor file ---------------------------------------------

STORE_SEED = hashlib.sha256(b"synthetic store seed").digest()
OTHER_SEED = hashlib.sha256(b"synthetic other store seed").digest()
NOTE_SCHEMA = ("example/note@0", cerlog.digest({"about": "a synthetic note"}))


def note(n):
    """The canonical text of synthetic object n: a note about subject n."""
    inline = {"text": f"synthetic note {n}"}
    return cerlog.canonical(cerlog.seal({
        "v": "evidence/0", "op": "assert",
        "schema": {"ref": NOTE_SCHEMA[0], "hash": NOTE_SCHEMA[1]},
        "subject": {"system": "example", "type": "note", "key": f"n{n}"},
        "content": {"media_type": "application/json", "hash": cerlog.digest(inline), "inline": inline},
        "actor": {"id": "service:example", "kind": "service"},
        "at": f"2026-12-14T00:00:{n:02d}.000Z", "prev": []}))


def erasure(n):
    """The canonical text of the tombstone of an erasure of note n: a record
    of kind erasure the profile accepts, naming the note's id."""
    rec = vault.tombstone(json.loads(note(n))["id"], PERSON, f"2026-12-14T00:02:{n:02d}.000Z", 2, [], [], None)
    return profile.seal(rec)[1]


# The person's acts a script step names by its first letter.
ACTS = {"w": "withdraw", "r": "restore", "p": "copy"}


def act(name, n):
    """The canonical text of the person's act `name` on note n: a record of
    kind act the profile accepts, naming the note's id."""
    rec = {"kind": "act", "subject": {"type": "record", "key": json.loads(note(n))["id"]},
           "actor": {"kind": "human", "id": PERSON}, "at": f"2026-12-14T00:03:{n:02d}.000Z", "prev": [],
           "content": {"inline": {"act": name, "with": []}}, "data": {}}
    return profile.seal(rec)[1]


def script(steps, name="anchor-vault", s=STORE_SEED):
    """A log: its name, seed, one clock reading per batch and its steps,
    each "c" for a checkpoint, a note's number, "eN" for the tombstone of
    note N's erasure, or "wN", "rN" or "pN" for the person's withdrawal,
    restore or copy of note N. Each reading is a second past the last, with
    a fraction CER truncates."""
    out = []
    for step in steps:
        if step == "c":
            out.append({"checkpoint": "1"})
        elif isinstance(step, str) and step[0] in ACTS:
            out.append({"append": act(ACTS[step[0]], int(step[1:]))})
        elif isinstance(step, str):
            out.append({"append": erasure(int(step[1:]))})
        else:
            out.append({"append": note(step)})
    clock = [f"2026-12-14T00:01:{i:02d}.250500Z" for i in range(len(steps) + 1)]
    return {"name": name, "seed": s.hex(), "clock": clock, "steps": out}


def verdict(result):
    if result[0] == "mismatch":
        return {"verdict": "mismatch", "mismatch": result[1]}
    out = {"verdict": result[0], "size": str(result[1])}
    if result[0] == "grown":
        out["proof"] = [cerlog.to_text(d) for d in result[2]]
    return out


def check_case(name, log_script, anchor):
    got = vault.check_anchor_file(cerlog.play(log_script), anchor)
    return {"name": name, "input": {"log": log_script, "anchor_file": anchor.to_bytes().decode("ascii")},
            "expect": verdict(got)}


def parse_case(name, data, code):
    return {"name": name, "input": {"file": data.decode("ascii")},
            "error": refused(code, lambda: vault.parse_anchor(data))}


def listed_cases():
    """A25-A42: pneuma-anchor/0 still read, and the tombstones a
    pneuma-anchor/1 file lists (reading 72), each bound to the checkpoint's
    root by its entry's inclusion proof (reading 73)."""
    first = script([1, 2, "c"])
    a = vault.anchor_of(cerlog.play(first))
    old = a.replace(tombstones=None)
    erased = script([1, 2, "e1", 3, "c", 4, "e2", "c"])
    log = cerlog.play(erased)
    b = vault.anchor_of(log)
    data = b.to_bytes()
    assert [t["seq"] for t in b.tombstones] == [5, 10] and vault.parse_anchor(data).to_bytes() == data
    assert vault.signed_by(b) == log.signer
    middle = vault.anchor_of(cerlog.play(script([1, 2, "e1", 3, "c"])))
    assert [t["seq"] for t in middle.tombstones] == [5]
    first_t = b.tombstones[0]

    def edited(**changes):
        return b.replace(tombstones=[dict(first_t, **changes)] + b.tombstones[1:])

    # A note's entry listed as a tombstone, with its own valid proof.
    note_entry = log.entries[2]
    noted = edited(seq=3, id=note_entry[0]["ref"], entry=note_entry[1], object=log.objects[note_entry[0]["ref"]],
                   proof=[cerlog.to_text(d) for d in cerlog.inclusion_proof(log.leaves(b.size), 2)])
    v = json.loads(data.decode("ascii"))
    t0 = v["tombstones"][0]

    def layout(tombstones):
        return cerlog.canonical(dict(v, tombstones=tombstones)).encode("ascii")

    proof = list(first_t["proof"])
    proof[0] = proof[1]
    cases = [
        check_case("A25-anchor-0-still-read", first, old),
        {"name": "A26-tombstones-listed", "input": {"log": erased},
         "expect": {"file": data.decode("ascii"), "signer": log.signer,
                    "tombstones": [{"seq": str(t["seq"]), "id": t["id"]} for t in b.tombstones]}},
        check_case("A27-tombstones-equal-size", erased, b),
        check_case("A28-tombstones-grown", erased, middle),
        check_case("A29-tombstone-object-altered", erased,
                   edited(object=first_t["object"].replace(PERSON[-4:], "0000"))),
        check_case("A30-tombstone-proof-altered", erased, edited(proof=proof)),
        check_case("A31-tombstone-seq-not-its-entry-s", erased, edited(seq=4)),
        check_case("A32-tombstone-left-out-of-the-proof", erased, edited(proof=first_t["proof"][:-1])),
        check_case("A33-a-note-listed-as-a-tombstone", erased, noted),
        parse_case("A34-tombstones-not-a-list", layout("none"), "bad-layout"),
        parse_case("A35-tombstone-extra-member", layout([dict(t0, more="1")]), "bad-layout"),
        parse_case("A36-tombstones-out-of-order", layout(list(reversed(v["tombstones"]))), "bad-layout"),
        parse_case("A37-tombstone-past-the-size", layout([dict(t0, seq=str(b.size + 1))]), "bad-layout"),
        parse_case("A38-tombstone-seq-with-a-leading-zero", layout([dict(t0, seq="0" + t0["seq"])]),
                   "bad-layout"),
        parse_case("A39-tombstone-proof-not-hashes", layout([dict(t0, proof=["sha256:00"])]), "bad-layout"),
        parse_case("A40-tombstone-id-not-a-hash", layout([dict(t0, id=t0["id"].upper())]), "bad-layout"),
        check_case("A41-tombstone-object-another-tombstone-s", erased,
                   edited(object=b.tombstones[1]["object"])),
        parse_case("A42-tombstone-listed-twice", layout([t0, t0]), "bad-layout"),
    ]
    expected = {"A25": ("equal", "4"), "A27": ("equal", str(b.size)), "A28": ("grown", str(b.size)),
                "A29": "signature", "A30": "signature", "A31": "signature", "A32": "signature",
                "A33": "signature", "A41": "signature"}
    for case in cases:
        want = expected.get(case["name"].split("-")[0])
        if isinstance(want, tuple):
            assert (case["expect"]["verdict"], case["expect"]["size"]) == want, case
        elif want is not None:
            assert case["expect"] == {"verdict": "mismatch", "mismatch": want}, case
    return cases


def acts_cases():
    """A43-A53: pneuma-anchor/1 still read, and the person's withdrawals
    and restores a pneuma-anchor/2 file lists, each bound to the
    checkpoint's root as a tombstone is (reading 81)."""
    acted = script([1, 2, "w1", "p2", "r1", "e2", "c"])
    log = cerlog.play(acted)
    b = vault.anchor_of(log)
    data = b.to_bytes()
    assert [t["seq"] for t in b.acts] == [5, 7] and [t["seq"] for t in b.tombstones] == [8]
    assert vault.parse_anchor(data).to_bytes() == data and vault.signed_by(b) == log.signer
    assert b.format() == vault.ANCHOR_FORMAT and b.replace(acts=None).format() == vault.ANCHOR_FORMAT_1
    first = b.acts[0]

    def edited(**changes):
        return b.replace(acts=[dict(first, **changes)] + b.acts[1:])

    def listed(seq):
        entry, text, _ = log.entries[seq - 1]
        return {"seq": seq, "id": entry["ref"], "entry": text, "object": log.objects[entry["ref"]],
                "proof": [cerlog.to_text(d) for d in cerlog.inclusion_proof(log.leaves(b.size), seq - 1)]}

    copy = listed(6)
    tomb = listed(8)
    assert json.loads(copy["object"])["content"]["inline"]["act"] == "copy"
    proof = list(first["proof"])
    proof[0] = proof[1]
    v = json.loads(data.decode("ascii"))
    a0 = v["acts"][0]

    def layout(**changes):
        return cerlog.canonical(dict(v, **changes)).encode("ascii")

    one = dict(v, v=vault.ANCHOR_FORMAT_1)
    cases = [
        check_case("A43-anchor-1-still-read", acted, b.replace(acts=None)),
        {"name": "A44-acts-listed", "input": {"log": acted},
         "expect": {"file": data.decode("ascii"), "signer": log.signer,
                    "acts": [{"seq": str(t["seq"]), "id": t["id"]} for t in b.acts]}},
        check_case("A45-acts-equal-size", acted, b),
        check_case("A46-act-object-altered", acted, edited(object=first["object"].replace("withdraw", "restore"))),
        check_case("A47-act-proof-altered", acted, edited(proof=proof)),
        check_case("A48-a-copy-listed-as-an-act", acted, b.replace(acts=[b.acts[0], copy, b.acts[1]])),
        check_case("A49-a-tombstone-listed-as-an-act", acted, b.replace(acts=b.acts + [tomb])),
        parse_case("A50-acts-not-a-list", layout(acts="none"), "bad-layout"),
        parse_case("A51-acts-out-of-order", layout(acts=list(reversed(v["acts"]))), "bad-layout"),
        parse_case("A52-act-extra-member", layout(acts=[dict(a0, more="1")]), "bad-layout"),
        parse_case("A53-acts-in-a-format-1-file", cerlog.canonical(one).encode("ascii"), "bad-layout"),
    ]
    expected = {"A43": ("equal", str(b.size)), "A45": ("equal", str(b.size)), "A46": "signature",
                "A47": "signature", "A48": "signature", "A49": "signature"}
    for case in cases:
        want = expected.get(case["name"].split("-")[0])
        if isinstance(want, tuple):
            assert (case["expect"]["verdict"], case["expect"]["size"]) == want, case
        elif want is not None:
            assert case["expect"] == {"verdict": "mismatch", "mismatch": want}, case
    return cases


def anchor_cases():
    first = script([1, 2, "c"])
    log = cerlog.play(first)
    a = vault.anchor_of(log)
    data = a.to_bytes()
    assert vault.parse_anchor(data).to_bytes() == data
    assert vault.signed_by(a) == log.signer and ed25519.verify(
        ed25519.public_key(STORE_SEED), b"", ed25519.sign(STORE_SEED, b""))
    grown = script([1, 2, "c", 3, "c", 4, 5, "c"])
    behind = cerlog.play(grown)
    newest = vault.anchor_of(behind)
    # The same genesis with another note at seq 4.
    other = cerlog.play(script([1, 6, "c"]))
    other_anchor = vault.anchor_of(other)
    named = vault.anchor_of(cerlog.play(script([1, 2, "c"], name="other-vault")))
    # The witness line's signature with its first character changed.
    at = a.signature.index('"sig":"') + 7
    sig = a.signature[:at] + ("B" if a.signature[at] == "A" else "A") + a.signature[at + 1:]
    foreign = cerlog.play(script([1, 2, "c"], s=OTHER_SEED))
    signed_by_other = a.replace(store_key=foreign.key, signature=cerlog.canonical(cerlog.attest(
        OTHER_SEED, json.loads(a.checkpoint)["id"], "witness", log.signer, json.loads(a.checkpoint)["at"])))
    assert vault.signed_by(signed_by_other) == log.signer
    v = json.loads(data.decode("ascii"))

    def layout(**changes):
        return cerlog.canonical(dict(v, **changes)).encode("ascii")

    cases = [
        {"name": "A1-anchor-of-the-newest-checkpoint", "input": {"log": first},
         "expect": {"file": data.decode("ascii"), "log_id": a.log_id, "store_key": a.store_key,
                    "size": str(a.size), "head": a.head, "root": a.root, "signer": log.signer}},
        {"name": "A2-log-with-no-checkpoint", "input": {"log": script([1, 2])},
         "error": refused("no-checkpoint", lambda: vault.anchor_of(cerlog.play(script([1, 2]))))},
        check_case("A3-equal-size", first, a),
        check_case("A4-equal-size-entries-after", script([1, 2, "c", 3]), a),
        check_case("A5-grown", grown, a),
        check_case("A6-grown-from-the-middle", grown, vault.anchor_of(cerlog.play(script([1, 2, "c", 3, "c"])))),
        check_case("A7-other-log-id", first, named),
        check_case("A8-signature-altered", first, a.replace(signature=sig)),
        check_case("A9-other-store-key", first, signed_by_other),
        check_case("A10-size-not-the-checkpoint-s", first, a.replace(size=a.size - 1)),
        check_case("A11-root-not-the-checkpoint-s", first, a.replace(root=newest.root)),
        check_case("A12-log-behind-the-anchor", first, newest),
        check_case("A13-log-without-a-checkpoint", script([1, 2]), a),
        check_case("A14-other-entries-at-equal-size", script([1, 6, "c"]), a),
        check_case("A15-other-entries-after-growth", grown, other_anchor),
        parse_case("A16-not-json", data[:-1], "bad-format"),
        parse_case("A17-other-format", layout(v="pneuma-anchor/9"), "bad-format"),
        parse_case("A17-version-array", layout(v=[]), "bad-format"),
        parse_case("A17-version-object", layout(v={}), "bad-format"),
        parse_case("A18-not-canonical", data.replace(b'","head"', b'", "head"', 1), "bad-layout"),
        parse_case("A19-extra-member", layout(more="none"), "bad-layout"),
        parse_case("A20-size-with-a-leading-zero", layout(size="0" + str(a.size)), "bad-layout"),
        parse_case("A21-size-zero", layout(size="0"), "bad-layout"),
        parse_case("A22-size-past-2-to-the-53", layout(size=str(2 ** 53)), "bad-layout"),
        parse_case("A23-head-not-a-hash", layout(head=a.head.upper()), "bad-layout"),
        parse_case("A24-store-key-not-a-key", layout(store_key=a.store_key + "A"), "bad-layout"),
    ]
    # Size 2^53 - 1 is read; the check refuses it later.
    assert vault.parse_anchor(layout(size=str(2 ** 53 - 1))).size == 2 ** 53 - 1
    # A size held as a JSON number is not a string member.
    numbered = data.decode("ascii").replace(f'"size":"{a.size}"', f'"size":{a.size}').encode("ascii")
    assert refused("bad-layout", lambda: vault.parse_anchor(numbered)) == "bad-layout"
    expected = {"A3": ("equal", "4"), "A5": ("grown", "11"), "A7": "log-id", "A8": "signature",
                "A9": "signature", "A10": "signature", "A11": "signature", "A12": "size", "A13": "size",
                "A14": "root", "A15": "root"}
    for case in cases:
        want = expected.get(case["name"].split("-")[0])
        if isinstance(want, tuple):
            assert (case["expect"]["verdict"], case["expect"]["size"]) == want, case
        elif want is not None:
            assert case["expect"] == {"verdict": "mismatch", "mismatch": want}, case
    return cases + listed_cases() + acts_cases()


# -- Section 15: tombstones --------------------------------------------------

PERSON = "human:" + hashlib.sha256(b"synthetic person").hexdigest()[:32]
ERASED_AT = "2026-12-15T09:30:00.250Z"


def tombstone_case(name, label, generation, found, copies, kept, by=PERSON):
    """A tombstone of the synthetic record `label`, from what its erasure
    found, or the profile's refusal."""
    record = record_id(label)
    case = {"name": name,
            "input": {"record": record, "by": by, "at": ERASED_AT, "generation": str(generation),
                      "found": list(found), "copies": list(copies), "kept": [k.hex() for k in kept]}}
    try:
        rec = vault.tombstone(record, by, ERASED_AT, generation, found, copies, kept[0] if kept else None)
    except VaultError as err:
        case["error"] = err.code
        return case
    rid, canonical = profile.seal(rec)
    inline = rec["content"]["inline"]
    assert inline["copies"] == sorted(set(copies)) and list(inline["removed"]) == list(vault.REMOVED)
    case["expect"] = {"remains": inline["remains"], "canonical": canonical, "id": rid}
    return case


def tombstone_cases():
    copies = [record_id(b"T2 paste"), record_id(b"T2 sibling")]
    cases = [
        tombstone_case("T1-nothing-names-it", b"T1", 2, [], [], []),
        tombstone_case("T2-every-class", b"T2", 7, ["attestations", "checkpoints", "events"],
                       list(reversed(copies)) + [copies[0]], [idem(b"T2")]),
        tombstone_case("T3-copies-that-stay", b"T3", 3, ["events"], copies, []),
        tombstone_case("T4-a-key-kept", b"T4", 4, ["checkpoints"], [], [idem(b"T4")]),
        tombstone_case("T5-by-an-agent", b"T5", 2, [], [], [], by="agent:" + PERSON[6:]),
        tombstone_case("T6-by-a-short-id", b"T6", 2, [], [], [], by=PERSON[:-1]),
        tombstone_case("T7-1025-copies", b"T7", 2, ["events"],
                       [record_id(b"T7 copy %d" % i) for i in range(1025)], []),
    ]
    # The classes found are what remains beside the three always listed.
    assert cases[0]["expect"]["remains"] == ["entry", "exports", "object"]
    assert cases[1]["expect"]["remains"] == list(vault.REMAINS)
    assert [c.get("error") for c in cases[4:]] == ["record"] * 3
    return cases


# -- Section 16: the recovery copy -------------------------------------------

RECOVERY_SECRET = hashlib.sha256(b"synthetic recovery secret").digest()
# RFC 7748 section 6.1: Alice's private key and its published public key.
ALICE = bytes.fromhex("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a")
ALICE_PUBLIC = bytes.fromhex("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a")
# u = 1, a point of small order.
LOW_ORDER = (1).to_bytes(32, "little")


def recovery_kek(label):
    return hashlib.sha256(b"synthetic recovery KEK " + label).digest()


def copy_case(name, label, secret, generation):
    """A copy of a KEK sealed from a seed to the public key of `secret`,
    opened back with it."""
    s, kek, public = seed(label), recovery_kek(label), x25519.public_key(secret)
    stream = Seeded(s)
    ephemeral_secret, shared, wrap_key, file = vault.seal_recovery(generation, kek, public, stream.draw)
    nonce = file[vault.RECOVERY_HEADER:vault.RECOVERY_HEADER + vault.NONCE_LEN]
    assert Seeded(s).draw(56) == ephemeral_secret + nonce
    assert len(file) == vault.RECOVERY_FILE_LEN
    assert vault.open_recovery(file, secret) == (generation, kek)
    ephemeral = x25519.public_key(ephemeral_secret)
    assert x25519.x25519(secret, ephemeral) == shared
    return {"name": name,
            "input": {"seed": s.hex(), "recovery_secret": secret.hex(), "generation": str(generation),
                      "kek": kek.hex()},
            "expect": {"recovery_public": public.hex(), "ephemeral_secret": ephemeral_secret.hex(),
                       "ephemeral_public": ephemeral.hex(), "shared": shared.hex(), "wrap_key": wrap_key.hex(),
                       "nonce": nonce.hex(), "file": file.hex()}}, file


def open_copy_case(name, file, secret, code):
    return {"name": name,
            "input": {"file": file.hex(), "recovery_secret": secret.hex()},
            "error": refused(code, lambda: vault.open_recovery(file, secret))}


def recovery_cases():
    r1, file = copy_case("R1-a-copy-from-a-seed", b"R1", RECOVERY_SECRET, 1)
    r2, _ = copy_case("R2-to-rfc-7748s-alice", b"R2", ALICE, 7)
    assert r2["expect"]["recovery_public"] == ALICE_PUBLIC.hex()
    r3, _ = copy_case("R3-the-largest-generation", b"R3", RECOVERY_SECRET, 2 ** 64 - 1)
    head = len(vault.RECOVERY_FORMAT) + 1
    other = hashlib.sha256(b"synthetic other recovery secret").digest()
    s14 = seed(b"R14")
    cases = [
        r1, r2, r3,
        open_copy_case("R4-another-secret", file, other, "open-failed"),
        open_copy_case("R5-other-format", file.replace(b"pneuma-recovery/0", b"pneuma-recovery/9", 1),
                       RECOVERY_SECRET, "bad-format"),
        open_copy_case("R6-cut-by-a-byte", file[:-1], RECOVERY_SECRET, "bad-layout"),
        open_copy_case("R7-a-trailing-byte", file + b"\x00", RECOVERY_SECRET, "bad-layout"),
        open_copy_case("R8-generation-altered", flip(file, head + 7), RECOVERY_SECRET, "open-failed"),
        open_copy_case("R9-ephemeral-key-of-low-order",
                       file[:head + 8] + LOW_ORDER + file[head + 8 + 32:], RECOVERY_SECRET, "low-order-key"),
        open_copy_case("R10-ephemeral-key-altered", flip(file, head + 8), RECOVERY_SECRET, "open-failed"),
        open_copy_case("R11-sealed-byte-altered", flip(file, vault.RECOVERY_HEADER + vault.NONCE_LEN),
                       RECOVERY_SECRET, "open-failed"),
        open_copy_case("R12-secret-31-bytes", file, RECOVERY_SECRET[:31], "short-key"),
        open_copy_case("R13-format-id-alone", file[:head], RECOVERY_SECRET, "bad-layout"),
        {"name": "R14-sealed-to-a-low-order-key",
         "input": {"seed": s14.hex(), "recovery_public": LOW_ORDER.hex(), "generation": "1",
                   "kek": recovery_kek(b"R14").hex()},
         "error": refused("low-order-key", lambda: vault.seal_recovery(1, recovery_kek(b"R14"), LOW_ORDER,
                                                                         Seeded(s14).draw))},
        open_copy_case("R15-secret-33-bytes", file, RECOVERY_SECRET + b"\x00", "long-key"),
    ]
    return cases


# -- Section 11.4: a snapshot sealed in pieces -------------------------------

PIECES_ROLE = b"exact-index"
PIECES_KEY = seed(b"snapshot key")
PIECES_CONTEXT = b'["a synthetic binding of one checked open"]'


def pieces_body(label, length):
    """A body: the first `length` bytes of the seeded stream of a label's
    seed."""
    return Seeded(seed(label)).draw(length)


def pieces_start():
    return len(vault.pieces_header(PIECES_ROLE, 0)) + vault.PIECE_PREFIX_LEN


def pieces_of(file):
    """A file's sealed pieces, in order."""
    at = pieces_start()
    return [file[i:i + vault.SEALED_PIECE_LEN] for i in range(at, len(file), vault.SEALED_PIECE_LEN)]


def snapshot_cases():
    start = pieces_start()
    sealed_len = vault.SEALED_PIECE_LEN
    made = {}

    def seal_case(name, label, length, seq, whole):
        body = pieces_body(label, length)
        prefix = Seeded(seed(label + b" prefix")).draw(vault.PIECE_PREFIX_LEN)
        file = vault.seal_pieces(PIECES_ROLE, seq, PIECES_CONTEXT, body, PIECES_KEY, prefix)
        assert vault.open_pieces(file, PIECES_ROLE, PIECES_CONTEXT, PIECES_KEY) == (seq, body), name
        pieces = pieces_of(file)
        assert len(file) == start + length + len(pieces) * vault.TAG_LEN, name
        made[name] = (file, body, prefix, seq)
        expect = {"pieces": str(len(pieces)), "length": str(len(file)),
                  "sha256": hashlib.sha256(file).hexdigest(),
                  "header": file[:start - vault.PIECE_PREFIX_LEN].hex(), "prefix": prefix.hex(),
                  "tags": [p[-vault.TAG_LEN:].hex() for p in pieces]}
        if whole:
            expect["file"] = file.hex()
        return {"name": name,
                "input": {"role": text(PIECES_ROLE), "seq": str(seq), "key": PIECES_KEY.hex(),
                          "context": text(PIECES_CONTEXT),
                          "body": {"seed": seed(label).hex(), "length": str(length)},
                          "prefix_seed": seed(label + b" prefix").hex()},
                "expect": expect}

    seals = [
        seal_case("V45-two-whole-pieces-and-five-bytes", b"three pieces", 2 * vault.PIECE_LEN + 5, 7, False),
        seal_case("V46-an-empty-body-is-one-empty-piece", b"empty", 0, 1, True),
        seal_case("V47-one-whole-piece-is-the-last", b"one piece", vault.PIECE_LEN, 2, False),
        seal_case("V48-five-bytes", b"five bytes", 5, 3, True),
    ]
    base, body, prefix, seq = made["V45-two-whole-pieces-and-five-bytes"]
    own = pieces_of(base)
    assert [len(p) for p in own] == [sealed_len, sealed_len, 5 + vault.TAG_LEN]
    other_prefix = Seeded(seed(b"another snapshot's prefix")).draw(vault.PIECE_PREFIX_LEN)
    other = pieces_of(vault.seal_pieces(PIECES_ROLE, seq, PIECES_CONTEXT, body, PIECES_KEY, other_prefix))
    assert other_prefix != prefix and other[1] != own[1]

    def ordered(order):
        return base[:start] + b"".join(own[i] for i in order)

    def refusal(name, code, edit, file, role=PIECES_ROLE, context=PIECES_CONTEXT, key=PIECES_KEY):
        asked = {}
        if role != PIECES_ROLE:
            asked["role"] = text(role)
        if context != PIECES_CONTEXT:
            asked["context"] = text(context)
        if key != PIECES_KEY:
            asked["key"] = key.hex()
        return {"name": name,
                "input": {"of": "V45-two-whole-pieces-and-five-bytes", "edit": edit, "open": asked,
                          "sha256": hashlib.sha256(file).hexdigest()},
                "error": refused(code, lambda: vault.open_pieces(file, role, context, key))}

    def pieces_edit(order):
        return {"pieces": [str(i) for i in order]}

    seq_at = start - vault.PIECE_PREFIX_LEN - 1
    # One whole piece that is not the last, then an empty last piece: a
    # second form of V47's body, sealed as the format would seal it.
    one, one_body, one_prefix, one_seq = made["V47-one-whole-piece-is-the-last"]
    aad = vault.pieces_header(PIECES_ROLE, one_seq) + PIECES_CONTEXT
    two_forms = (one[:start] + vault.seal_piece(PIECES_KEY, one_prefix, 0, False, aad, one_body)
                 + vault.seal_piece(PIECES_KEY, one_prefix, 1, True, aad, b""))
    empty_last = {"name": "V62-an-empty-last-piece-after-a-whole-one",
                  "input": {"of": "V47-one-whole-piece-is-the-last", "edit": {"empty_last": "1"}, "open": {},
                            "sha256": hashlib.sha256(two_forms).hexdigest()},
                  "error": refused("bad-layout", lambda: vault.open_pieces(two_forms, PIECES_ROLE, PIECES_CONTEXT,
                                                                           PIECES_KEY))}
    return seals + [
        refusal("V49-the-first-piece-missing", "open-failed", pieces_edit([1, 2]), ordered([1, 2])),
        refusal("V50-a-middle-piece-missing", "open-failed", pieces_edit([0, 2]), ordered([0, 2])),
        refusal("V51-two-pieces-swapped", "open-failed", pieces_edit([1, 0, 2]), ordered([1, 0, 2])),
        refusal("V52-a-piece-repeated", "open-failed", pieces_edit([0, 1, 1, 2]), ordered([0, 1, 1, 2])),
        refusal("V53-cut-off-after-a-whole-piece", "open-failed", pieces_edit([0, 1]), ordered([0, 1])),
        refusal("V54-cut-off-inside-the-last-piece", "open-failed", {"cut": str(len(base) - 1)}, base[:-1]),
        refusal("V55-another-snapshot-s-piece", "open-failed", {"piece": "1", "prefix": other_prefix.hex()},
                base[:start] + own[0] + other[1] + own[2]),
        refusal("V56-another-context", "open-failed", {}, base, context=b'["another open"]'),
        refusal("V57-another-seq-in-the-header", "open-failed", {"flip": str(seq_at)}, flip(base, seq_at)),
        refusal("V58-another-role", "bad-format", {}, base, role=b"idem"),
        refusal("V59-the-first-format-s-id", "bad-format", {"flip": "16"}, flip(base, 16)),
        refusal("V60-only-the-header-and-the-prefix", "bad-layout", {"cut": str(start)}, base[:start]),
        refusal("V61-a-last-piece-shorter-than-a-tag", "bad-layout", {"cut": str(start + 2 * sealed_len + 3)},
                base[:start + 2 * sealed_len + 3]),
        empty_last,
        refusal("V63-another-key", "open-failed", {}, base, key=seed(b"another snapshot key")),
    ]


ERROR_LINE = re.compile(r"^- \*\*Error codes\.\*\* `VaultError::ALL`, in this order: (.*)$", re.M)


def contract_problems(markdown, files):
    """The contract's list of error codes is ERRORS, in order."""
    found = ERROR_LINE.search(markdown)
    if not found:
        return ["no \"Error codes\" line in Conformance"]
    listed = tuple(re.findall(r"`([a-z-]+)`", found.group(1)))
    if listed != vault.ERRORS:
        return [f"Conformance lists {listed}; tools/ref/vault.py has {vault.ERRORS}"]
    return []


def build():
    def envelope(section, cases):
        return {"about": f"{ABOUT} {section}", "contract": CONTRACT, "version": "1", "cases": cases}

    return {
        "aead.json": envelope("section 1", aead_cases()),
        "blob.json": envelope("section 3", blob_cases()),
        "keys.json": envelope("section 4", keys_cases()),
        "snapshot.json": envelope("section 11.4", snapshot_cases()),
        "anchor-file.json": envelope("section 14", anchor_cases()),
        "tombstone.json": envelope("section 15", tombstone_cases()),
        "recovery.json": envelope("section 16", recovery_cases()),
    }


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build, errors=vault.ERRORS, contract_checks=contract_problems))
