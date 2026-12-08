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

Pending. Ticket verification not run.
