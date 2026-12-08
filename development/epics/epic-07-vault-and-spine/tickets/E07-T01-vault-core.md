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

Pending. Ticket verification not run.
