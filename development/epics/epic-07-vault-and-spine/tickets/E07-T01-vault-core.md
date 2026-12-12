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

- [x] RULE-07-02. AEAD vectors pass and short keys are refused.
- [x] RULE-07-02. Blob and key-file vectors round-trip, and Python checks their layout.
- [x] RULE-07-02. Custody holds: at most two generations, the previous key opens its file during a change, and no key sits under a backup path.
- [x] RULE-07-01. Zero unexplained mutants in the formats, CI is green, and the vault crate contract's readings are recorded.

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

Done on 2026-12-13. Built part 1 of `docs/contracts/vault.md`, the Python cipher `tools/ref/xchacha.py` and layouts `tools/ref/vault.py`, `tools/make_vault_vectors.py` and its three vector files (V1-V38), and `crates/pneuma-vault`: the two formats, `KeyStore` with `MemKeyStore` and `FileKeyStore`, `Entropy` with `OsEntropy` and `SeededEntropy`, `sync_durable` behind the `Durable` seam, and custody (`create_keys`, `open_keys`, `rotate`, `resume`, with a fault point after each step of a change). The Python reference makes every sealed byte of the vectors and the crate reproduces them from the same seeds. The contract records eight readings: who makes the vectors' bytes, keys longer than 32 bytes, the entropy seam's failure, the keyed witness hash, wraps inside an outer seal, backup paths, the order of a change, and the blob's idempotency keys. A local `cargo mutants -p pneuma-vault` tested 221 mutants: 178 caught, 43 unviable, none missed and no timeouts, with no exclusions; the first run's four misses were test gaps, closed as the contract's "cargo-mutants" section says. The `macos` job now runs `cargo test --locked -p pneuma-vault`. Three hand mutants, each dropping part of an AAD, are in `tools/hand_mutants.toml`. **Closed on 2026-12-13.** Merged in `a67028a` from [pull request #2](https://github.com/Berigny/pneuma/pull/2); CI run 49027788723 passed 10 of 10 jobs there, and the record is pinned at that commit, each claim citing the jobs that run its tests (`macos` runs the vault's tests on Apple's path). The pull request's `mutants` workflow, run 49025596910 at `db45aff`, whose tree is the merge's, passed every shard over the changed lines and all hand mutants; the checker admits only `ci.yml` jobs until [E42-T13](../../epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md), so it is named here.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:vault-core"
context = "epic-07"
goal = "Seal blobs and the key file in their formats, behind seams for keys, entropy and durable writes, with key custody kept across every change."
commit = "a67028a7e23ae21c966ba5d4b38237fdf75b47c6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-02-aead"
says = "AEAD vectors pass and short keys are refused."
artifacts = [{ path = "docs/contracts/vault.md", section = "1. The cipher", sha256 = "2d3e30af1a6d652f38ae7d5d98e55f57f9578290ec78c86018387279fb08816b" }, { path = "docs/contracts/vault.md", section = "2.1 Keys", sha256 = "2dd4d4c4e28e46fc9ea207df3e928a24ad6359f198eb87be38f8a97dd14f4db1" }, { path = "tools/ref/xchacha.py", sha256 = "8f8c91ffe9204beb43e9cd2cf3d582600104593dc9e53791d31ff25a7fe3993d" }, { path = "tools/ref/tests/test_xchacha.py", sha256 = "3f46178b9bfa8a6e464f0652d2b533771b5ed9901a7303d767cc8a78a877d469" }, { path = "spikes/vectors/vault/aead.json", sha256 = "73e38ae227f481fe01960e778cb0f35d7c7ca89ca4555e7c2099440926359d4a" }, { path = "crates/pneuma-vault/src/aead.rs", sha256 = "0613bbbd4b869eb96873813371f31d1eb114b852c5861782c81da455a4a3d1cf" }, { path = "crates/pneuma-vault/src/key.rs", sha256 = "07e5c106ec3cdb2f884c09e96e3cae8a6c97d0d5bc2a7932de34ebd38b5c7a32" }, { path = "crates/pneuma-vault/tests/vectors.rs", sha256 = "74509bf1805acd5c05d91f4d71bff2a944332e27dcf65663db301aec0b327e80" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = [{ run = "49027788723", job = "vectors" }, { run = "49027788723", job = "rust" }, { run = "49027788723", job = "macos" }]

[[claim]]
id = "rule-07-02-formats"
says = "Blob and key-file vectors round-trip, and Python checks their layout."
artifacts = [{ path = "docs/contracts/vault.md", section = "3. The blob `pneuma-blob/0`", sha256 = "753580111ade9a9086f6340d1b27bb1c0a269406c7f818d27188b244c5550e80" }, { path = "docs/contracts/vault.md", section = "4. The key file `pneuma-keys/0`", sha256 = "e267417107958ff858276a119f722a7a3a36a691b6ae55a816d14bc4d14ce436" }, { path = "tools/ref/vault.py", sha256 = "a01fca3f3399a3d032470b9c6a5e8a7e55c4d38f10ac38c6dad704bcda249d1e" }, { path = "tools/ref/tests/test_vault.py", sha256 = "2a7d1912468e117538999b889220e075d96a66a7a8eef6facf625142702ab0f6" }, { path = "tools/make_vault_vectors.py", sha256 = "0410fbbf26fdae449a09c41b8c48644a316d71c928816a6e63e5d9d6a2d7b2af" }, { path = "spikes/vectors/vault/blob.json", sha256 = "e8eca8bf2ca55458b31717288f6fe487efdc12f1f35dbebca750bcecd6cb66ac" }, { path = "spikes/vectors/vault/keys.json", sha256 = "14a2f44a39eb37784746fc804fd968a382cf4b15ba78ee35770a2da2692fc583" }, { path = "crates/pneuma-vault/src/blob.rs", sha256 = "b7d33be6b31c13fedfe728c39df3f3e71c3599d9fd5363f1d57d22ada4b2a65c" }, { path = "crates/pneuma-vault/src/keyfile.rs", sha256 = "bca5d4d8b145c685d4e6cf34a83d065ef5117327a83a080ea1d0f16cf742d0e3" }, { path = "crates/pneuma-vault/tests/vectors.rs", sha256 = "74509bf1805acd5c05d91f4d71bff2a944332e27dcf65663db301aec0b327e80" }, { path = "crates/pneuma-vault/tests/props.rs", sha256 = "b5f840eb9ce8a09f0f67c23c18b593b2297274054eb257e808a50c127a202e4e" }]
checks = [{ command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }, { command = "cargo test --locked -p pneuma-vault", by = "local" }]
captured = [{ run = "49027788723", job = "vectors" }, { run = "49027788723", job = "rust" }, { run = "49027788723", job = "macos" }]

[[claim]]
id = "rule-07-02-custody"
says = "Custody holds: at most two generations, the previous key opens its file during a change, and no key sits under a backup path."
artifacts = [{ path = "docs/contracts/vault.md", section = "5. The seams", sha256 = "b3a9eb108cd73fc92f8883ac168afa2be2cc87641833cad5c5094903766e8e59" }, { path = "docs/contracts/vault.md", section = "6. Custody", sha256 = "bb6303522b883d360dd7a3a5f56338373913d249353283a57787b1a05aa5288d" }, { path = "crates/pneuma-vault/src/store.rs", sha256 = "3b8a2d9466d6e46167f92025d1ab3caa8a346d0e3ae513432015688e6cdcd774" }, { path = "crates/pneuma-vault/src/custody.rs", sha256 = "eb708a1b1d8f8def589c966da4c7f3bd1a217819e12608f99073da51bd6193c5" }, { path = "crates/pneuma-vault/src/durable.rs", sha256 = "da95622d3bd262b2274441717e8c0dbf4b86d9f24e4f6e06b258ce63dfa75ce1" }, { path = "crates/pneuma-vault/tests/custody.rs", sha256 = "7adab6f52998e77f76338e533cdca74e98dba823d57fcdb7c8f2bd8b6238ddfc" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test custody", by = "local" }]
captured = [{ run = "49027788723", job = "rust" }, { run = "49027788723", job = "macos" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants in the formats, CI is green, and the vault crate contract's readings are recorded."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants", sha256 = "ec5ae4e3dcfdece00bb8ce35932003efc96ecf4406568f1490b0d763505feef4" }, { path = "docs/contracts/vault.md", section = "Readings", sha256 = "670e6b6d1a63d905d3ef9fedaf90eae31a1b2b64e67fde2fda1dcc7091c9832b" }, { path = ".cargo/mutants.toml", sha256 = "4427fcc5ac5e0b3bc511a1458e2ae66fa6a595f2cefeeab1c1a3ba895104674c" }, { path = "tools/hand_mutants.toml", sha256 = "f67fb234ec65fc3dabef0411528318200336715fc0744d1ad483df857860ebef" }]
checks = [{ command = "cargo mutants -p pneuma-vault", by = "local" }, { command = "python3 -B tools/hand_mutants.py vault:", by = "local" }]
captured = [{ run = "49027788723", job = "rust" }, { run = "49027788723", job = "vectors" }, { run = "49027788723", job = "macos" }]
```
