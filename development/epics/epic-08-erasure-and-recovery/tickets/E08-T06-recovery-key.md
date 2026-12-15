# E08-T06 · F5.5 Recovery key format and restore

## Summary

**Role** engineer. **Target** `keys.recovery`, `restore` and `spikes/vectors/vault/recovery.json` in `pneuma-vault`. **Depends on** [E08-T02](E08-T02-erasure-steps.md).

## Tasks

1. Write `keys.recovery`: the current generation's key-encryption key sealed to the recovery public key (X25519 key agreement, then XChaCha20-Poly1305), at every rotation before the previous one is deleted.
2. Build `restore(dir, secret, into)`.
3. Add `x25519-dalek` 3.0.0 (`default-features = false`, with `zeroize` and `static_secrets`), checked by the `msrv` and `deny` jobs.
4. Write the `recovery.json` layout vector.
5. Test two erasures and rotations, then a restore from the recovery secret alone into an empty key store, and a rotation with the secret absent. Record question 7's default.

## Acceptance criteria

- [ ] RULE-08-06. A restore from the recovery secret alone opens every surviving blob, and neither erased one.
- [ ] RULE-08-06. No rotation reads the secret, and the layout vector matches.
- [ ] RULE-08-06. The `msrv` and `deny` jobs pass with the new crates.
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and question 7's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo +1.89.0 check --workspace --all-targets --locked
cargo +1.89.0 deny --locked check
python3 -B tools/make_vault_vectors.py --check
cargo test --locked -p pneuma-vault
cargo mutants -p pneuma-vault
```

The first two are the `msrv` and `deny` jobs' commands.

## Notes

Step F5.5 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Recovery", [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Recovery", and question 7 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).

`x25519-dalek` 3.0.0 and `curve25519-dalek` 5.1.0 declare `rust-version` 1.85 and share `rand_core` and `digest` with the RustCrypto crates ([foundation 4.3](../../../../docs/foundation.md#43-dependencies)).

The keychain and the show-once screen wait for the app. Keychain restore is tested in [E22-T03](../../epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md), and the recovery screens are [E25-T03](../../epic-25-keys-and-signing/tickets/E25-T03-recovery-screens.md).

## Result

Done on 2026-12-16. Built recovery in the new `crates/pneuma-vault/src/recovery.rs`. `keys.recovery` is `pneuma-recovery/0`: the format id, a zero byte, the generation, an ephemeral X25519 public key drawn through the entropy seam for each copy, a nonce, and the key-encryption key sealed with XChaCha20-Poly1305 under a wrap key that HKDF-SHA256 derives from the agreed secret, salted with both public keys, the header as AAD. `X25519Seal`, which holds nothing and is given the public key alone, is the vault's own `RecoverySeal`: `create_keys`, and so `Vault::init`, writes generation 1's copy with it after `keys` and before the key is put, and each change, an erasure's included, writes its copy as before. `restore(dir, secret, into)` puts into an empty key store the key of the newest copy, `keys.recovery.next` then `keys.recovery`, that opens a key file of its generation, reading the vault folder only; the start-up then finishes a change whose next copy it took. A recovery key, or a copy's ephemeral key, of small order is refused with the new error code `low-order-key`, so the thin MCP spike, whose vault carried an all-zero key, now draws a secret and gives the vault its public key. `x25519-dalek` 3.0.0 is added with default features off and `zeroize` and `static_secrets`; `curve25519-dalek` 5.1.0 was in the graph already. The Python reference adds `tools/ref/x25519.py`, checked against RFC 7748, and `seal_recovery` and `open_recovery` in `tools/ref/vault.py`; `spikes/vectors/vault/recovery.json` holds R1-R15, which `tests/vectors.rs` reproduces byte for byte. `tests/recovery.rs` restores from the secret alone after two erasures and their changes, at each step of a cut change, and with the secret absent from every change, and checks the refusals; the tests' recovery stand-in is gone, so every copy the custody, rotation and erasure tests open is a real one. The hand list adds two mutants: a restore that reads the current copy first, and the recovery public key dropped from the wrap key's salt. The readings are the vault contract's section 16 and readings 58 to 66, and `docs/decisions.md` (2026-12-16, "Readings of the recovery key") records question 7's default. No CI run has passed yet.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:recovery-key"
context = "epic-08"
goal = "Seal each generation's key-encryption key to the recovery public key at init and every change, and restore every surviving record and no erased one from the recovery secret alone."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-06-restore"
says = "A restore from the recovery secret alone opens every surviving blob, and neither erased one."
artifacts = [{ path = "docs/contracts/vault.md", section = "16.4 Opening and restore" }, { path = "crates/pneuma-vault/src/recovery.rs" }, { path = "crates/pneuma-vault/tests/recovery.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test recovery", by = "local" }]
captured = []

[[claim]]
id = "rule-08-06-layout"
says = "No rotation reads the secret, and the layout vector matches."
artifacts = [{ path = "docs/contracts/vault.md", section = "16.2 The recovery copy" }, { path = "docs/contracts/vault.md", section = "16.3 Sealing" }, { path = "spikes/vectors/vault/recovery.json" }, { path = "crates/pneuma-vault/tests/vectors.rs" }]
checks = [{ command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test vectors --test recovery", by = "local" }]
captured = []

[[claim]]
id = "rule-08-06-crates"
says = "The msrv and deny jobs pass with the new crates."
artifacts = [{ path = "crates/pneuma-vault/Cargo.toml" }, { path = "Cargo.lock" }]
checks = [{ command = "cargo +1.89.0 check --workspace --all-targets --locked", by = "local" }, { command = "cargo +1.89.0 deny --locked check", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and question 7's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the recovery key" }, { path = "docs/contracts/vault.md", section = "cargo-mutants" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = []
```
