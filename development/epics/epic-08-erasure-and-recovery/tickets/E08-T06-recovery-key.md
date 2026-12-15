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

- [x] RULE-08-06. A restore from the recovery secret alone opens every surviving blob, and neither erased one.
- [x] RULE-08-06. No rotation reads the secret, and the layout vector matches.
- [x] RULE-08-06. The `msrv` and `deny` jobs pass with the new crates.
- [x] RULE-08-01. Zero unexplained mutants, CI is green, and question 7's default is recorded in `docs/decisions.md`.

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

**Closed on 2026-12-16.** Pull request 26's CI and mutants runs passed. Merged to main as `5e2c0f4`, whose CI run found no macOS runner; the record is pinned at `33872ac`, the E08-T03 merge after it, whose CI run 49665446059 passed 10 of 10 jobs, macOS on its second attempt. The claims cite the `rust` job's `test-report-rust` for the recovery and vector tests by name, and the `vectors`, `msrv`, `deny`, `rust`, `scan`, `macos` and `no-network` jobs whole. The plan's task `recovery-key` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:recovery-key"
context = "epic-08"
goal = "Seal each generation's key-encryption key to the recovery public key at init and every change, and restore every surviving record and no erased one from the recovery secret alone."
commit = "33872ac1611bfe46a49607f6c96fee52dba743aa"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-06-restore"
says = "A restore from the recovery secret alone opens every surviving blob, and neither erased one."
artifacts = [{ path = "docs/contracts/vault.md", section = "16.4 Opening and restore", sha256 = "568430fd83d4e79dd3638bb543ac5f76af69ddd6369eebbedb0ca57bf12b9c24" }, { path = "crates/pneuma-vault/src/recovery.rs", sha256 = "ac2bca3f2a96298202ca5b028ba29d958df2786b032c2c2bacfbf180d61ba3ed" }, { path = "crates/pneuma-vault/tests/recovery.rs", sha256 = "7965dee8c169cd3a4da890cc6656a973f883b1e2c77d26e7739b5beff5620e9c" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test recovery", by = "local" }]
captured = [
  { run = "49665446059", job = "rust", test = "pneuma-vault::recovery::a_restore_from_the_secret_alone_opens_every_surviving_blob_and_neither_erased_one", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::recovery::a_restore_at_each_step_of_a_change_opens_the_vault", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::recovery::a_restore_is_refused_and_changes_nothing", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
]

[[claim]]
id = "rule-08-06-layout"
says = "No rotation reads the secret, and the layout vector matches."
artifacts = [{ path = "docs/contracts/vault.md", section = "16.2 The recovery copy", sha256 = "834a50af36fa3e1b2d558ab6f2f65797b35f997d9f3778b2837affd0200a1af8" }, { path = "docs/contracts/vault.md", section = "16.3 Sealing", sha256 = "7c7b7d8440b43b339d135a20dbc38dba448db409033626f5114c9aa6aedb7e30" }, { path = "spikes/vectors/vault/recovery.json", sha256 = "054f95e0ff582f271fa97b1b3d1aede15b5f2f92300d4c157b2d1bf6d6dcd489" }, { path = "crates/pneuma-vault/tests/vectors.rs", sha256 = "02c1b11c136fe6569ced12202603837b81df78cffb3f17b94ac6b00c4c6cdac8" }]
checks = [{ command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test vectors --test recovery", by = "local" }]
captured = [
  { run = "49665446059", job = "rust", test = "pneuma-vault::recovery::a_rotation_runs_with_the_secret_absent", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::recovery::init_writes_generation_1s_copy", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::recovery::a_recovery_key_of_low_order_is_refused_at_init_before_any_file", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::vectors::recovery_copies_reproduce_from_their_seed", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::vectors::recovery_refusals_give_their_codes", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "rust", test = "pneuma-vault::vectors::create_keys_writes_generation_1s_copy", report = "7a0765c7844b7aa6122159c3a38a87593e12bd356ea05d2583346e094106caa8" },
  { run = "49665446059", job = "vectors" },
]

[[claim]]
id = "rule-08-06-crates"
says = "The msrv and deny jobs pass with the new crates."
artifacts = [{ path = "crates/pneuma-vault/Cargo.toml", sha256 = "38bb1ae161dc1dbdb7ee3662f0c44911091d8927c6fa51784a650fe0045116b8" }, { path = "Cargo.lock", sha256 = "8780ff464eb58865d6907abc54743dd91363e63dcd87bfc327eda0a528f040f6" }]
checks = [{ command = "cargo +1.89.0 check --workspace --all-targets --locked", by = "local" }, { command = "cargo +1.89.0 deny --locked check", by = "local" }]
captured = [
  { run = "49665446059", job = "msrv" },
  { run = "49665446059", job = "deny" },
]

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and question 7's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the recovery key", sha256 = "d7af23b9552e39b9603a86f4d95effc350fdd93d474965240af5ba5af6cb2b9b" }, { path = "docs/contracts/vault.md", section = "cargo-mutants", sha256 = "82061f793ee0383943d5e63c0fd0ce25adea290cf653308205189284b7649c05" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = [
  { run = "49665446059", job = "rust" },
  { run = "49665446059", job = "vectors" },
  { run = "49665446059", job = "scan" },
  { run = "49665446059", job = "macos" },
  { run = "49665446059", job = "no-network" },
]
```
