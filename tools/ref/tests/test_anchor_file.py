"""tools/ref/ed25519.py, tools/ref/cerlog.py and the anchor file of
tools/ref/vault.py (docs/contracts/vault.md, section 14): RFC 8032's first
test vector, RFC 9162's trees and consistency proofs, a scripted log, and
each refusal and mismatch."""

import hashlib
import json
import unittest

from ref import cerlog, ed25519, profile, vault
from ref.vault import VaultError

# RFC 8032, section 7.1, TEST 1.
SECRET = bytes.fromhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
PUBLIC = bytes.fromhex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
SIGNATURE = bytes.fromhex(
    "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46b"
    "d25bf5f0595bbe24655141438e7a100b")
SEED = hashlib.sha256(b"test store seed").digest()


def code(fn):
    try:
        fn()
    except VaultError as err:
        return err.code
    return "ok"


def note(n):
    inline = {"text": f"note {n}"}
    return cerlog.canonical(cerlog.seal({
        "v": "evidence/0", "op": "assert", "schema": {"ref": "example/note@0", "hash": "sha256:" + "0" * 64},
        "subject": {"system": "example", "type": "note", "key": f"n{n}"},
        "content": {"media_type": "application/json", "hash": cerlog.digest(inline), "inline": inline},
        "actor": {"id": "service:example", "kind": "service"}, "at": "2026-12-14T00:00:00.000Z", "prev": []}))


def play(steps, name="test-log", seed=SEED):
    clock = [f"2026-12-14T00:00:{i:02d}Z" for i in range(len(steps) + 1)]
    return cerlog.play({"name": name, "seed": seed.hex(), "clock": clock,
                        "steps": [{"checkpoint": "1"} if s == "c" else {"append": note(s)} for s in steps]})


class Ed25519(unittest.TestCase):
    def test_rfc8032_test_1(self):
        self.assertEqual(ed25519.public_key(SECRET), PUBLIC)
        self.assertEqual(ed25519.sign(SECRET, b""), SIGNATURE)
        self.assertTrue(ed25519.verify(PUBLIC, b"", SIGNATURE))

    def test_what_verify_refuses(self):
        self.assertFalse(ed25519.verify(PUBLIC, b"x", SIGNATURE))
        self.assertFalse(ed25519.verify(PUBLIC, b"", SIGNATURE[:63]))
        self.assertFalse(ed25519.verify(PUBLIC[:31], b"", SIGNATURE))
        # S not below the group order.
        s = int.from_bytes(SIGNATURE[32:], "little") + ed25519.L
        self.assertFalse(ed25519.verify(PUBLIC, b"", SIGNATURE[:32] + s.to_bytes(32, "little")))
        # A key of small order: the identity.
        identity = (1).to_bytes(32, "little")
        self.assertFalse(ed25519.verify(identity, b"", SIGNATURE))
        # An encoding of no point.
        self.assertFalse(ed25519.verify(b"\xff" * 32, b"", SIGNATURE))
        with self.assertRaises(ValueError):
            ed25519.public_key(SECRET[:31])


class Trees(unittest.TestCase):
    def test_every_consistency_proof_of_up_to_nine_leaves_holds(self):
        leaves = [hashlib.sha256(bytes([n])).digest() for n in range(9)]
        for n in range(2, 10):
            for m in range(1, n):
                proof = cerlog.consistency_proof(leaves[:n], m)
                old, new = cerlog.root(leaves[:m]), cerlog.root(leaves[:n])
                self.assertTrue(cerlog.verify_consistency(m, n, old, new, proof), (m, n))
                # Either root swapped for the other fails.
                self.assertFalse(cerlog.verify_consistency(m, n, new, new, proof), (m, n))
                self.assertFalse(cerlog.verify_consistency(m, n, old, old, proof), (m, n))
        self.assertEqual(cerlog.consistency_proof(leaves, 0), [])
        self.assertEqual(cerlog.consistency_proof(leaves, 9), [])
        self.assertFalse(cerlog.verify_consistency(3, 3, leaves[0], leaves[0], [leaves[0]]))
        self.assertEqual(cerlog.root([]), hashlib.sha256(b"").digest())

    def test_unpadded_base64url_has_one_spelling(self):
        self.assertEqual(cerlog.unb64(cerlog.b64(b"\x00\x01")), b"\x00\x01")
        self.assertIsNone(cerlog.unb64("AAE="))
        self.assertIsNone(cerlog.unb64("AAF"))


class Log(unittest.TestCase):
    def test_a_scripted_log_chains_and_checkpoints(self):
        log = play([1, 2, "c", 3, "c"])
        self.assertEqual([e["seq"] for e, _, _ in log.entries], list(range(1, 10)))
        self.assertEqual(log.entries[0][0]["prev"], log.log_id)
        self.assertEqual([c[1] for c in log.checkpoints], [4, 7])
        # One received_at for a checkpoint's object and witness.
        self.assertEqual(log.entries[4][0]["received_at"], log.entries[5][0]["received_at"])
        self.assertEqual(log.entries[0][0]["received_at"], "2026-12-14T00:00:00.000Z")
        for line in sum(log.attestations.values(), []):
            self.assertTrue(cerlog.attestation_holds(json.loads(line)))

    def test_a_script_s_clock_is_used_up(self):
        with self.assertRaises(ValueError):
            cerlog.play({"name": "x", "seed": SEED.hex(), "clock": ["2026-12-14T00:00:00Z"] * 2, "steps": []})
        log = cerlog.Log("x", SEED, ["2026-12-14T00:00:00Z"])
        with self.assertRaises(ValueError):
            log.checkpoint()
        with self.assertRaises(ValueError):
            cerlog.Log("x", SEED, ["2026-12-14T00:00:00Z", "2026-12-14T00:00:01Z"]).append(note(1) + " ")


class Anchor(unittest.TestCase):
    def setUp(self):
        self.log = play([1, 2, "c"])
        self.a = vault.anchor_of(self.log)

    def test_round_trip_and_its_signer(self):
        data = self.a.to_bytes()
        self.assertEqual(vault.parse_anchor(data).to_bytes(), data)
        self.assertEqual(vault.signed_by(self.a), "service:evidence-store/test-log")
        self.assertEqual(self.a.size, 4)
        self.assertEqual(code(lambda: vault.anchor_of(play([1]))), "no-checkpoint")

    def test_equal_grown_and_each_mismatch(self):
        self.assertEqual(vault.check_anchor_file(self.log, self.a), ("equal", 4))
        grown = play([1, 2, "c", 3, "c"])
        self.assertEqual(vault.check_anchor_file(grown, self.a)[:2], ("grown", 7))
        self.assertEqual(vault.check_anchor_file(play([1, 2, "c"], name="other"), self.a), ("mismatch", "log-id"))
        self.assertEqual(vault.check_anchor_file(self.log, self.a.replace(head=self.a.root)), ("mismatch", "signature"))
        self.assertEqual(vault.check_anchor_file(self.log, self.a.replace(checkpoint="[]")), ("mismatch", "signature"))
        self.assertEqual(vault.check_anchor_file(self.log, self.a.replace(signature="{")), ("mismatch", "signature"))
        self.assertEqual(vault.check_anchor_file(self.log, vault.anchor_of(grown)), ("mismatch", "size"))
        self.assertEqual(vault.check_anchor_file(play([1, 5, "c"]), self.a), ("mismatch", "root"))
        self.assertEqual(vault.check_anchor_file(play([1, 5, "c", 3, "c"]), self.a), ("mismatch", "root"))

    def test_parse_refusals(self):
        v = json.loads(self.a.to_bytes())

        def layout(**changes):
            return cerlog.canonical(dict(v, **changes)).encode("ascii")

        self.assertEqual(code(lambda: vault.parse_anchor(b"\xff")), "bad-format")
        self.assertEqual(code(lambda: vault.parse_anchor(b"[]")), "bad-format")
        self.assertEqual(code(lambda: vault.parse_anchor(layout(v="pneuma-anchor/3"))), "bad-format")
        self.assertEqual(code(lambda: vault.parse_anchor(layout(size=4))), "bad-layout")
        self.assertEqual(code(lambda: vault.parse_anchor(layout(size="04"))), "bad-layout")
        self.assertEqual(code(lambda: vault.parse_anchor(layout(log_id="sha256:" + "A" * 64))), "bad-layout")
        self.assertEqual(code(lambda: vault.parse_anchor(layout(store_key="ed25519:AAAA"))), "bad-layout")
        self.assertEqual(code(lambda: vault.parse_anchor(self.a.to_bytes() + b"\n")), "bad-layout")

    def test_the_first_format_is_still_read(self):
        old = self.a.replace(tombstones=None)
        data = old.to_bytes()
        self.assertIn(b'"v":"pneuma-anchor/0"', data)
        self.assertNotIn(b"tombstones", data)
        self.assertEqual(vault.parse_anchor(data).tombstones, None)
        self.assertEqual(vault.check_anchor_file(self.log, old), ("equal", 4))
        v = json.loads(data)
        listed = cerlog.canonical(dict(v, tombstones=[])).encode("ascii")
        self.assertEqual(code(lambda: vault.parse_anchor(listed)), "bad-layout")


class Inclusion(unittest.TestCase):
    """RFC 9162's inclusion proofs: every leaf of trees of 1 to 9 leaves
    verifies against the root, and no other leaf, or a cut proof, does."""

    def test_every_leaf_of_small_trees(self):
        for n in range(1, 10):
            leaves = [cerlog.leaf_hash(f"leaf {i}") for i in range(n)]
            tree = cerlog.root(leaves)
            for i in range(n):
                proof = cerlog.inclusion_proof(leaves, i)
                self.assertTrue(cerlog.verify_inclusion(leaves[i], i, n, proof, tree), (n, i))
                if n > 1:
                    self.assertFalse(cerlog.verify_inclusion(leaves[(i + 1) % n], i, n, proof, tree))
                self.assertFalse(cerlog.verify_inclusion(leaves[i], n, n, proof, tree))
                if proof:
                    self.assertFalse(cerlog.verify_inclusion(leaves[i], i, n, proof[:-1], tree))


class Listed(unittest.TestCase):
    """The tombstones a pneuma-anchor/1 file lists (vault contract,
    readings 72 and 73)."""

    def test_a_note_is_not_listed_and_a_listed_note_does_not_hold(self):
        log = play([1, 2, "c"])
        a = vault.anchor_of(log)
        self.assertEqual(a.tombstones, [])
        entry, text, _ = log.entries[2]
        fake = {"seq": entry["seq"], "id": entry["ref"], "entry": text, "object": log.objects[entry["ref"]],
                "proof": [cerlog.to_text(d) for d in cerlog.inclusion_proof(log.leaves(a.size), 2)]}
        self.assertFalse(vault.tombstone_holds(fake, a.log_id, a.size, a.root))
        self.assertEqual(vault.signed_by(a.replace(tombstones=[fake])), None)


def act(name, n, kind="human", who="human:" + "5e" * 16):
    """The canonical text of an act `name` on note n by `who`."""
    rec = {"kind": "act", "subject": {"type": "record", "key": json.loads(note(n))["id"]},
           "actor": {"kind": kind, "id": who}, "at": "2026-12-14T00:00:00.000Z", "prev": [],
           "content": {"inline": {"act": name, "with": []}}, "data": {}}
    return profile.seal(rec)[1]


class Acts(unittest.TestCase):
    """The person's withdrawals and restores a pneuma-anchor/2 file lists
    (vault contract, reading 81)."""

    def test_only_the_person_s_withdrawals_and_restores_are_listed(self):
        steps = [1, 2, act("withdraw", 1), act("copy", 2), act("restore", 1),
                 act("withdraw", 2, "service", profile.SERVICE), "c"]
        clock = [f"2026-12-14T00:00:{i:02d}Z" for i in range(len(steps) + 1)]
        log = cerlog.play({"name": "test-log", "seed": SEED.hex(), "clock": clock,
                           "steps": [{"checkpoint": "1"} if s == "c" else
                                     {"append": note(s) if isinstance(s, int) else s} for s in steps]})
        a = vault.anchor_of(log)
        names = [json.loads(t["object"])["content"]["inline"]["act"] for t in a.acts]
        self.assertEqual(names, ["withdraw", "restore"])
        data = a.to_bytes()
        self.assertTrue(data.startswith(b'{"acts":[{'))
        self.assertIn(b'"v":"pneuma-anchor/2"', data)
        self.assertEqual(vault.parse_anchor(data).to_bytes(), data)
        self.assertEqual(vault.signed_by(a), log.signer)
        # The copy and the service's act, listed with valid proofs, do not
        # hold; neither does a withdrawal listed as a tombstone.
        leaves = log.leaves(a.size)
        for seq in (6, 8):
            entry, text, _ = log.entries[seq - 1]
            line = {"seq": seq, "id": entry["ref"], "entry": text, "object": log.objects[entry["ref"]],
                    "proof": [cerlog.to_text(d) for d in cerlog.inclusion_proof(leaves, seq - 1)]}
            self.assertFalse(vault.act_holds(line, a.log_id, a.size, a.root), seq)
            self.assertEqual(vault.signed_by(a.replace(acts=a.acts + [line])), None)
        self.assertTrue(vault.act_holds(a.acts[0], a.log_id, a.size, a.root))
        self.assertFalse(vault.tombstone_holds(a.acts[0], a.log_id, a.size, a.root))
        self.assertEqual(vault.signed_by(a.replace(tombstones=[a.acts[0]])), None)
        # Without the act list the file is pneuma-anchor/1, still read.
        one = a.replace(acts=None)
        self.assertIn(b'"v":"pneuma-anchor/1"', one.to_bytes())
        self.assertNotIn(b'"acts"', one.to_bytes())
        self.assertEqual(vault.parse_anchor(one.to_bytes()).acts, None)
        self.assertEqual(vault.check_anchor_file(log, one), ("equal", a.size))


if __name__ == "__main__":
    unittest.main()
