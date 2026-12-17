"""A small model of the evidence store's MemLog, for the anchor file's
vectors (docs/contracts/vault.md, section 14). Standard library only. The
store came from CER, which the module's name recalls (design section 1).

The anchor file holds a store's newest checkpoint and its witness line, so
its vectors need what the store writes for a log played from a script: the
genesis and its author attestation, objects appended one batch each, and
checkpoints with their witnesses, under a ScriptClock and a SeedSigner, at
epoch 1. This module writes the same objects, attestations and entries as
the store's crates (crates/pneuma-store/src/intake.rs,
crates/pneuma-log/src/{genesis,checkpoint,entry,clock,merkle}.rs and
crates/pneuma-evidence/src/attest.rs), and the Rust test
crates/pneuma-vault/tests/vectors.rs plays every script on the store's own
MemLog and compares the bytes. It models nothing else: no SQLite, no
heads, no refusals.

    Log(name, seed, clock)      a log; .append(text), .checkpoint()
    root(leaves), consistency_proof(leaves, m), verify_consistency(...),
    inclusion_proof(leaves, i), verify_inclusion(...)
                                RFC 9162's tree hash, consistency and
                                inclusion proofs
    store_key(seed), attest(...), checkpoint_object(...)
"""

import base64
import hashlib
import json

from . import ed25519, profile

STORE_SYSTEM = "evidence-store"
SIGNER_PREFIX = "service:evidence-store/"
GENESIS_REF = "evidence-store/genesis@0"
GENESIS_HASH = "sha256:369979e1a083afc7096df02394b74ebf42a0cf4712b2bd377df9fc0d1f57be03"
CHECKPOINT_REF = "evidence-store/checkpoint@0"
CHECKPOINT_HASH = "sha256:fa9f7b8bcfc8d2adba92090d2722e0ab9e89de8eb298d5641b7a074bc91ee540"
CHECKPOINT_MEMBERS = ("head", "log", "root", "size", "v")


def canonical(value):
    """RFC 8785 text, as the store's canon::canonicalize writes it."""
    return profile._rfc8785(value)


def digest(value):
    return "sha256:" + hashlib.sha256(canonical(value).encode("utf-8")).hexdigest()


def b64(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def unb64(text):
    """Unpadded base64url in its one canonical spelling, or None."""
    try:
        data = base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))
    except ValueError:
        return None
    return data if b64(data) == text else None


def store_key(seed):
    """`ed25519:` and the unpadded base64url of the seed's public key."""
    return "ed25519:" + b64(ed25519.public_key(seed))


def seal(obj):
    """An object with its id: the digest of the object without "id"."""
    out = dict(obj)
    out["id"] = digest({k: v for k, v in obj.items() if k != "id"})
    return out


def store_object(schema, subject, inline, signer, at, prev):
    """A sealed object the store authors about one of its own subjects
    (pneuma-log genesis.rs, store_object)."""
    return seal({
        "v": profile.VERSION,
        "op": "assert",
        "schema": {"ref": schema[0], "hash": schema[1]},
        "subject": {"system": STORE_SYSTEM, "type": subject[0], "key": subject[1]},
        "content": {"media_type": profile.JSON_MEDIA, "hash": digest(inline), "inline": inline},
        "actor": {"id": signer, "kind": "service"},
        "at": at,
        "prev": list(prev),
    })


def genesis_object(name, key, at):
    content = {"v": "store/0", "name": name, "signer": SIGNER_PREFIX + name, "key": key}
    return store_object((GENESIS_REF, GENESIS_HASH), ("log", name), content, SIGNER_PREFIX + name, at, [])


def checkpoint_content(log_id, size, head, root_text):
    return {"v": "checkpoint/0", "log": log_id, "size": size, "head": head, "root": root_text}


def checkpoint_object(log_id, size, head, root_text, signer, at, prev):
    """A checkpoint object (pneuma-log checkpoint.rs, Checkpoint::object)."""
    return store_object((CHECKPOINT_REF, CHECKPOINT_HASH), ("checkpoint", log_id),
                        checkpoint_content(log_id, size, head, root_text), signer, at,
                        [prev] if prev else [])


def attest(seed, object_id, purpose, signer, at):
    """An attestation/0 value, signed (pneuma-evidence attest.rs, sign)."""
    unsigned = {"v": "attestation/0", "object": object_id, "purpose": purpose, "signer": signer,
                "key": store_key(seed), "at": at}
    sig = ed25519.sign(seed, canonical(unsigned).encode("utf-8"))
    return dict(unsigned, sig=b64(sig))


def attestation_holds(value):
    """Whether an attestation's signature verifies under its own key."""
    key = unb64(value.get("key", "")[len("ed25519:"):]) if value.get("key", "").startswith("ed25519:") else None
    sig = unb64(value.get("sig", ""))
    if key is None or sig is None or len(key) != 32 or len(sig) != 64:
        return False
    unsigned = {k: v for k, v in value.items() if k != "sig"}
    return ed25519.verify(key, canonical(unsigned).encode("utf-8"), sig)


# -- RFC 9162 trees ----------------------------------------------------------

def leaf_hash(entry_text):
    return hashlib.sha256(b"\x00" + entry_text.encode("utf-8")).digest()


def _node(left, right):
    return hashlib.sha256(b"\x01" + left + right).digest()


def _split(n):
    k = 1
    while k * 2 < n:
        k *= 2
    return k


def root(leaves):
    """The tree hash of these leaf hashes."""
    if not leaves:
        return hashlib.sha256(b"").digest()
    if len(leaves) == 1:
        return leaves[0]
    k = _split(len(leaves))
    return _node(root(leaves[:k]), root(leaves[k:]))


def _subproof(m, leaves, whole):
    n = len(leaves)
    if m == n:
        return [] if whole else [root(leaves)]
    k = _split(n)
    if m <= k:
        return _subproof(m, leaves[:k], whole) + [root(leaves[k:])]
    return _subproof(m - k, leaves[k:], False) + [root(leaves[:k])]


def inclusion_proof(leaves, index):
    """PATH(index, D[n]) for 0 <= index < n, from the leaf's sibling up."""
    if not 0 <= index < len(leaves):
        return []
    if len(leaves) == 1:
        return []
    k = _split(len(leaves))
    if index < k:
        return inclusion_proof(leaves[:k], index) + [root(leaves[k:])]
    return inclusion_proof(leaves[k:], index - k) + [root(leaves[:k])]


def verify_inclusion(leaf, index, size, proof, tree):
    """RFC 9162 section 2.1.3.2: the leaf at `index` of a tree of `size`
    leaves whose root is `tree`."""
    if index >= size or size > 2 ** 53 - 1:
        return False
    f, s, r = index, size - 1, leaf
    for p in proof:
        if s == 0:
            return False
        if f & 1 or f == s:
            r = _node(p, r)
            while f & 1 == 0 and f != 0:
                f >>= 1
                s >>= 1
        else:
            r = _node(r, p)
        f >>= 1
        s >>= 1
    return s == 0 and r == tree


def consistency_proof(leaves, m):
    """PROOF(m, D[n]) for 0 < m < n; empty otherwise."""
    return _subproof(m, leaves, True) if 0 < m < len(leaves) else []


def verify_consistency(old_size, new_size, old_root, new_root, proof):
    """RFC 9162 section 2.1.4.2."""
    if old_size == 0 or old_size >= new_size or not proof:
        return False
    path = ([old_root] + list(proof)) if old_size & (old_size - 1) == 0 else list(proof)
    f, s = old_size - 1, new_size - 1
    while f & 1:
        f >>= 1
        s >>= 1
    fr = sr = path[0]
    for c in path[1:]:
        if s == 0:
            return False
        if f & 1 or f == s:
            fr, sr = _node(c, fr), _node(c, sr)
            while f & 1 == 0 and f != 0:
                f >>= 1
                s >>= 1
        else:
            sr = _node(sr, c)
        f >>= 1
        s >>= 1
    return fr == old_root and sr == new_root and s == 0


def to_text(d):
    return "sha256:" + d.hex()


# -- The log -----------------------------------------------------------------

class Log:
    """A MemLog at epoch 1 under a scripted clock: each batch reads the
    clock once, as the store's writer does."""

    def __init__(self, name, seed, clock):
        self.name, self.seed = name, seed
        self.signer = SIGNER_PREFIX + name
        self.key = store_key(seed)
        self.clock = list(clock)
        self.entries = []        # (entry value, canonical text, entry hash)
        self.objects = {}        # id -> canonical text
        self.attestations = {}   # object id -> [canonical line]
        self.checkpoints = []    # (id, size, root text, head, at)
        self.last = None         # the last received_at, as (secs, nanos)
        now = self._read()
        at = profile.format_millis(profile.service_at(now, []))
        received = self._received(now)
        genesis = genesis_object(name, self.key, at)
        self.log_id = genesis["id"]
        author = attest(seed, self.log_id, "author", self.signer, at)
        self._push_object(genesis, received)
        self._push_attestation(author, received)

    def _read(self):
        if not self.clock:
            raise ValueError("the script's clock has no reading left")
        return profile.parse_at(self.clock.pop(0))

    def _received(self, now):
        last = None if self.last is None else profile.ceil_millis(self.last)
        t = profile.truncate_millis(now)
        t = last if last is not None and last > t else t
        self.last = t
        return profile.format_millis(t)

    def _push(self, kind, ref, received):
        prev = self.entries[-1][2] if self.entries else self.log_id
        entry = {"v": "log-entry/0", "log": self.log_id, "seq": len(self.entries) + 1, "kind": kind,
                 "ref": ref, "received_at": received, "epoch": 1, "prev": prev}
        text = canonical(entry)
        self.entries.append((entry, text, "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()))

    def _push_object(self, obj, received):
        self.objects[obj["id"]] = canonical(obj)
        self._push("object", obj["id"], received)

    def _push_attestation(self, value, received):
        line = canonical(value)
        self.attestations.setdefault(value["object"], []).append(line)
        self._push("attestation", digest(value), received)

    def append(self, text):
        """Append one object, given as its canonical text, as one batch."""
        obj = json.loads(text)
        if canonical(obj) != text or seal(obj)["id"] != obj["id"]:
            raise ValueError("not a sealed canonical object")
        self._push_object(obj, self._received(self._read()))

    def leaves(self, upto=None):
        return [leaf_hash(text) for _, text, _ in self.entries[:upto]]

    def checkpoint(self):
        """A checkpoint over every entry so far, and its witness."""
        now = self._read()
        size = len(self.entries)
        head = self.entries[-1][2]
        tree = to_text(root(self.leaves()))
        prev = self.checkpoints[-1] if self.checkpoints else None
        prev_ats = [profile.parse_at(prev[4])] if prev else []
        at = profile.format_millis(profile.service_at(now, prev_ats))
        received = self._received(now)
        obj = checkpoint_object(self.log_id, size, head, tree, self.signer, at, prev[0] if prev else None)
        witness = attest(self.seed, obj["id"], "witness", self.signer, at)
        self._push_object(obj, received)
        self._push_attestation(witness, received)
        self.checkpoints.append((obj["id"], size, tree, head, at))
        return obj["id"]


def play(script):
    """A log played from a script: {name, seed, clock, steps}, each step
    {"append": object text} or {"checkpoint": "1"}."""
    log = Log(script["name"], bytes.fromhex(script["seed"]), script["clock"])
    for step in script["steps"]:
        if "append" in step:
            log.append(step["append"])
        else:
            log.checkpoint()
    if log.clock:
        raise ValueError("the script's clock has readings left")
    return log
