#!/usr/bin/env python3
"""Generate spikes/vectors/vault/ from docs/contracts/vault.md, part 1.

The contract is the source. tools/ref/xchacha.py is a Python ChaCha20,
HChaCha20 and Poly1305, checked against the published vectors in its tests
and again here; tools/ref/vault.py holds the layouts. This script copies the
published AEAD vectors (RFC 8439 section 2.8.2, draft-irtf-cfrg-xchacha-03
appendix A.3.1), seals the blob and key-file vectors from seeded streams,
and asserts, before anything is written, that every sealed file opens to
what was sealed, parses back to its layout, and that each refusal gives its
code.

    python3 tools/make_vault_vectors.py           write the files
    python3 tools/make_vault_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract.
"""

import hashlib
import re
import sys

from ref import run, vault, xchacha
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


def create(s, data):
    """create_keys: the KEK, then the witness, id, term and snapshot keys,
    then the wrap nonces in body order and the outer nonce."""
    stream = Seeded(s)
    kek = stream.draw(32)
    named = {role: stream.draw(32) for role in ROLES}
    kf = vault.KeyFile(1, named, RECOVERY, data)
    body, file = vault.seal_keys(kf, kek, stream.draw)
    return kf, kek, body, file


def expect_keys(kf, kek, body, file):
    got, got_body = vault.open_keys(file, kf.generation, kek)
    assert got_body == body and got.named == kf.named and got.data == kf.data and got.recovery == kf.recovery
    assert vault.keys_generation(file) == kf.generation
    out = {"generation": str(kf.generation), "kek": kek.hex()}
    out.update({f"{role}_key": kf.named[role].hex() for role in ROLES})
    out["recovery"] = kf.recovery.hex()
    out["data"] = [{"blob_id": b.hex(), "key": kf.data[b].hex()} for b in sorted(kf.data)]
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
    assert ids[0] < ids[1] < ids[2]
    return cases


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
    }


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], CONTRACT, build, errors=vault.ERRORS, contract_checks=contract_problems))
