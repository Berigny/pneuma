"""tools/ref/vault.py: the seeded stream, the blob and key-file layouts, the
tombstone, the recovery copy, and each refusal's code
(docs/contracts/vault.md, sections 2 to 4, 15.3 and 16)."""

import hashlib
import unittest

from ref import vault, x25519
from ref.vault import Seeded, VaultError

RECORD = "sha256:" + "ab" * 32
KEK = bytes(range(32))


def code(fn):
    try:
        fn()
    except VaultError as err:
        return err.code
    return "ok"


class Stream(unittest.TestCase):
    def test_draws_do_not_depend_on_how_they_are_cut(self):
        whole = Seeded(b"seed").draw(100)
        s = Seeded(b"seed")
        self.assertEqual(b"".join(s.draw(n) for n in (1, 31, 32, 7, 29)), whole)
        self.assertEqual(whole[:32], hashlib.sha256(b"seed" + bytes(8)).digest())
        self.assertEqual(whole[32:64], hashlib.sha256(b"seed" + (1).to_bytes(8, "big")).digest())


class Keys(unittest.TestCase):
    def test_a_key_is_32_bytes(self):
        self.assertEqual(code(lambda: vault.key(bytes(31))), "short-key")
        self.assertEqual(code(lambda: vault.key(bytes(33))), "long-key")
        self.assertEqual(vault.key(bytes(32)), bytes(32))

    def test_errors_are_unique_kebab_codes(self):
        self.assertEqual(len(set(vault.ERRORS)), len(vault.ERRORS))
        for c in vault.ERRORS:
            self.assertRegex(c, r"^[a-z]+(-[a-z]+)*$")


class Blob(unittest.TestCase):
    def setUp(self):
        self.plain = vault.blob_plain(bytes(32), bytes(range(32)), [bytes([7]) * 32], b"bytes")
        self.blob_id, self.key, self.nonce = bytes(16), bytes([1]) * 32, bytes(24)
        self.file = vault.seal_blob(self.blob_id, self.key, self.nonce, RECORD, self.plain)

    def test_layout(self):
        self.assertEqual(len(self.plain), 68 + 32 + 5)
        self.assertEqual(self.plain[64:68], (1).to_bytes(4, "big"))
        self.assertEqual(self.file[:14], b"pneuma-blob/0\x00")
        self.assertEqual(len(self.file), vault.BLOB_HEADER + len(self.plain) + 16)
        self.assertEqual(vault.BLOB_MIN, 70)
        (salt, witness, idem, rest), plain = vault.open_blob(self.file, self.blob_id, RECORD, self.key)
        self.assertEqual((salt, witness, idem, rest), (bytes(32), bytes(range(32)), [bytes([7]) * 32], b"bytes"))
        self.assertEqual(plain, self.plain)

    def test_refusals_in_order(self):
        f, b, k = self.file, self.blob_id, self.key
        self.assertEqual(code(lambda: vault.open_blob(f, b, RECORD, k[:31])), "short-key")
        self.assertEqual(code(lambda: vault.open_blob(b"pneuma-blob/0", b, RECORD, k)), "bad-format")
        self.assertEqual(code(lambda: vault.open_blob(f[:69], b, RECORD, k)), "bad-layout")
        self.assertEqual(code(lambda: vault.open_blob(f, bytes(15) + b"\x01", RECORD, k)), "wrong-blob")
        self.assertEqual(code(lambda: vault.open_blob(f, b, "sha256:" + "cd" * 32, k)), "open-failed")
        self.assertEqual(code(lambda: vault.parse_blob_plain(bytes(67))), "bad-layout")
        self.assertEqual(vault.parse_blob_plain(bytes(68)), (bytes(32), bytes(32), [], b""))

    def test_content_hash(self):
        self.assertEqual(vault.content_hash(b""), "sha256:" + hashlib.sha256(b"").hexdigest())


class KeyFile(unittest.TestCase):
    def setUp(self):
        named = {r: bytes([i]) * 32 for i, r in enumerate(vault.ROLES)}
        data = {bytes([9]) * 16: bytes([9]) * 32, bytes([3]) * 16: bytes([3]) * 32}
        self.kf = vault.KeyFile(5, named, bytes([8]) * 32, data)
        self.body, self.file = vault.seal_keys(self.kf, KEK, Seeded(b"k").draw)

    def test_layout(self):
        self.assertEqual(vault.KEYS_MIN, 386)
        self.assertEqual(len(self.body), vault.BODY_MIN + 2 * vault.ENTRY_LEN)
        self.assertEqual(self.body[vault.BODY_MIN:vault.BODY_MIN + 16], bytes([3]) * 16)
        self.assertEqual(self.file[:22], b"pneuma-keys/0\x00" + (5).to_bytes(8, "big"))
        self.assertEqual(vault.keys_generation(self.file), 5)
        kf, body = vault.open_keys(self.file, 5, KEK)
        self.assertEqual(body, self.body)
        self.assertEqual((kf.named, kf.recovery, kf.data), (self.kf.named, self.kf.recovery, self.kf.data))

    def test_refusals_in_order(self):
        f = self.file
        self.assertEqual(code(lambda: vault.open_keys(f, 5, KEK[:31])), "short-key")
        self.assertEqual(code(lambda: vault.open_keys(b"pneuma-keys/", 5, KEK)), "bad-format")
        self.assertEqual(code(lambda: vault.open_keys(f[:385], 5, KEK)), "bad-layout")
        self.assertEqual(code(lambda: vault.open_keys(f, 4, KEK)), "wrong-generation")
        self.assertEqual(code(lambda: vault.open_keys(f, 5, bytes(32))), "open-failed")
        reordered = self.body[:vault.BODY_MIN] + self.body[vault.BODY_MIN + vault.ENTRY_LEN:] \
            + self.body[vault.BODY_MIN:vault.BODY_MIN + vault.ENTRY_LEN]
        bad = vault.seal_body(5, KEK, bytes(24), reordered)
        self.assertEqual(code(lambda: vault.open_keys(bad, 5, KEK)), "bad-layout")
        moved = vault.seal_body(6, KEK, bytes(24), self.body)
        self.assertEqual(code(lambda: vault.open_keys(moved, 6, KEK)), "open-failed")


class Tombstones(unittest.TestCase):
    PERSON = "human:" + "5e" * 16
    AT = "2026-12-15T00:00:00.000Z"

    def inline(self, found=(), copies=(), kept=None, by=PERSON):
        rec = vault.tombstone(RECORD, by, self.AT, 3, list(found), list(copies), kept)
        self.assertEqual(rec["kind"], "erasure")
        self.assertEqual(rec["subject"], {"type": "record", "key": RECORD})
        self.assertEqual(rec["actor"], {"kind": "human", "id": by})
        return rec["content"]["inline"]

    def test_three_classes_always_remain_and_five_are_removed(self):
        inline = self.inline()
        self.assertEqual(inline["remains"], ["entry", "exports", "object"])
        self.assertEqual(inline["removed"], list(vault.REMOVED))
        self.assertEqual((inline["generation"], inline["copies"], inline["kept"]), ("3", [], []))

    def test_each_class_found_remains(self):
        for found in vault.FOUND:
            self.assertIn(found, self.inline(found=[found])["remains"])
        other = "sha256:" + "cd" * 32
        inline = self.inline(copies=[other, other], kept=bytes(range(32)))
        self.assertEqual(inline["remains"], ["copies", "entry", "exports", "idem-key", "object"])
        self.assertEqual(inline["copies"], [other])
        self.assertEqual(inline["kept"], [bytes(range(32)).hex()])

    def test_the_profile_refuses_what_it_would_not_take(self):
        agent = "agent:" + "5e" * 16
        self.assertEqual(code(lambda: self.inline(by=agent)), "record")
        many = ["sha256:%064x" % i for i in range(1025)]
        self.assertEqual(code(lambda: self.inline(copies=many)), "record")


class Recovery(unittest.TestCase):
    SECRET = hashlib.sha256(b"a test recovery secret").digest()

    def copy(self, generation=4, kek=KEK):
        public = x25519.public_key(self.SECRET)
        return vault.seal_recovery(generation, kek, public, Seeded(b"copy").draw)

    def test_a_copy_opens_with_the_secret_alone(self):
        ephemeral, shared, wrap_key, file = self.copy()
        self.assertEqual(len(file), vault.RECOVERY_FILE_LEN)
        self.assertEqual(vault.open_recovery(file, self.SECRET), (4, KEK))
        # The first draw is the ephemeral secret, whose public key the
        # header holds; the second is the nonce.
        drawn = Seeded(b"copy").draw(56)
        self.assertEqual(drawn[:32], ephemeral)
        self.assertEqual(file[vault.RECOVERY_HEADER - 32:vault.RECOVERY_HEADER], x25519.public_key(ephemeral))
        self.assertEqual(file[vault.RECOVERY_HEADER:vault.RECOVERY_HEADER + 24], drawn[32:])
        self.assertEqual(shared, x25519.x25519(self.SECRET, x25519.public_key(ephemeral)))
        self.assertEqual(len(wrap_key), 32)

    def test_each_copy_draws_its_own_ephemeral_key(self):
        public = x25519.public_key(self.SECRET)
        draw = Seeded(b"twice").draw
        one = vault.seal_recovery(1, KEK, public, draw)[3]
        two = vault.seal_recovery(1, KEK, public, draw)[3]
        self.assertNotEqual(one[:vault.RECOVERY_HEADER], two[:vault.RECOVERY_HEADER])

    def test_refusals_in_order(self):
        file = self.copy()[3]
        other = hashlib.sha256(b"another secret").digest()
        self.assertEqual(code(lambda: vault.open_recovery(file, other)), "open-failed")
        self.assertEqual(code(lambda: vault.open_recovery(file, self.SECRET[:31])), "short-key")
        self.assertEqual(code(lambda: vault.open_recovery(b"pneuma-keys/0\x00" + file[18:], self.SECRET)),
                         "bad-format")
        self.assertEqual(code(lambda: vault.open_recovery(file[:-1], self.SECRET)), "bad-layout")
        head = len(vault.RECOVERY_FORMAT) + 1 + 8
        low = file[:head] + bytes(32) + file[head + 32:]
        self.assertEqual(code(lambda: vault.open_recovery(low, self.SECRET)), "low-order-key")
        self.assertEqual(code(lambda: vault.seal_recovery(1, KEK, bytes(32), Seeded(b"low").draw)),
                         "low-order-key")
        self.assertEqual(code(lambda: vault.seal_recovery(1, KEK[:31], x25519.public_key(self.SECRET),
                                                          Seeded(b"short").draw)), "short-key")


if __name__ == "__main__":
    unittest.main()
