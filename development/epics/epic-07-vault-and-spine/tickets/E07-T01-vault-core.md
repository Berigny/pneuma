# E07-T01 · F4.1 pneuma-vault core: formats, seams and custody

## Summary

**Role** engineer. **Target** `docs/contracts/vault.md` part 1, `tools/ref/vault.py` (layouts only), `spikes/vectors/vault/` (`aead.json`, `blob.json`, `keys.json`) and `crates/pneuma-vault`. **Depends on** [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md).

## Tasks

1. Write part 1 of the vault crate contract from the [template](../../../../docs/contracts/TEMPLATE.md), and the layouts-only Python reference.
2. Build `pneuma-blob/0`: XChaCha20-Poly1305 with the format id, blob id and record id as AAD. The plaintext holds the salt, the witness keyed hash, the idempotency keys and the redacted bytes.
3. Build `pneuma-keys/0`: the generation, data keys by blob id, the witness, id, term and snapshot keys and the recovery public key, sealed under the generation key-encryption key.
4. Add the seams: `KeyStore` with `MemKeyStore` and a file store, `Entropy`, and `sync_durable` (`File::sync_all`, counting in tests). Refuse keys shorter than 32 bytes.
5. Write the AEAD vectors from RFC 8439 2.8.2 and the XChaCha draft A.3, and seeded blob and key-file vectors whose layout Python checks. Add the folder to `tools/vectors.toml`.

## Acceptance criteria

- [ ] RULE-07-02. AEAD vectors pass and short keys are refused.
- [ ] RULE-07-02. Blob and key-file vectors round-trip, and Python checks their layout.
- [ ] RULE-07-02. Custody holds: at most two generations, the previous key opens its file during a change, and no key sits under a backup path.
- [ ] RULE-07-01. Zero unexplained mutants in the formats, CI is green, and the vault crate contract's readings are recorded.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_vault_vectors.py --check
python3 -B tools/check_vectors.py
cargo test --locked -p pneuma-vault
cargo mutants -p pneuma-vault
```

The generator's name follows foundation 2.2's `tools/make_<name>_vectors.py`. The `macos` job runs the vault tests on Apple's path.

## Notes

Step F4.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5) gives the formats and seams, [5.8](../../../../docs/foundation.md#58-pneuma-vault) the tests and [4.3](../../../../docs/foundation.md#43-dependencies) the pinned crates. The shared rules for crate contracts are in [docs/contracts/README.md](../../../../docs/contracts/README.md).

F4.1 needs only F2.2 ([E03-T02](../../epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md)) and F0.5 ([E01-T05](../../epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md)), so it can start before F3 is accepted. The plan waits for the whole of Epics 01 and 03, which are done ([finding 01](../findings/01-startable-steps.md)).

CER is used at its pinned commit and is not changed.

## Result

In progress, on 2026-12-13. Built part 1 of `docs/contracts/vault.md`, the Python cipher `tools/ref/xchacha.py` and layouts `tools/ref/vault.py`, `tools/make_vault_vectors.py` and its three vector files (V1-V38), and `crates/pneuma-vault`: the two formats, `KeyStore` with `MemKeyStore` and `FileKeyStore`, `Entropy` with `OsEntropy` and `SeededEntropy`, `sync_durable` behind the `Durable` seam, and custody (`create_keys`, `open_keys`, `rotate`, `resume`, with a fault point after each step of a change). The Python reference makes every sealed byte of the vectors and the crate reproduces them from the same seeds. The contract records eight readings: who makes the vectors' bytes, keys longer than 32 bytes, the entropy seam's failure, the keyed witness hash, wraps inside an outer seal, backup paths, the order of a change, and the blob's idempotency keys. A local `cargo mutants -p pneuma-vault` tested 221 mutants: 178 caught, 43 unviable, none missed and no timeouts, with no exclusions; the first run's four misses were test gaps, closed as the contract's "cargo-mutants" section says. The `macos` job now runs `cargo test --locked -p pneuma-vault`. Three hand mutants, each dropping part of an AAD, are in `tools/hand_mutants.toml`. Not yet closed: no CI run has passed on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:vault-core"
context = "epic-07"
goal = "Seal blobs and the key file in their formats, behind seams for keys, entropy and durable writes, with key custody kept across every change."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-02-aead"
says = "AEAD vectors pass and short keys are refused."
artifacts = [{ path = "docs/contracts/vault.md", section = "1. The cipher" }, { path = "docs/contracts/vault.md", section = "2.1 Keys" }, { path = "tools/ref/xchacha.py" }, { path = "tools/ref/tests/test_xchacha.py" }, { path = "spikes/vectors/vault/aead.json" }, { path = "crates/pneuma-vault/src/aead.rs" }, { path = "crates/pneuma-vault/src/key.rs" }, { path = "crates/pneuma-vault/tests/vectors.rs" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = []

[[claim]]
id = "rule-07-02-formats"
says = "Blob and key-file vectors round-trip, and Python checks their layout."
artifacts = [{ path = "docs/contracts/vault.md", section = "3. The blob `pneuma-blob/0`" }, { path = "docs/contracts/vault.md", section = "4. The key file `pneuma-keys/0`" }, { path = "tools/ref/vault.py" }, { path = "tools/ref/tests/test_vault.py" }, { path = "tools/make_vault_vectors.py" }, { path = "spikes/vectors/vault/blob.json" }, { path = "spikes/vectors/vault/keys.json" }, { path = "crates/pneuma-vault/src/blob.rs" }, { path = "crates/pneuma-vault/src/keyfile.rs" }, { path = "crates/pneuma-vault/tests/vectors.rs" }, { path = "crates/pneuma-vault/tests/props.rs" }]
checks = [{ command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }, { command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = []

[[claim]]
id = "rule-07-02-custody"
says = "Custody holds: at most two generations, the previous key opens its file during a change, and no key sits under a backup path."
artifacts = [{ path = "docs/contracts/vault.md", section = "5. The seams" }, { path = "docs/contracts/vault.md", section = "6. Custody" }, { path = "crates/pneuma-vault/src/store.rs" }, { path = "crates/pneuma-vault/src/custody.rs" }, { path = "crates/pneuma-vault/src/durable.rs" }, { path = "crates/pneuma-vault/tests/custody.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test custody", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants in the formats, CI is green, and the vault crate contract's readings are recorded."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants" }, { path = "docs/contracts/vault.md", section = "Readings" }, { path = ".cargo/mutants.toml" }, { path = "tools/hand_mutants.toml" }]
checks = [{ command = "cargo mutants -p pneuma-vault", by = "local" }, { command = "python3 -B tools/hand_mutants.py vault:", by = "local" }]
captured = []
```
