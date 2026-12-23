# Vault: contract

This contract fixes the vault of design 6 ("Writing", "Erasure") and foundation section 3.3's `pneuma-vault`. Part 1, written for step F4.1, fixes the cipher, the blob format `pneuma-blob/0`, the key file `pneuma-keys/0`, the seams for keys, entropy and durable writes, and key custody across a change of generation. Later parts append their own sections after section 6: part 2 (F4.2a and F4.2b) the writes, batches, the idempotency map and reads; part 3 (F5) erasure, recovery, checkpoints and the anchor file. Each part adds its cases after the last id here. Part 2's first half, written for step F4.2a, is sections 7 and 8: init and open over a CER log, rule-set records, write batches, batch times, the durable sync after each commit, the start-up sweep, fault points and retries. Part 2's second half, written for step F4.2b, is sections 9 to 12: the idempotency map and `Written`, the fact log and blob states, hit verification, and export. Part 3 begins with section 13, written for step F5.1a: key-file rotation of a vault, the recovery copy's place in a change, and a fault point at each of its steps. Part 3's step F5.3 is section 14: checkpoints, the anchor file `pneuma-anchor/0` and its check, and retries of anchor files and exports; its cases are A1-A24. Part 3's step F5.1b is section 15: erasure in seven steps, each with its fault point, the matching copies, the tombstone `pneuma/erasure@1` and question 26's erased row; its cases are T1-T7. Part 3's step F5.2 is section 15.8: the erasure canary, the check of every hit against the tombstone's classes, and the previous generation; it adds no case and no code to the crate. Part 3's step F5.5 is section 16: the recovery key, the recovery copy `pneuma-recovery/0` written at init and at every change, and `restore` from the recovery secret alone; its cases are R1-R15. E08-T07 is section 17 and an amendment of section 14: the anchor file becomes `pneuma-anchor/1`, which lists every erasure tombstone its checkpoint covers with the inclusion proof of its entry, and a vault opened with it after a restore re-applies each erasure its log lacks before it reads anything else; its cases are A25-A42. E08-T99 amends sections 4, 14 and 17 for the F5 milestone review: the key file becomes `pneuma-keys/1`, which seals the store key's seed (reading 80, cases V40-V44), and the anchor file `pneuma-anchor/2`, which lists the person's withdrawals and restores as it lists tombstones, so a restored vault writes each its log lacks again (reading 81, cases A43-A53). E09-T05 amends sections 5 and 8: a capture batch hands its blob files and folders to the drive and flushes the vault's own files once for the batch, with the key file's two full flushes, rather than each blob's three (reading 82). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design section 6 ("Writing", "Erasure"); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (mutants), 3.2 (dependencies and the delete guard), 3.3 (`pneuma-vault`: the blob, the key file, recovery's public key and the seams), 4.3 (the pinned crates), 5.8 (the crate's tests) and 7.1 (F4.1); [profile.md](profile.md) section 9, for the idempotency key the blob carries and the keyed witness hash it leaves to this step; [scan.md](scan.md) section 12, for the delete guard. RFC 8439 section 2.8.2 and draft-irtf-cfrg-xchacha-03 appendix A.3.1 for the AEAD vectors. Ayva `deploy/ubuntu/appdeploy/tests/test_e55_t29_seal_custody.py:78`, `:97` and `:112` for the shape of the custody tests, and Ayva `packages/evidence/dss_evidence/activity_peo.py:31` for the minimum key length, as foundation 3.3 cites them; no Ayva code is used. No CER code is used in part 1. Since Epic 43 the evidence store is the app's own, copied from CER at commit `015d60cd` (design 1; `NOTICE`): CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, and their `evidence_*` paths, are this repository's `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, and CER is named only as where they came from.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_vault_vectors.py` | The generator. Before it writes anything it checks the Python cipher against the published vectors, seals every blob and key-file vector from its seed, opens each back and parses its layout, and gives every refusal its code. `--check` fails when a committed file differs from a fresh run, a case id below has no vector case, or "Conformance" lists other error codes than `tools/ref/vault.py`. There are no checks against CER (`--cer`). |
| `tools/ref/xchacha.py` | A Python ChaCha20, HChaCha20 and Poly1305 and their two AEADs, standard library only, for the vectors (section 1.2). |
| `tools/ref/vault.py` | The layouts: the seeded stream, the blob's plaintext and file, the key file's body and file, the witness and content hashes, the anchor file, the tombstone (`tombstone`, section 15.3), the recovery copy (`seal_recovery` and `open_recovery`, section 16), and `ERRORS`. Standard library only, sealing through `tools/ref/xchacha.py` and agreeing keys through `tools/ref/x25519.py`. |
| `tools/ref/x25519.py` | X25519 (RFC 7748, section 5), standard library only, for the recovery copy's vectors; `tools/ref/tests/test_x25519.py` checks it against RFC 7748's sections 5.2 and 6.1. |
| `spikes/vectors/vault/recovery.json` | R1-R15: recovery copies sealed from seeds, one to RFC 7748's published key pair, and the refusals of section 16.5. |
| `spikes/vectors/vault/aead.json` | V1-V6: the published vectors, and refusals of an altered tag, an altered AAD and keys of 31 and 33 bytes. |
| `spikes/vectors/vault/blob.json` | V7-V20 and V39: three blobs sealed from seeds, and the refusals of section 3.4. |
| `spikes/vectors/vault/keys.json` | V21-V38 and V40-V44: key files created from seeds and the next generation of each, `pneuma-keys/0` and `/1`, and the refusals of section 4.4. |
| `spikes/vectors/vault/snapshot.json` | V45-V63: snapshots sealed in pieces from seeds by `seal_pieces` of `tools/ref/vault.py`, and the refusals of section 11.4. |
| `spikes/vectors/vault/tombstone.json` | T1-T7: tombstones from what an erasure found, sealed by `tools/ref/profile.py`, and the profile's refusals (section 15.3). |
| `spikes/vectors/vault/anchor-file.json` | A1-A53: the anchor file of a scripted log, each verdict of its check, and the refusals of its layout (section 14); from A25, the tombstones a `pneuma-anchor/1` file lists, each edit of one, and `pneuma-anchor/0` still read; from A43, the person's withdrawals and restores a `pneuma-anchor/2` file lists, each edit of one, and `pneuma-anchor/1` still read (reading 81). |
| `tools/ref/ed25519.py`, `tools/ref/cerlog.py` | Ed25519 (RFC 8032) and a model of CER's `MemLog`, its objects, attestations, entries, trees, consistency proofs and inclusion proofs, standard library only, for the anchor file's vectors (reading 43). |
| `crates/pneuma-vault/` | The crate: an impure crate, since it writes files and reads the system's randomness. |
| `crates/pneuma-vault/tests/vectors.rs` | Every vector case through the crate. |
| `crates/pneuma-vault/tests/custody.rs` | The custody, key-store and durability tests of sections 5 and 6. |
| `crates/pneuma-vault/tests/props.rs` | Round trips of both formats with `proptest`. |
| `crates/pneuma-vault/src/vault.rs`, `ledger.rs`, `gate.rs`, `sweep.rs` | Part 2: the vault and its batches, the two CER logs, the batch clock, and the start-up sweep. |
| `crates/pneuma-vault/tests/writes.rs` | The init, open, rule-set, batch, duplicate, stale-heads, sweep, fault-point, retry and durability tests of sections 7.4 and 8.7. |
| `crates/pneuma-vault/tests/clock.rs` | The batch-time tests of section 8.7. |
| `crates/pneuma-vault/tests/common/writes.rs` | Synthetic records, rule sets and seams for the write tests. |
| `crates/pneuma-vault/src/idem.rs`, `hits.rs`, `reads.rs` | Part 2's second half: the idempotency map and its snapshot file, the open-time check, and the reads (the fact log, blob states, hit checks and export). |
| `crates/pneuma-vault/tests/reads.rs` | The idempotency, crash, map-file, fact-log, blob-state, hit-verification and export tests of sections 9.5, 10.3, 11.3 and 12.2. |
| `crates/pneuma-vault/src/anchor_file.rs` | Part 3: the anchor file, its layout, its offline signature check, `check_anchor_file` and its write (section 14). |
| `crates/pneuma-vault/tests/anchor_file.rs` | The checkpoint, anchor-file, fault-point and retry tests of section 14.6. |
| `crates/pneuma-vault/tests/common/reads.rs` | `Edited`, a log whose reads give edited lines and objects, as edited rows of `log.db` would; deliveries built from chosen idempotency keys; tombstones; and the helpers that edit a copy of `log.db`. |
| `crates/pneuma-vault/src/rotation.rs` | Part 3, F5.1a: `Vault::rotate` and `Vault::generation` (section 13). The steps of a change, `RecoverySeal` and `resume` stay in `custody.rs`. |
| `crates/pneuma-vault/tests/rotation.rs` | The crash and custody tests of section 13.3, on `MemLog` and `SqliteLog`. |
| `crates/pneuma-vault/src/erasure.rs` | Part 3, F5.1b: `Vault::erase`, its steps and fault points, `Derived`, the matching copies and the tombstone (section 15). With `sweep.rs`, the only module that removes files. |
| `crates/pneuma-vault/tests/erasure.rs` | The erasure, crash, removal, re-delivery, refusal and tombstone tests of section 15.7, on `MemLog` and `SqliteLog`. |
| `crates/pneuma-vault/tests/common/erasure.rs` | `Halt`, a fault point that stops an erasure after a step; `Ids`, a derived store that keeps record ids; a vault with each kind of matching copy; and `problems`, what an erasure left that it should have removed. |
| `crates/pneuma-vault/tests/canary.rs` | Part 3, F5.2: the erasure canary of section 15.8, on `SqliteLog` and `MemLog`. |
| `crates/pneuma-vault/tests/common/canary.rs` | A vault holding a hook capture of a canary text and a paste copy of it; the needles; the search of every file and every sealed body, each hit placed in a class; and `unlisted`, the hits the tombstone does not explain. |
| `crates/pneuma-vault/src/recovery.rs` | Part 3, F5.5: `RecoverySecret`, the copy `pneuma-recovery/0`, `X25519Seal` and `restore` (section 16). |
| `crates/pneuma-vault/tests/recovery.rs` | The init, restore, absent-secret, cut-change and refusal tests of section 16.6, on `SqliteLog`. |
| `crates/pneuma-vault/src/reapply.rs` | E08-T07: `Vault::open_with_anchor_file`, the comparison of a log with an anchor file before it is read, the erasures re-applied from the file's tombstones, the `erasure-reapplied` event, and `RestoreCheck` (section 17). It removes nothing itself: it runs the erasure's own steps in `erasure.rs`. |
| `crates/pneuma-vault/tests/restore.rs` | The listed-tombstone, re-application, canary, no-anchor, older-anchor, foreign-anchor, crash and partial tests of section 17.6, on `SqliteLog`. |
| `crates/pneuma-vault/tests/common/rotation.rs` | `TestSeal`, the vault's own seal `X25519Seal` under the name the tests use, and `open_copy`, which opens a copy with the tests' recovery secret (reading 61); `Watch`, a fault point that records what the key store and the vault folder hold after each step and stops a change at one; and vaults built with them. |

Every generation is a JSON string. Keys, nonces, ids and files are lowercase hex; texts are `utf8_hex` carriers.

## 1. The cipher

### 1.1 The rule

Both formats seal with XChaCha20-Poly1305 (draft-irtf-cfrg-xchacha-03, section 2.3): a 32-byte key, a 24-byte nonce drawn fresh for each seal, and a 16-byte tag after the ciphertext. The crate uses `chacha20poly1305` 0.11 (foundation 4.3) with its default features off, so no nonce or key reaches the cipher except through the entropy seam (section 2.2). `pneuma_vault::aead::{seal, open}` are the one place it is called; `open` returns the plaintext in a buffer cleared when dropped, or `open-failed`.

### 1.2 Who makes the bytes

The vectors' sealed bytes are made in Python and reproduced in Rust. `tools/ref/xchacha.py` implements ChaCha20 (RFC 8439 sections 2.3 and 2.4), Poly1305 (2.5), AEAD_CHACHA20_POLY1305 (2.8) and HChaCha20 and AEAD_XChaCha20_Poly1305 (draft sections 2.2 and 2.3) in the standard library; `tools/ref/tests/test_xchacha.py` checks it against RFC 8439 section 2.8.2, the draft's HChaCha20 vector (section 2.2.1) and its appendix A.3.1. The generator seals each blob and key file from its seed with that module; the crate must give the same bytes from the same seed with the RustCrypto crate, and open them. So two implementations of the cipher agree on every vector, and neither is checked only against itself (reading 1).

### 1.3 Tests

- **V1** is RFC 8439 section 2.8.2, through the dependency, since the vault itself seals only with XChaCha20; **V2** is the draft's appendix A.3.1, through `aead::seal` and `aead::open`.
- **V3-V6.** An altered tag and an altered AAD give `open-failed`; keys of 31 and 33 bytes give `short-key` and `long-key`.

## 2. Keys and entropy

### 2.1 Keys

Every key the vault holds is exactly 32 bytes: data keys, the witness, id, term and snapshot keys, and each generation's key-encryption key (KEK). `Key::new` refuses fewer bytes with `short-key` (foundation 3.3) and more with `long-key` (reading 2). A key's bytes are cleared when it is dropped and never formatted: its `Debug` prints `Key(..)`.

### 2.2 Entropy

`Entropy::fill` fills a buffer or fails with `entropy` (reading 3). `OsEntropy` is `getrandom::fill`, the only place the crate reads the system's randomness (foundation 4.3). `SeededEntropy` is the stream the vectors and tests draw from: block i is SHA-256 of the seed followed by i in eight bytes, big-endian, from i = 0, and draws take its bytes in order, however they are cut.

Draws happen in this order, which the vectors fix:

| Operation | Draws, in order |
|---|---|
| `BlobPlain::new` | salt (32) |
| `seal_blob` | blob id (16), data key (32), nonce (24) |
| `KeyFile::create` | witness, id, term and snapshot keys (32 each) |
| `KeyFile::next` | the new snapshot key (32) |
| `KeyFile::seal` | each wrap's nonce (24) in body order, then the outer nonce (24) |
| `create_keys` | the KEK (32), then `KeyFile::create`, then `KeyFile::seal`, then `seal_recovery` (section 16.3) |
| `rotate` | the new KEK (32), then `KeyFile::next`, then `KeyFile::seal`, then the recovery seal's own draws (section 13.1) |
| `seal_recovery` | the ephemeral secret (32), then the nonce (24) |
| `RecoverySecret::draw` | the secret (32) |

## 3. The blob `pneuma-blob/0`

### 3.1 The plaintext

| Bytes | What |
|---|---|
| 32 | the salt, random |
| 32 | the keyed witness hash: HMAC-SHA256 under the witness key of the witness bytes before redaction |
| 4 | the count of idempotency keys, big-endian |
| 32 each | the record's idempotency keys, the bytes whose hex `pneuma_profile::idem_key` gives, in the order given |
| the rest | the redacted bytes, possibly none |

`content.hash` is `sha256:` and the lowercase hex of the plaintext's SHA-256 (foundation 3.3), so the salt keeps a guess at the text from being confirmed. The witness key is used for nothing else, so the hash takes the bytes with no label (reading 4).

### 3.2 The file

| Bytes | What |
|---|---|
| 13 | the format id, `pneuma-blob/0` |
| 1 | zero |
| 16 | the blob id, random; the file's name is its lowercase hex |
| 24 | the nonce |
| the rest | the plaintext sealed under the record's data key, with its tag |

The AAD is the format id, a zero byte, the blob id and the record id's 71 ASCII bytes (`sha256:` and 64 hex). So a blob opens only as its own record's, under its own name. The record id is the id of the record whose `content.hash` is the plaintext's, so the plaintext is built first (`BlobPlain::new`), the record next, and the blob sealed last (`seal_blob`).

### 3.3 Opening

`open_blob(file, blob id, record id, data key)` checks, in order: the format id and zero byte (`bad-format`); at least 70 bytes (`bad-layout`); the blob id in the header (`wrong-blob`); the tag (`open-failed`); then the plaintext: at least 68 bytes, and a count whose keys fit (`bad-layout`). A data key of the wrong length is refused before, when the key is made.

### 3.4 Tests

- **V7-V9.** A turn with one idempotency key, a blob with two keys and no bytes, and a note with none: each reproduced from its seed (salt, witness hash, plaintext, content hash, blob id, data key, file) and opened back.
- **V10-V20, V39.** Another record id or data key, an altered byte, a file cut to 70 bytes: `open-failed`; another format id, or a file of the format id alone: `bad-format`; a file of 69 bytes, a count past the plaintext's end, a plaintext of 67 bytes: `bad-layout`; another blob id: `wrong-blob`; a data key or witness key of 31 bytes: `short-key`.
- `props.rs`: any plaintext round-trips, and any plaintext sealed under any record opens only under its own blob id, record id and key.

## 4. The key file `pneuma-keys/1`, and `/0`

### 4.1 The file and its body

| Bytes | What |
|---|---|
| 13 | the format id, `pneuma-keys/1`, or `pneuma-keys/0` for a file that seals no store key (reading 80) |
| 1 | zero |
| 8 | the generation, big-endian |
| 24 | the outer nonce |
| the rest | the body sealed under the generation's KEK, with its tag; the AAD is the 22 bytes before the nonce |

| Body bytes | What |
|---|---|
| 32 | the recovery public key (foundation 3.3; section 16) |
| 72 each | the witness, id, term and snapshot keys, each wrapped, in that order |
| 72 | in a `/1` file only, the store key's seed, wrapped (reading 80) |
| 4 | the count of data keys, big-endian |
| 88 each | each data key: its blob id (16), then its wrap, by strictly ascending blob id |

A wrap is a nonce (24) and the key sealed under the KEK with its tag (48). Its AAD is the format id, a zero byte, the generation (8), the role (`witness`, `id`, `term`, `snapshot`, `store` or `data`), a zero byte, and for a data key its blob id. So each wrapped key names its format, generation, role and blob in its AAD, as foundation 3.3 asks, and the outer seal covers the recovery public key and which keys the file holds (reading 5).

### 4.2 Generations

`KeyFile::create` gives generation 1, with no data keys and no store key; `create_keys` and `Vault::init` give it the store key's seed, so the file they write is `/1`. `KeyFile::seal` writes `/1` when the file holds a store key and `/0` when it holds none. `KeyFile::next` gives the next generation, with the same keys, the store key's among them, but a fresh snapshot key, as foundation 3.3's erasure step 2 asks; after the largest generation, `generation-overflow`.

### 4.3 Opening

`KeyFile::open(file, generation, KEK)` checks, in order: either format id and a zero byte (`bad-format`); at least the least key file of that format, 386 bytes for `/0` and 458 for `/1` (`bad-layout`); the header's generation (`wrong-generation`); the outer tag (`open-failed`); the body's length against its count, and its blob ids strictly ascending (`bad-layout`); then each wrap's tag, the named keys first (`open-failed`). `KeyFile::generation_of` reads the header alone, with the first two checks.

### 4.4 Tests

- **V21-V23.** `/0` files, still read: a new file with no data keys; a new file with three data keys, given out of order and written in order; and the next generation of that file with one data key dropped, which is what `rotate` writes. Each reproduced from its seed (the KEK, every key, the body and the file) and opened back.
- **V40-V44** (reading 80). A new `/1` file sealing the store key's seed, with no data keys, which is what `create_keys` writes; the next generation of a `/1` file holding three data keys, with one dropped, which keeps the seed and is what `rotate` writes; a `/1` file of 457 bytes: `bad-layout`; an altered store key wrap: `open-failed`; a `/1` body sealed under a `/0` header: `bad-layout`, since its count is read where the `/0` body has it.
- **V24-V38.** Another KEK, an altered body byte, an altered named wrap, wraps whose blob ids are exchanged, a body sealed for another generation: `open-failed`; a generation-2 file read as generation 1: `wrong-generation`; another format id: `bad-format`; files of 45 and 385 bytes, data keys out of order, a blob id twice, a trailing byte, a count one short: `bad-layout`; KEKs of 31 and 33 bytes: `short-key` and `long-key`.
- `props.rs`: any key file round-trips under its KEK and generation.

## 5. The seams

### 5.1 The key store

`KeyStore` keeps each generation's KEK outside the vault folder: `generations`, `get`, `put`, `delete`, and `current`, the newest generation and its key (`no-generation` when there is none). Every store keeps the custody rules (foundation 5.8, "Custody"):

- `put` refuses a generation not after the newest held (`stale-generation`), and a third generation (`third-generation`), so no store ever holds more than two;
- `delete` refuses the newest generation (`delete-newest`), so a store that holds a key never loses its last; a generation not held is already deleted.

`MemKeyStore` holds keys in memory. `FileKeyStore` holds each as a file `kek-<generation>` of 32 bytes, readable by its owner only, in a folder of its own. `FileKeyStore::open(dir, backups, durable)` refuses (`under-backup`) a folder that is, or lies under, any backup path it is given, compared after symbolic links are resolved, before it makes any folder, so a store refused leaves none; the vault folder is always one of them (reading 6). Its `delete` is the one removal in part 1, marked `DELETE-OK` with its reason ([scan.md](scan.md), section 12). The system keychain waits for the app.

### 5.2 Durable writes

`sync_durable(f)` is `File::sync_all`, which issues `F_FULLFSYNC` on Apple targets and `fsync` on Linux (foundation 3.3; question 25). `write_out(f)` hands a file's data and metadata to the drive without flushing the drive's cache: plain `fsync` on Apple targets, through `rustix`'s safe call, and `File::sync_all`, which is `fsync`, elsewhere; only a later full flush makes it durable on a Mac (section 8.4; reading 82). Every sync goes through the `Durable` seam, given the file and its path, so tests count and order them: `sync` is a full flush and `write_out` a write-out, which a seam that does not tell the two apart syncs. `SyncDurable` is the real one, with `sync_durable` and `write_out`. Every file the vault writes in part 1, the key file and a file store's KEK, is written to `.<name>.tmp` in its folder, synced, renamed over `<name>`, and the folder synced: two syncs per write, the file's then the folder's. A rename on its own, as at the end of a change, syncs the folder once.

### 5.3 Tests

- Each custody rule of a store, on both stores; a file store under a backup path, at it, through a symbolic link, and beside it; a store's KEK files and their mode; a store reopened sees its generations.
- The durability seam records the temporary file's sync before the folder's, for the key file and a KEK. With a memory store, `create_keys` makes four syncs, two for `keys` and two for `keys.recovery`, and `rotate` six (section 13.1); a file store's `put` adds two.
- `custody::sync_durable_is_a_full_flush_on_apple_and_fsync_on_linux` reads which call `sync_durable` makes from the error the system gives for files no drive holds (E20-T01). On Apple targets `fcntl(F_FULLFSYNC)` refuses `/dev/null` with ENODEV and a pipe with EBADF, where `fsync` takes `/dev/null` and refuses a pipe with EINVAL; on Linux `fsync` refuses both with EINVAL. The `macos` job runs it on each push. Its cost per batch on a Mac is measured by `pneuma-synth`'s `pneuma-flush-cost` ([synth.md](synth.md), section 9).
- `custody::write_out_is_fsync_without_the_full_flush` reads `write_out`'s call, and the real seam's, the same way (E09-T05): on Apple targets it takes `/dev/null` and refuses a pipe with EINVAL, as `fsync` does and `F_FULLFSYNC` does not; on Linux it refuses both with EINVAL.

## 6. Custody

### 6.1 Files and steps

The vault folder holds `keys`, the key file, and during a change `keys.next`; `keys.recovery`, the recovery copy of the current generation's KEK, and during a change `keys.recovery.next` (sections 13 and 16). `create_keys` refuses (`exists`) when the store holds a generation or the folder a key file; otherwise it draws the KEK, seals `keys` and the KEK's recovery copy, writes `keys`, then `keys.recovery`, then puts the KEK (reading 7; section 16.3). `open_keys` opens the file of the store's newest generation, `keys.next` if a change has put its key and `keys` otherwise; `missing` when there is no key file, `wrong-generation` when neither is of that generation.

`rotate` changes generation n to n + 1, after `resume` finishes any change a crash cut short, in six steps, a fault point after each (four in part 1; F5.1a added the two of the recovery copy, section 13):

| Step | What | Store holds | Key files | Recovery copies |
|---|---|---|---|---|
| `NextWritten` | `keys.next` written: generation n + 1 under a new KEK | n | `keys` (n), `keys.next` (n + 1) | `keys.recovery` (n), if any |
| `RecoveryWritten` | `keys.recovery.next` written: the new KEK sealed to the recovery public key | n | the same | and `keys.recovery.next` (n + 1) |
| `KekPut` | the new KEK put | n, n + 1 | the same | the same |
| `OldDeleted` | KEK n deleted: the change has ended | n + 1 | the same | the same |
| `RecoveryRenamed` | `keys.recovery.next` renamed over `keys.recovery` | n + 1 | the same | `keys.recovery` (n + 1) |
| `Renamed` | `keys.next` renamed over `keys` | n + 1 | `keys` (n + 1) | the same |

Until KEK n is deleted it still opens `keys`, its own file; no point holds more than two generations, two key files or two recovery copies. The recovery copy of the new KEK is written before that KEK is put, as foundation 3.3's erasure step 2 says, and so before KEK n and its copy are deleted (reading 33). `rotate` lets its caller change the next generation's data keys, as an erasure removes one (F5).

`resume` authenticates the newest generation's key file before retiring a previous held key or promoting `keys.next`. When `keys.next` matches the newest generation and authenticates, `resume` renames `keys.recovery.next`, if still present, over `keys.recovery`, then `keys.next` over `keys`. If the newest file is missing, of the wrong generation or invalid, the refusal preserves the held keys and the files. `resume` needs only the held KEK to authenticate the file. Opening a recovery copy still takes the recovery secret (section 16.4).

An open can leave an unregistered staged pair. A subsequent rotation can overwrite it. Before rewriting the active generation, the vault removes `keys.recovery.next` and syncs the vault folder, then removes `keys.next` and syncs the folder again. If the first sync refuses after the copy's name disappears, the staged key file still names the work to finish and the next rewrite retries the sync. Once that sync succeeds, the staged pair stays unusable for secret-based recovery even during a cut at the second sync. The vault then writes the active key file through the usual temporary-file rename. A staged file of the active generation must go through `resume` and a rewrite refuses it with `wrong-generation`.

### 6.2 Tests

| Test | What it checks |
|---|---|
| `custody::at_most_two_generations_at_every_step` | After a first change, from generation 1 to 2, a fault at each step of the next, and after `resume`: the store holds one or two generations, the folder one or two key files and one or two recovery copies, as the table above says, both stores refuse a third generation, and each copy opens to its generation's KEK. |
| `custody::the_previous_key_opens_its_file_until_the_change_ends` | After a fault at `NextWritten`, `RecoveryWritten` and `KekPut`, KEK n opens `keys` as generation n; from `OldDeleted`, KEK n is gone; from `RecoveryWritten`, a copy opens to the new KEK. |
| `custody::a_fault_at_each_step_leaves_keys_that_open` | After a fault at each step, `open_keys` gives generation n before `KekPut` and n + 1 from it, with the edited data keys; after `resume` it opens the same generation, and a second `rotate` runs to the next and leaves one generation, `keys` and `keys.recovery` alone. |
| `custody::a_recovery_seal_that_fails_stops_the_change_before_its_key_is_put` | A seal that fails stops the change after `keys.next`: one generation held, generation 1's copy alone, and `keys` still opens. |
| `custody::no_key_under_a_backup_path` | A file store under, at, or linked into the vault folder is refused; after a create and two rotations with the store beside the folder, no file under the folder holds any KEK or any unwrapped key. |
| `custody::short_keys_are_refused` | Keys of 0, 16 and 31 bytes give `short-key` from `Key::new`, and a KEK file of 31 bytes from a file store. A key file cannot hold a short key: each wrap is 72 bytes, so the key it opens to is 32. |

## 7. Init and open

Part 2 begins here, written for step F4.2a: the vault over a CER log, its rule-set records and its write batches (section 8). Its sources are foundation 3.3 (`pneuma-vault`: "Layout", "Init and open", "One batch per capture", "Durable on macOS", "Retries", "Start-up sweep", "Seams"), 5.8 ("Batches", "Rule-set records", "Durability seam", "Fault points", "Retries"), 7.1 (F4.2a) and 12 (questions 25 and 28); [state.md](state.md), reading 1; and CER at the pinned commit, used unchanged: `commit` and `append_if_heads` (CER `crates/evidence-store/src/api.rs:506`, `:521`), its batch rules (`api.rs:36-60`), `MemLog` (`mem.rs:34`), `SqliteLog::init` and `::open` (`sqlite/mod.rs:238`, `:286`) and the clock rules (`crates/evidence-log/src/clock.rs:74-79`).

### 7.1 The layout and init

The vault folder holds `keys` (section 6), `store/`, which holds CER's files only, and `blobs/`, which holds one folder per blob record, named by the 64 hex digits of its record id, holding that record's one blob file, named by its blob id (section 3.2; reading 9). `blob_folder(dir, record)` names the folder.

`Vault::init(dir, seams, clock, name, store_seed, recovery, rules)`, in order:

1. `exists` unless `store/` is absent, empty, or holds only what a killed CER init leaves (`LOCK`, `log.db.init` and its `-journal`, `-wal` and `-shm`), which CER's init takes over; `exists` too when `blobs/` holds a record folder, since a blob is written only after the log exists, so an init cut short leaves none.
2. The key file: the one an init cut short left, when the key store opens it, and `exists` when it holds a data key, which only a batch after init writes, or seals no store key or another (reading 80); when the key store holds no key, a new generation 1 and its recovery copy, written over any key file and copy there, which can seal nothing since the vault has no log (reading 15; section 16.3). A key store that holds a key with no key file is `missing`.
3. `store/` and `blobs/`, each made if absent; the vault folder synced once if either was.
4. The log, through `Ledger::create`, its genesis signed by the store key `store_seed` gives: `SqliteLog::init` in `store/`, or `MemLog::init`, which leaves `store/` empty. CER reads the batch clock once for its genesis (section 8.3).
5. The start-up of section 7.2, which writes every rule set as its record.

A cut at any step leaves a folder that `init` takes over, or, once the log exists, one that `open` finishes.

### 7.2 Open and start-up

`Vault::open(dir, seams, clock, rules)` refuses `foreign-file` when `store/` holds any name but `log.db`, `log.db-wal`, `log.db-shm` and `LOCK`, then opens the log through `Ledger::open` (`SqliteLog::open`; a log in memory cannot be opened from its folder, so `MemLog` gives `store: S_NOT_A_STORE`). `Vault::reopen(rules)` closes the writer and opens the same log again, with the same seams and batch clock (`MemLog::reopen` for a log in memory, which keeps its clock; reading 13).

Then the start-up, in order: `resume` finishes a change of generation a crash cut short (section 6.1); the key file opens; the last batch's `received_at` is read from the log's last entry; the log is read into memory (section 9.3), the open-time check of section 11 with it; the sweep of section 8.5 runs, unless that check found damage; and the rule-set records of section 7.3 are written.

### 7.3 Rule-set records

The vault takes the rule-set records from its caller, as a function of a read seq and its `received_at` (`RuleRecords`, which `pneuma_decide::Shipped::records` is), so the vault does not depend on the rule engine (reading 14). At each start-up it calls it with the log's head seq and the last batch's `received_at`, and writes, in one batch, every record whose set the log holds under no record of the same hash: the log holds a set's hash when one of the heads of the set's subject (`set`, the set id) in the rule-set lane is an object whose profile data names that hash. A rule-set record's `prev` is always empty, so every record of a set is a head of its subject. `init` therefore writes each shipped set once; an open writes nothing until a shipped set's hash changes, and then that set alone. A record of another kind, or one with no hash, is refused with `record`.

### 7.4 Tests

`tests/writes.rs`, each on `MemLog` and `SqliteLog` unless it names one:

| Test | What it checks |
|---|---|
| `writes::rule_sets_are_written_at_init_and_again_only_for_a_new_hash` | `init` writes the six shipped sets in one batch, after the genesis; a second open writes nothing; a decay set with `fade_out` moved is written at the next open, once, and the old hash stays held. |
| `writes::a_rule_set_record_that_is_not_one_is_refused` | A record of another kind, and a rule-set record with no hash: `record`. |
| `writes::init_needs_an_empty_store_and_open_its_files_only` | A foreign file in `store/`: `exists` from `init` on either log, `foreign-file` from `open` and `reopen`; what a killed CER init leaves is taken over; a store that exists: `exists`. |
| `writes::init_refuses_a_folder_whose_blobs_or_key_file_hold_records` | On both logs, after one capture with `store/` moved aside: `exists`, every blob file and data key kept; with `blobs/` moved aside too, the key file's data keys alone give `exists`; a record folder in `blobs/` beside a key file with no data key gives `exists` (K02). |
| `writes::init_takes_a_blobs_folder_with_no_record_folder_and_refuses_one_it_cannot_read` | A `blobs/` holding a folder of another name and a file with a record's name: `init` goes on. A `blobs` that is a file: `init` fails with `io` before it writes a key file. |
| `writes::a_sqlite_vault_opens_again_from_its_folder_and_a_memory_one_cannot` | A `SqliteLog` vault opened from its folder keeps its log and keys and writes on; `MemLog` gives `store: S_NOT_A_STORE`. |
| `writes::init_takes_over_the_keys_an_init_cut_short_left` | A key file whose key the store holds is kept byte for byte; one whose key was never put is replaced by generation 1; a key with no key file: `missing`. |
| `writes::an_init_stopped_after_its_rule_sets_commit_opens` | An init stopped after its rule sets' batch commits opens from its folder with the six records and writes nothing. |

## 8. Batches

### 8.1 A capture

The caller builds each blob's plaintext with `Vault::plain` (a fresh salt, and the witness bytes hashed under the key file's witness key), builds its record with the plaintext's `content.hash`, and seals the blob once with `Vault::seal_blob`, so that a retry passes the same bytes (reading 10). `Vault::write_capture(&CaptureBatch { blobs, records })` then, in order:

1. Seals every record (`pneuma_profile::seal`; `record` when the profile refuses one).
2. Checks the blobs: every blob record of the batch has exactly one blob, which opens as its record's under its data key and whose plaintext's hash is its `content.hash`, and every blob is a blob record's; `blob-mismatch` otherwise.
3. Looks up each blob's idempotency keys in the map (section 9.2): when every blob record of the batch has a held key, returns `Written::Already` with the original receipts, syncing the log first when they lie past the seq it is synced through (section 8.4), and writes nothing; when only some have, refuses with `partly-held`.
4. Opens the batch past the last batch's `received_at` (section 8.3).
5. Writes each blob in its record's folder (the folder made if it is new; the file to a temporary name, handed to the drive with `write_out`, renamed), with the retry rule of section 8.6. Then hands each blob record's folder, in batch order, and `blobs/` to the drive, once each for the batch, whether its blob is new or an earlier try's (section 8.4).
6. Writes the key file again at its generation with the batch's data keys (`blob-differs` when a blob id already holds another key, checked before any folder is handed on), unless it holds them all: its temporary file flushed in full, renamed, and the vault folder flushed in full. When it holds them all, `blobs/` takes the full flush in place of its write-out. Either way the batch's blobs, folders and data keys are durable before step 7.
7. Commits the records, in batch order, as one CER `commit`: all or nothing. The map takes the batch's rows from the plaintexts it checked, and the vault reads the new lines (sections 9.1, 10.1 and 11.1).
8. Syncs `store/log.db-wal` (section 8.4).
9. Returns `Written::New` with CER's receipts, one per record, in batch order.

A batch with no record writes nothing, reads no clock and returns `Written::New` with no receipt.

### 8.2 Events

`Vault::append_events(records)` is the same batch with no blob; a blob record in it is `blob-mismatch`. Each record whose kind replaces its `prev` goes in with `if_heads` its `prev`: its subject and lane must have exactly those heads (none for an empty `prev`), so a race, or an event read at a stale head, gives `store: S_STALE_HEADS` and fails the batch, never a fork. A record of a kind whose `prev` is always empty is appended with no comparison: it replaces nothing, so it cannot fork (reading 11). These are CER's `append_if_heads`, as one `commit`. A record the log already holds gets the original entry's receipt with `duplicate: true`, which is success: a deterministic event run again, alone or among new ones, writes nothing for itself. A batch of duplicates only writes nothing and leaves the last batch's time unchanged.

### 8.3 Batch times

CER truncates its clock's reading to the millisecond and gives a batch the last one's `received_at` when the reading is not past it (CER `crates/evidence-log/src/clock.rs:74-79`), and `pneuma-state` reads a run of equal times as one write batch ([state.md](state.md), reading 1). So the vault opens each batch itself (question 28's default): it reads its own clock until the reading, truncated to the millisecond, is past the last batch's `received_at`, pausing 1 ms (`CLOCK_PAUSE`) after each that is not, at most 100 readings (`CLOCK_READS`); then it keeps that reading, and the clock it gave CER returns it, once, to the commit that follows. When no reading passes, the batch is refused with `clock-behind` before anything is written (reading 12). The last batch's time is read from the log at start-up and moved by each batch that writes a new entry. Init's genesis takes the first reading.

### 8.4 Durable after commit

After each `commit` and before any receipt is returned, the vault opens `store/log.db-wal` read-only and calls `sync_durable` on it through the `Durable` seam (foundation 3.3, "Durable on macOS"; question 25's default, `docs/decisions.md`, 2026-12-13): on Apple targets `File::sync_all` issues `F_FULLFSYNC`, which flushes the drive's cache, the pages SQLite has handed to the system included, since CER's writer sets no full-flush pragma and CER stays unchanged. A log in memory has no file to flush, so `Ledger::wal` names none and nothing is synced after its commit (reading 13). The vault keeps the seq through which it has synced the log, 0 at each start-up, which cannot know what a stop left unsynced; before `Written::Already` or `lookup` returns receipts past that seq, read back from the log, it syncs the log once more, so no receipt is ever returned before its entry is durable (reading 23). Every other write of part 2, a blob, a blob's folder and the key file, goes through the same seam.

**One flush per batch for the vault's own files** (E09-T05; the owner's decision of 2026-12-17, `docs/decisions.md`). A capture batch's blobs are not flushed one by one: each blob file and each blob record's folder is handed to the drive with `write_out` once in the batch, `blobs/` once, and the full flush of step 6, the key file's, flushes the drive's cache once for all of them, since `F_FULLFSYNC` is `fsync` followed by a flush of everything the drive holds in its cache. The key file keeps both its full flushes: its temporary file's before its rename, so the rename never lands before its bytes, and the vault folder's after it, so the commit never lands before the rename (reading 82). So no `commit`, and no receipt, comes before the batch's blobs, folders and data keys are durable, and no receipt before its entries are. A capture of n blobs on `SqliteLog` makes 2n + 1 write-outs and three full flushes, the key file's two then the log's, the log last; of two blobs, five write-outs and three full flushes, where each was a full flush before, nine in all. On Linux a write-out is `fsync` too, so a batch of two blobs syncs eight times where it synced nine. Rule-set and event batches have no blob and sync the log alone, as before; the start-up sweep, rotation, erasure, the map's file, exports and the anchor file keep their full flushes.

A capture that rewrites the active generation after an unregistered rotation adds the two retirement syncs of section 6.1.

### 8.5 The start-up sweep

At every start-up, `init`'s included, after the log is read (section 9.3), the sweep scans `blobs/` for record folders named with 64 lowercase hex digits. A folder is an orphan when no log object entry names its record. A record is held by the entry's ref. A missing or changed object row is damage for the verifier to report. When the open-time check finds damage in the entries, root, chain or object rows, the sweep leaves all files and keys in place. An undamaged start-up can then sweep. The folder listing it judges, each record folder and the files in it, is read on a thread of its own while the log is read, since it reads only `blobs/`, which nothing changes until the sweep; a listing that cannot be read refuses only a start-up that sweeps (E48-T03).

The sweep first drops the orphans' data keys by rewriting the key file at its generation. A blob id also named in a held record's folder keeps its key (reading 17). If the scan sees orphans whose keys are already absent, the vault syncs its folder before deleting any orphan. A previous attempt can have renamed the key file and stopped before that directory sync. Until the key removal is durable, the orphan folder remains available to identify the key on retry.

The sweep then removes the orphan folders and syncs `blobs/` after each. It removes the temporary files in held folders and syncs each folder it cleaned. Other entries remain. The removals in `crates/pneuma-vault/src/sweep.rs` carry their `DELETE-OK` reasons ([scan.md](scan.md), section 12).

### 8.6 Fault points and retries

`FaultPoint::batch(step)` is called after each `BatchStep`, in order: `BlobWritten` (after each blob, written and handed to the drive), `KeysWritten` (after the folders and the key file, all durable), `Committed` and `Synced`; an error stops the batch there, as a crash would. Rule-set and event batches have no blob, so they reach only the last two. A stop before `Committed` leaves orphan blobs and data keys, which the next start-up sweeps; a stop after it leaves a committed batch.

A retry that finds a blob already written for its record succeeds only if the bytes are identical, and writes nothing for it; another blob in the record's folder, or other bytes under its name, give `blob-differs` (foundation 3.3, "Retries"; Ayva `packages/evidence/dss_evidence/activity_ledger.py:55-70`). So the same batch run again after any stop succeeds: before `Committed` it writes what is missing; after it the map holds the batch's keys, and the batch gets `Written::Already` with its receipts, writing and syncing nothing (section 9.2).

### 8.7 Tests

`tests/writes.rs` and `tests/clock.rs`, each on `MemLog` and `SqliteLog` unless it names one:

| Test | What it checks |
|---|---|
| `writes::a_capture_is_one_batch_with_its_blobs_and_data_keys` | A prompt, a turn and a witness: one receipt each, consecutive seqs, one `received_at`; each blob in its record's folder, opening under the key file's data key. |
| `writes::a_batch_is_all_or_nothing_whichever_item_is_refused` | A batch whose first, second or third item alone is stale writes nothing and moves no time; a capture whose last item is refused writes no entry, and its blobs and data keys are swept at the next open. |
| `writes::a_deterministic_event_run_again_is_a_duplicate_and_success` | The same events again: success, `duplicate: true`, the original seqs and times, the head unchanged; a capture's witness run again beside a new event is a duplicate and the new one is written. |
| `writes::stale_heads_give_s_stale_heads_never_a_fork` | A setting replacing one already replaced, and a first setting of a scope that has one: `store: S_STALE_HEADS`, nothing written; the change of the current head is written; two witnesses of one record are not compared. |
| `writes::a_blob_belongs_to_its_record_in_its_batch` | A blob record with no blob, a blob with no record, two records' blobs exchanged, a blob over another plaintext, a blob given twice: `blob-mismatch`; a record the profile refuses: `record`; empty batches write nothing. |
| `writes::a_fault_at_each_step_of_a_batch_leaves_a_vault_that_opens_and_verifies` | A stop at each `BatchStep`, then a reopen: `verify_log`, and on `SqliteLog` `verify_store`, report nothing; before `Committed` no blob or data key is left, after it each blob opens; the same batch again succeeds, once committed as `Written::Already` with its original receipts, the log synced once first on `SqliteLog` since a reopened vault has synced nothing, and not again for the same receipts or a lookup of them; after another reopen a lookup is the first read and syncs once the same way (K04). |
| `writes::a_crash_at_each_step_leaves_a_sqlite_vault_that_opens_from_its_folder` | The same, with the writer dropped and the vault opened from its folder. |
| `writes::the_start_up_sweep_removes_orphan_blobs_and_their_data_keys` | Orphans from a stop after `KeysWritten` and a temporary file beside a live blob are removed, with the orphans' data keys; folders that are not a record's are left; the syncs are counted. |
| `writes::a_copy_of_a_live_blob_in_a_stray_folder_keeps_its_data_key` | A live blob copied into the folder of a record the log does not hold: the folder is removed, and the live blob's data key is kept and opens it. |
| `writes::retries_succeed_only_on_identical_bytes` | After a stop, the same batch writes only what is missing, and hands both folders and `blobs/` to the drive again; a blob sealed again for its record, a blob file altered on disk, and a blob id under another data key: `blob-differs`; a key that does not open its blob: `blob-mismatch`; identical bytes: success. |
| `writes::sync_durable_runs_after_every_commit_and_before_any_receipt` | On `SqliteLog`: the write-ahead log is synced once per batch, init's rule sets and duplicates included, as the last sync before the receipts, when a fresh reader already sees the batch's last seq; a capture's syncs are those of section 8.4, in order; a refused batch, and an open that writes nothing, sync nothing. |
| `writes::a_memory_log_syncs_its_blobs_and_key_file_only` | On `MemLog`: a capture's syncs are its blobs' and folders' write-outs and the key file's two full flushes, the vault folder's last; init syncs the vault folder only when it makes a folder. |
| `writes::a_capture_hands_each_blob_and_folder_to_the_drive_once_and_flushes_twice` | Captures of one, two and four blobs: each blob file, each blob record's folder and `blobs/` handed to the drive once, 2n + 1 write-outs, then the key file's two full flushes and the log, in section 8.4's order; after a stop at `KeysWritten`, the same batch hands its folders on again and flushes `blobs/` in full, since no key file follows (E09-T05). |
| `writes::no_receipt_before_the_batch_s_blobs_folders_and_keys_are_flushed` | Through a seam that reads the log's head from a fresh reader at every call: each write-out and full flush of the batch's own files comes before its `commit`, the last of them a full flush, and on `SqliteLog` the write-ahead log's sync after it and last; a write-out or a full flush the system refuses gives `io`, no receipt and no entry, and the same batch then succeeds (E09-T05). |
| `writes::a_seam_that_does_not_tell_the_two_apart_syncs_each_write_out` | A seam with no `write_out` of its own syncs each write-out, in the same order. |
| `writes::blob_folders_are_named_by_their_record` | Each blob's folder is `blobs/` and its record id's hex digits. |
| `writes::a_store_that_is_not_a_folder_is_refused` | A file named `store`: `io`, never taken for an empty store. |
| `writes::a_folder_the_system_refuses_is_an_io_error` | On Unix, a vault folder that cannot be written and a blob folder that cannot be listed: `io` with the system's kind. A process the permissions do not bind, such as root, skips the check. |
| `clock::no_two_batches_share_a_received_at_under_a_clock_that_repeats_steps_back_or_moves_too_little` | Under a `ScriptClock` that repeats a reading, steps back twice, moves half a millisecond, and reads in the last batch's millisecond with more digits, seven batches get seven increasing times, each the first reading past the last, and every reading is used. |
| `clock::a_batch_whose_clock_never_passes_the_last_is_refused_and_writes_nothing` | 100 readings at or behind the last batch's millisecond: `clock-behind` after at least 100 pauses, with no entry, blob or time written; the batch tried again writes at the next reading. |
| `clock::a_reopened_vault_opens_past_the_last_batch_in_its_log` | A `SqliteLog` vault opened from its folder reads the last batch's time from its log and waits past it. |
| `clock::a_batch_waits_at_most_100_readings_1_ms_apart` | `CLOCK_READS` and `CLOCK_PAUSE` are the numbers above. |

## 9. The idempotency map

Part 2's second half begins here, written for step F4.2b: the idempotency map (this section), the fact log and blob states (section 10), hit verification (section 11) and export (section 12). Its sources are foundation 3.3 (`pneuma-vault`: "Idempotency", "Reads", "Hit verification", "Export"), 5.8 ("Idempotency", "Hit verification") and 7.1 (F4.2b); [profile.md](profile.md) section 9, for the idempotency keys; and CER at the pinned commit, used unchanged: `LogRead` (CER `crates/evidence-store/src/api.rs`), `prove::inclusion` (`prove.rs:157`), `export` and `verify_export_dir` (`export.rs:101`), and the line and entry forms of `crates/evidence-log`.

### 9.1 What it holds

The map holds, for each live blob record, the idempotency keys its blob's plaintext carries, each naming that record, and the record's keyed witness hash (section 3.1). A key two records carry names the first. It is held in memory and kept up to date through the log's head: after each `commit` it takes the batch's rows from the plaintexts the batch checked, and after each start-up it holds every live record's rows (section 9.3). `Vault::witness_of(record)` gives a record's witness hash, for erasure's matching copies (part 3).

### 9.2 Lookup and `Written`

`Vault::lookup(keys)` finds the first of the keys the map holds and returns the receipts of the batch that wrote its record, or None; receipts past the seq the log is synced through are returned only after one sync (section 8.4). The capturer calls it before it seals a blob, and a prompt's key decides whether the prompt is new (foundation 3.3, "Idempotency"). `write_capture` looks up each blob's keys itself (section 8.1, step 3), so a delivery that reaches it anyway writes nothing twice. A batch is `Written::Already` when every blob record in it has a held key; it carries the receipts of the batch that wrote the record the last blob's key names. A batch with some blob records held and some not is refused with `partly-held`, writing nothing: the capturer builds a batch from what `lookup` found new (reading 22). Otherwise the batch is written and is `Written::New`.

Three reads serve the capturer, which never sees the key file ([capture.md](capture.md), section 4.3): `Vault::holder(key)` gives the record the map holds for a key, so a batch names a held prompt by its id; `Vault::idem_key(parts)` gives a capture's key under the key file's id key (the profile's `idem_key`, `record` when the profile refuses its parts); and `Vault::witness_hash(bytes)` gives the keyed witness hash under its witness key, for a blob's plaintext and a key's `witness` delivery.

A batch's receipts are read back from the log: every entry, attestations and CER's own included, whose `received_at` is its record's, which no other batch shares (section 8.3), each as a CER `Receipt` with `duplicate: true` (reading 23). `Written::receipts` and `Written::into_receipts` give them either way.

### 9.3 The file and its rebuild

`Vault::seal_map()` writes the map to `idem` in the vault folder, through the durable seam (a temporary name, synced, renamed, the folder synced): the snapshot format `pneuma-snapshot/0`, which the index snapshots of F9.1a share (reading 20); the thin exact index's own snapshot is `pneuma-snapshot/1`, sealed in pieces (section 11.4):

| Bytes | What they hold |
|---|---|
| 17 | `pneuma-snapshot/0` |
| 1 | 0 |
| n | the role, `idem` |
| 1 | 0 |
| 8 | the last seq the map has read, big-endian |
| 24 | a fresh nonce |
| rest | the body sealed with XChaCha20-Poly1305 under the key file's snapshot key, with the bytes before the nonce as AAD |

The body is a four-byte big-endian count of key rows, each a 32-byte idempotency key and the 32 bytes of the record id's digest; then a four-byte count of witness rows, each a record's 32 digest bytes and its 32-byte witness hash; then nothing. The vault never seals the map by itself: its caller seals it beside the index snapshot, at the end of an idle pass and after an erasure (reading 21).

At each start-up the vault opens `idem` if it is there. A file that is not this format, holds another role, does not open under the current snapshot key, has a body of another layout, or names a seq past the log's head, is ignored, and the map is rebuilt from the first entry. Then every line after the file's seq is read (section 10.1), and each blob record among them whose blob is live (section 10.2) gives its rows from its plaintext. An erased or missing blob gives none. The file is never removed or rewritten by the start-up.

### 9.4 The crash cases

A crash between a blob's sync and `commit` leaves an orphan blob and no row, since rows are taken only after `commit`; the next start-up sweeps the orphan (section 8.5), and the same delivery writes one record. A crash after `commit` leaves a record whose blob is live; the next start-up reads it past the file's seq, or from the first entry when the file is lost, and the same delivery returns the original receipts.

### 9.5 Tests

`tests/reads.rs`, each on `MemLog` and `SqliteLog`:

| Test | What it checks |
|---|---|
| `reads::a_second_delivery_returns_the_original_receipts_and_writes_nothing` | The same capture again, and the same delivery sealed again with fresh salts: `Written::Already` with the original receipts as duplicates, no blob file, the head unchanged, nothing synced; a prompt delivered twice the same; `lookup` of held, unheld and no keys; two stops of one turn with different bytes: two records; a held prompt with a new turn, in either order: `partly-held`, nothing written; `witness_of` a live record and an unwritten one; `holder` of two held keys and an unheld one, `idem_key` against the profile's under the key file's id key, and refused for a short witness hash, and `witness_hash` against the key file's witness key. |
| `reads::a_crash_between_the_blob_s_sync_and_commit_leaves_one_record` | A stop after `KeysWritten`, then a reopen: no row, no orphan; the same delivery: one record and its two blobs; then `Written::Already`. |
| `reads::a_crash_after_commit_with_the_map_s_file_lost_returns_the_original_receipts` | `seal_map` syncs the file and the folder; a stop after `Committed`, the file removed, a reopen: the delivery, also sealed again, returns the original receipts and writes nothing. A file from before the batch is read and the rest rebuilt past its seq: a key whose blob is lost since is still held from the file, and not from a rebuild without it. |
| `reads::a_map_file_that_does_not_open_at_a_seq_the_log_holds_is_rebuilt` | A file with a key row no blob holds is read at the seq of the record or the head; one at a seq past the head, with a trailing byte, cut short, of another role, or under another key is ignored and the map rebuilt. |

## 10. The fact log and blobs

### 10.1 The fact log

`Vault::facts()` is a `pneuma_profile::MemFactLog`, which is a `FactLog`, held in memory: every pneuma record the log holds, by seq, with its entry's `received_at`. The vault reads every line at start-up and the new lines after each batch it writes, in chunks of 1024 (reading 24). A line gives a record when its entry parses, its object row is there, CER's object check accepts the stored bytes with the entry's ref as their id, and the profile check accepts the object. So CER's own objects (the genesis's and checkpoints') are not in it, and an object whose stored bytes are edited is left out (reading 25). Tombstones (`pneuma/erasure@1`) are read on the way, for blob states.

Each line's reading depends on that line alone: parsing its entry and hashing it for the chain, CER's object check, the profile check, and hashing the record's object against its id for the fact log. So the lines of a chunk are read on up to eight threads, as many as the machine has cores, and their readings are then applied one by one in log order: the chain's verdicts, tombstones, the map's blob rows and the fact log, exactly as a single thread would (E48-T03). The chunks are pipelined: the next chunk's lines are read from the log while one chunk is checked, and a checked chunk is applied while the next is checked. Each chunk is still applied whole and in order, after the one before it. The fact log takes each record through `MemFactLog::push_read` with a `ReadItem`. A `ReadItem` holds a record whose object equals, but for the order of members, the stored object that CER's check accepted under the entry's id. `MemFactLog::push` would seal the record again, repeating CER's object check and the profile check that the line's reading has already passed.

`Vault::term_key()` is the key file's term key, the one key the vault lends out: recall keys its term ids with it ([recall.md](recall.md), section 1.3), and nothing writes it anywhere (F4.5).

### 10.2 Blob states

`Vault::open_blob(record)` gives a blob record's `BlobState` and, when it is `Live`, its redacted bytes, cleared when dropped. `unknown-record` when the fact log holds no blob record of that id. In order:

1. `Erased` when a tombstone in the log names the record as its subject, whether its blob is there or not.
2. `Missing` when the record's folder is not there, holds no file named as a blob id, or its blob id has no data key in the key file.
3. `Altered` when the folder holds more than one blob file, or its one blob file does not open as its record's under its data key, or its plaintext does not hash to the record's `content.hash`.
4. Otherwise `Live`.

A file in the folder whose name is not a blob id is not a blob file and is ignored (reading 26).

`Vault::blob_detail(record)` gives the same state's reason, a `BlobDetail`, for the verifier, which reports each as its own finding ([verify.md](verify.md), section 7): `Erased`; `NoFile` and `NoKey`, which are `Missing`; `Several`, `Unopened` (no blob file opens as its record's under its data key) and `OtherContent` (it opens, but its plaintext does not hash to the record's `content.hash`), which are `Altered`; and `Live`. `unknown-record` as for `open_blob`. `BlobDetail::state()` gives the state, and `open_blob` and `verify_hit` take their states from it (reading 31).

### 10.3 Tests

`tests/reads.rs`, each on `MemLog` and `SqliteLog`:

| Test | What it checks |
|---|---|
| `reads::the_fact_log_holds_every_pneuma_record_with_its_seq_and_time` | The six rule sets at init; after a capture and an event, every pneuma record the log's lines hold, with its seq and `received_at`, and none of CER's own; `by_id`; the same after a reopen. |
| `reads::a_blob_is_live_erased_missing_or_altered` | A live blob's bytes; `unknown-record` for an unheld record and a record with no blob; `Altered` for a changed byte, another record's blob under this one's name, another plaintext sealed as this record's under its blob id and data key, and a second blob file; a file that is not a blob file ignored; `Missing` for a blob id with no data key, no blob file and no folder; a file in place of the folder: `io`; `Erased` once a tombstone names the record, with its blob still there, and after a reopen. `verify_hit` gives the same states, and `blob_detail` the reason for each: `Unopened` for a changed byte and another record's blob, `OtherContent` for another plaintext, `Several`, `NoKey`, `NoFile` for no file and no folder, and `Erased`. |

## 11. Hit verification

### 11.1 The open-time check

At start-up the vault takes the log's newest checkpoint and calls `prove::inclusion(log, 1, size)` once, which reads every leaf up to the checkpoint's size, checks that they give the root of its checkpoint row and its signed object, and checks the signature. Any refusal leaves every entry that checkpoint covers unverified; with no checkpoint there is nothing to cover. The entries after it, the unsigned tail, are checked along the chain as the lines are read: each entry's `prev` must be the hash of the entry before it, or the log id for the first entry of the log, and the last entry's hash must be the head's entry hash. A line whose entry does not parse breaks the chain there. At the first link that fails both of its entries and every later one are unverified (reading 27). The entries each batch adds after start-up are checked the same way as they are read. The vault keeps each entry's verdict and each object entry's seq by ref (reading 28). `Vault::open_check()` reports the checkpoint's size, whether its root held, the seq at which the chain broke, if it did, and the length of the tail.

The thin exact index uses the same checked open. `Vault::seal_index_snapshot` writes `exact-index` through the durable seam as `pneuma-snapshot/1` (section 11.4), role `exact-index`, under the current snapshot key. Its header names the applied seq of the last fact. Its body is the index's saved form ([recall.md](recall.md), section 2.3a), cut into pieces. Every piece is sealed with the header and a binding to this checked open as its AAD, so the binding is authenticated with each piece and is not stored. The binding is a canonical JSON array of the log id, checkpoint id, covered size, signed root, checked head seq and hash, data-key inventory hash and shipped rule-set hashes in order. The covered size and head seq in that array are decimal strings. The inventory hash is SHA-256 of the ASCII label `pneuma-exact-index-data-keys`, a zero byte and the blob ids with a data key in the current key file, in byte order. Each id contributes its fixed-width bytes. A drop at `DataKeyDeleted` changes that inventory before the snapshot key or log changes.

`Vault::open_index_pieces` checks the whole observed head against the open-time checks before considering the cache, then gives the saved form a piece at a time; `Vault::open_index_snapshot` gathers every piece and gives the whole, or none when any piece is refused. A failed root, broken or incomplete chain, or missing or altered log object gives `damaged-log`. A checkpoint written since open needs a reopen before use as a snapshot binding. A cache of another format id, role or seq gives no snapshot, and one whose key or checked binding differs is refused at its first piece, so the intact vault can rebuild. A file in `pneuma-snapshot/0`, as the vault wrote before E54-T04, is another format and is never read as good. The previous key's file after rotation or erasure is unusable. The exact index checks its own identity and rows as described in [recall.md](recall.md), section 2.3.

### 11.2 One hit

`Vault::verify_hit(record)` gives `HitCheck`, in order:

1. `unknown-record` when no object entry the vault could parse names the record.
2. `Unverified` when its entry is not verified.
3. `ObjectAltered` when its object's stored bytes, read again, do not pass CER's object check with that id, or the profile check.
4. For a blob record, `Blob(state)` when its blob is not `Live` (section 10.2).
5. Otherwise `Verified`.

No proof is run per hit: one object read, and for a blob record one blob read, one decryption and one hash of the plaintext.

### 11.3 Tests

`tests/reads.rs`. The tests on both logs read the vault's log through `Edited` (`tests/common/reads.rs`), whose lines, objects and leaf hashes give the text of the log with chosen edits made, as rows of `log.db` edited in place would; the two `SqliteLog` tests edit the bytes of a copy of `log.db` itself.

| Test | What it checks |
|---|---|
| `reads::an_edited_object_fails_only_its_own_hit_and_an_edited_entry_the_open_time_check` | After two captures, a checkpoint and a third capture, every hit is verified. An edited object: that record's hit is `ObjectAltered`, before and after a reopen, every other hit verified, and the record is not in the fact log. An entry the checkpoint covers edited: the root fails, every record it covers is `Unverified`, the tail verified. A tail entry edited: from it on, `Unverified`. The checkpoint's entry, first of the tail, with its `prev` edited: the entry before it stays verified. The last entry edited: it alone. An entry that does not parse: its record `unknown-record`, from the entry before it on `Unverified`. Unedited, a batch after the reopen is checked along the chain. |
| `reads::with_no_checkpoint_entries_are_checked_along_the_chain_from_the_first` | No checkpoint: every entry is the tail; the first entry's `prev` edited: every hit `Unverified`; a turn's entry edited: from it on. |
| `reads::an_edited_object_row_in_a_copy_of_log_db_fails_only_its_own_hit` | On `SqliteLog`, a hex digit of a turn's content hash changed in a closed copy of `log.db`: the copy opens, its root holds, that turn's hit is `ObjectAltered` and every other hit verified. |
| `reads::an_edited_entry_in_a_copy_of_log_db_fails_the_open_time_check` | On `SqliteLog`, a digit of a covered entry's `received_at` changed in a closed copy of `log.db`: the root fails, every record the checkpoint covers is `Unverified`, and the tail is verified. |
| `reads::an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key` | The same snapshot loads on either log after a checked reopen. Missing, stale, damaged snapshot bytes and a prior snapshot key give no cached index. Changes to the signed prefix, the unsigned tail or a checked object refuse the log. |
| `reads::an_index_snapshot_is_read_in_pieces_and_a_wrong_piece_gives_none` | On both logs, a saved form of two whole pieces and five bytes: the file is the header, the 19 drawn bytes and three pieces, and the reader gives them at 65,536, 65,536 and 5 bytes. With the first or a middle piece missing, two swapped, one repeated, the file cut off after a whole piece or inside the last, a piece of another snapshot of the same body, only the header, less than the header, or the same body in `pneuma-snapshot/0`: no snapshot. With a middle piece missing the first still opens and the next is refused, and refused again. The original bytes back, it loads. |
| `reads::a_record_whose_object_row_is_gone_keeps_its_blob_and_data_key` | On both logs, a turn's object row hidden, as a store that lost it: after a reopen its blob file and data key are there and its hit is not verified; with the row back, the hit verifies and the blob is live (K01). |
| `reads::the_sweep_removes_nothing_while_the_open_time_check_finds_damage` | On both logs, an orphan from a stop after `KeysWritten`: with an entry edited, and then with an object that does not hash to its ref, a reopen keeps the orphan and its data key; with the log undamaged, the next reopen sweeps both (K01). |

### 11.4 The index snapshot in pieces, `pneuma-snapshot/1`

A load of the exact index used to read the whole sealed file, then open it into a second buffer of the same size, and only then decode it. `pneuma-snapshot/1` seals the body in pieces of one fixed size, so a reader opens a piece, hands it on and lets it go, and the sealed and the opened snapshot are never both held whole ([E54-T04](../../development/epics/epic-54-snapshot-in-pieces/tickets/E54-T04-sealed-pieces.md); the owner's decisions of 2026-12-23 and 2026-12-24). It is the exact index's format alone. The idempotency map and every other derived store keep `pneuma-snapshot/0` (section 9.3).

| Bytes | What they hold |
|---|---|
| 17 | `pneuma-snapshot/1` |
| 1 | 0 |
| n | the role, `exact-index` |
| 1 | 0 |
| 8 | the last seq the index has read, big-endian |
| 19 | a prefix, drawn fresh for this snapshot |
| rest | the pieces, one after another |

The bytes before the prefix are the header, laid out as `pneuma-snapshot/0` lays out its own. The body is cut into pieces of 65,536 bytes and a last piece of 1 to 65,536 bytes; an empty body is one empty piece. So a body has one form: a whole number of pieces ends with a whole last piece, and never with an empty one after it. Each piece is sealed by itself with XChaCha20-Poly1305 (section 1) under the snapshot key, and written as its ciphertext and 16-byte tag, so every piece but the last is 65,552 bytes in the file.

**The chaining is STREAM's**, from Hoang, Reyhanitabar, Rogaway and Vizár, "Online Authenticated-Encryption and its Nonce-Reuse Misuse-Resistance" (CRYPTO 2015): the segments of one message are sealed under one key with nonces that carry the segment's number and a mark on the last one. The nonce's layout is the one the RustCrypto `aead` crate calls `StreamBE32`, taken at XChaCha20's nonce length:

| Bytes of the nonce | What they hold |
|---|---|
| 19 | the snapshot's prefix |
| 4 | the piece's number, from 0, big-endian |
| 1 | 1 for the last piece, 0 for any other |

Nothing in the chaining is this contract's own. Each piece's AAD is the header followed by a context the caller gives, which for the exact index is the binding of section 11.1. A snapshot may hold 2^32 pieces at most, which is 256 TiB; sealing a longer body is `bad-layout`.

What this binds, and what a wrong file gives:

- **Its position.** A piece opens only under its own number, so a piece missing, moved or repeated is `open-failed` at the first number that does not fit.
- **The last piece.** A reader takes a piece as the last when no byte follows it. A file cut off after a whole piece offers as last a piece that was sealed as not the last, so it is `open-failed`; a file cut inside a piece fails that piece's tag.
- **The snapshot.** The prefix is drawn for each snapshot, so another snapshot's piece does not open here, whatever its number, even one of the same body, seq and role.
- **The header and the context.** Another seq in the header, another role's key, or a binding to another open changes every piece's AAD: `open-failed` at the first piece. Asking for another role, or a file with another format id, is `bad-format` before any piece is read.
- **Layout.** A file that ends before its first piece, a last piece shorter than a tag, and an empty last piece after another piece are `bad-layout`.

A reader (`PieceReader`, and `IndexPieces` over the vault's file) holds two sealed pieces at most: the one it opens and the one after it, which tells it whether the first is the last. It gives the opened pieces in order and then nothing. After a refusal it gives nothing more, and every later call is refused. The pieces before a wrong one were given as they were read, so a caller keeps nothing built from them: the exact index decodes into an index it discards whole on any refusal ([recall.md](recall.md), section 2.3a). The reader uses no memory-mapped file and no `unsafe` code.

The prefix is 19 random bytes under a key that also seals `pneuma-snapshot/0` files with 24 random bytes. Two nonces of the two formats meet only if 24 drawn bytes repeat a prefix and its counter, and their AAD differs by the format id besides.

**Vectors.** `spikes/vectors/vault/snapshot.json`, V45-V63. A sealing case gives the role, seq, key and context, the body as a seed and a length (the first bytes of the seeded stream of section 2.2) and the seed the prefix is drawn from; it expects the file's length and SHA-256, its header, prefix and number of pieces, each piece's tag, and for a short body the whole file. A refusal names a sealing case, the edit made to its file, anything asked differently at the open, the SHA-256 of the edited file and the error. `tools/ref/vault.py` (`seal_pieces`, `open_pieces`) and the crate (`tests/vectors.rs`) each build every file and get every code.

Tests: the unit tests of `src/pieces.rs` (a nonce's three parts; bodies of 0, 1, 65,535, 65,536, 65,537, 131,072 and 131,077 bytes; each way a piece can be wrong; another snapshot's piece; an empty last piece after another; a source that gives a few bytes a read, is interrupted or fails; a refusal that stays refused), `reads::an_index_snapshot_is_read_in_pieces_and_a_wrong_piece_gives_none` (section 11.3) and the two vector tests.

## 12. Export

### 12.1 The export

`Vault::export(out, codes)` checks the codes first: every record must be in the fact log, every name non-empty, and every code a coordinate/0 decimal string, `0` or digits with no leading zero, below 2^1024; `bad-code` otherwise, before anything is written. The vault derives no code, so its caller passes each record's codes by name (reading 29). Then CER's `export` writes `out`, which must not exist (`store: S_EXISTS`), with CER's default segment size, and the vault writes `pneuma.json` beside CER's files through the durable seam: canonical JSON, `{"codes", "profile", "rules", "size"}`, where `profile` is `pneuma/0`, `size` the export's size as a decimal string, `codes` one `{"codes": {name: code}, "record"}` per record in record-id order, and `rules` one `{"hash", "record", "seq", "set"}` per rule-set record at or before `size`, in seq order, `seq` a decimal string. `verify_export_dir` reads CER's files and ignores `pneuma.json`, and the blobs are not exported, so their checks stay the vault's. `ExportInfo` returns CER's manifest and the two counts. An export cut short, and one written again, are part 3's (reading 30).

### 12.2 Tests

`tests/reads.rs`, on `MemLog` and `SqliteLog`:

| Test | What it checks |
|---|---|
| `reads::an_export_is_cer_s_with_codes_and_rule_sets_beside_it` | `verify_export_dir` finds nothing; the manifest's size is the head; `pneuma.json` holds the profile, size, the codes as given, `0` and 2^1024 - 1 among them, and the six rule-set records, as canonical JSON, synced last; the empty string, `00`, `01`, `1a`, `-1`, 2^1024 and a longer code, an empty name and an unheld record: `bad-code`, with nothing written; an existing folder: `store: S_EXISTS`. |

## 13. Rotation

Part 3 begins here, written for step F5.1a: key-file rotation of a vault. Its sources are foundation 3.3 (`pneuma-vault`: "Key file", "Recovery", erasure steps 2 and 3, "Seams"), 5.8 ("Fault points", "Custody"), 7.1 (F5.1a) and 7.3 (risk 4); and Ayva `deploy/ubuntu/appdeploy/tests/test_e55_t29_seal_custody.py:78`, `:97` and `:112` for the shape of the custody tests, as foundation 3.3 cites them. No Ayva code is used, and no CER code: a change writes nothing to the log.

### 13.1 The change

`Vault::rotate(recovery)` changes the vault's key file from generation n to n + 1 through `rotate` (section 6.1), with the vault's key store, entropy, durability seam and fault point, and changes no data key. It returns n + 1, and the vault then holds the new key file (`Vault::generation`). Generation n + 1 has a new KEK and a new snapshot key; its witness, id and term keys, its data keys and its recovery public key are n's. The log is neither written nor synced.

The recovery copy is the new KEK sealed to the key file's recovery public key. `RecoverySeal::seal(generation, kek, public, entropy)` gives its bytes, and the change writes them as `keys.recovery.next` through the durable seam, after `keys.next` and before the KEK is put; after KEK n is deleted it renames them over `keys.recovery`, which held generation n's copy. The seal takes the public key only, so a change never reads the recovery secret. The vault's own seal is `X25519Seal`, whose copy, `pneuma-recovery/0`, generation 1's copy at init, and `restore` are section 16's (step F5.5); the caller passes the seal, as before (readings 32 and 61).

At every step each recovery copy in the folder names the generation of a key file still in the folder: `keys.recovery` that of `keys` until the copy's rename, then that of `keys.next` until the file's rename; `keys.recovery.next` that of `keys.next`.

A change syncs six times on a memory store: `keys.next`'s temporary file, then the folder; `keys.recovery.next`'s, then the folder; then the folder after each rename. A file store's `put` adds its own two.

After a change the map's file, sealed under snapshot key n, no longer opens: the next start-up ignores it and rebuilds the map from the first entry (section 9.3), unless the caller seals the map again, as erasure's step 5 does (reading 35).

### 13.2 A crash

A stop after any step of section 6.1, and a crash between two of them, leaves:

- before `KekPut`, a store that holds KEK n alone. The start-up's `resume` leaves `keys.next` and any `keys.recovery.next`, and the vault opens at generation n. The next rotation can overwrite the pair. A rewrite at generation n retires the pair first (section 6.1).
- from `KekPut`, the new KEK put and its recovery copy already written. `resume` deletes KEK n if the store still holds it, renames what is left of the two files into place, and the vault opens at n + 1.

Either way every blob opens under its data key, which both generations hold, and the log is as it was. After an error, a stop or a seal or write that fails, the caller opens the vault again (reading 36).

### 13.3 Tests

`tests/rotation.rs`, each on `MemLog` and `SqliteLog`. After a stop, a `SqliteLog` vault is dropped and opened from its folder, and a `MemLog` one reopened. Each vault holds three captures, two written at generation 1 and one at 2, after a first change.

| Test | What it checks |
|---|---|
| `rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens` | A stop at each `Step` of the change to generation 3: the store and folder hold what section 6.1's table says, and from `KekPut` a capture is refused with `wrong-generation` until the vault is opened again. Opened again, the vault is at 2 before `KekPut` and at 3 from it, with one generation held, a `keys.recovery` that opens to its KEK, and a `keys` that the held KEK opens; the head is unchanged; every blob is live and opens to its words, and every hit is verified; `verify_log`, and on `SqliteLog` `verify_store`, report nothing; the map is rebuilt. Then a capture, and a change that runs to its end, leaving `keys`, `keys.recovery` and one generation; and the same after another restart. |
| `rotation::at_most_two_generations_during_a_change_and_the_previous_one_opens_its_file` | One change watched after each step: the generations held, the key files and the recovery copies are section 6.1's table, never more than two of each; six syncs in order, none of them the log's; a new KEK, under which `keys` opens and under the old one does not; a new snapshot key and every other key kept; a capture after it adds its data keys at generation 3; after `seal_map` and a restart the map holds that capture's keys. Stopped at each step: KEK 2 opens `keys` with every data key before `OldDeleted`, no held key opens it from `OldDeleted` until `Renamed`, and a third generation is refused while two are held. |
| `rotation::a_rotation_its_recovery_seal_refuses_leaves_the_vault_at_its_generation` | A seal that fails: the vault stays at generation 2 with one KEK held and writes on; the next change overwrites `keys.next` and runs to its end. |

## 14. Checkpoints and the anchor file

Part 3's step F5.3: a checkpoint written through the vault, the anchor file the person keeps off the machine, its check against the log, and retries of anchor files and exports that succeed only on identical bytes. Only the anchor file detects a rebuilt store (design 5, "Checks and limits"): a log rebuilt from its first entry with its own key signs its own checkpoints, so every check inside the vault passes.

### 14.1 The checkpoint

`Vault::checkpoint(signer)` writes CER's checkpoint over every entry so far through a `&dyn Signer`, which must hold the store key: another key is `store: S_STORE_KEY`, before the clock is read, with nothing written. The checkpoint is a batch of its own: the batch clock opens it past the last batch's `received_at` (section 8.3), CER writes its object and witness at one `received_at`, the vault reads the two lines, and the log is synced before `CheckpointInfo` is returned. The fault points `Committed` and `Synced` stop it as they stop an event batch (section 8.6); the checkpoint is then in the log, and the next open checks against it (section 11.1).

### 14.2 The anchor file `pneuma-anchor/2`

`AnchorFile::of(log)` is the log's newest checkpoint, every erasure tombstone it covers, and every withdrawal and restore by the person it covers: `no-checkpoint` when it has none, and `store: S_IO` when its object or a witness line by the store key is not held, or a line it covers does not parse. Since E08-T99 the file is `pneuma-anchor/2` (reading 81): canonical JSON of ten members, each a string but `tombstones` and `acts`, with no final line feed. `pneuma-anchor/1`, E08-T07's format (reading 72), is the same file without `acts`; `pneuma-anchor/0`, F5.3's format, is the same file without `tombstones` or `acts`. The vault writes only `pneuma-anchor/2` and reads all three.

| Member | What it holds |
|---|---|
| `acts` | A list, in rising seq order, of every entry from 1 to `size` whose object is a record of kind `act` by a person whose `act` is `withdraw` or `restore`, each in a listed tombstone's layout (below); `pneuma-anchor/2` only |
| `checkpoint` | The checkpoint object's canonical text, as CER stores it |
| `head` | The entry hash of the entry at `size` |
| `log_id` | The log id, the genesis object's id |
| `root` | The tree hash over entries 1 to `size`, `sha256:` and hex |
| `signature` | The witness attestation line that signs the checkpoint, as CER stores it |
| `size` | The entries the checkpoint covers, a decimal from 1 to 2^53 - 1 |
| `store_key` | The genesis's store key, `ed25519:` and its base64url |
| `tombstones` | A list, in rising seq order, of every entry from 1 to `size` whose object names the schema `pneuma/erasure@1`, each an object of five string members and a list (below); `pneuma-anchor/2` and `/1` only |
| `v` | `pneuma-anchor/2`; `pneuma-anchor/1` for a file without `acts`; `pneuma-anchor/0` for a file without `tombstones` or `acts` |

Each listed tombstone, and each listed act:

| Member | What it holds |
|---|---|
| `entry` | The entry's canonical text, whose RFC 9162 leaf hash the proof starts from |
| `id` | The tombstone's id, the entry's `ref`, `sha256:` and hex |
| `object` | The tombstone's object, as CER stores it |
| `proof` | The inclusion proof of the entry's leaf, index seq - 1, in the tree of `size` entries: at most 64 hashes, each `sha256:` and hex (CER's `prove::inclusion`) |
| `seq` | The entry's seq, a decimal from 1 to `size` |

`AnchorFile::parse` refuses with `bad-format` what is not JSON or has a `v` other than the three, and with `bad-layout` what is not canonical, has other members than its format's, a member that is not a string (but `tombstones` and `acts`), a `log_id`, `head` or `root` that is not a hash, a `store_key` that is not a store key, or a `size` that is not a decimal from 1 to 2^53 - 1 with no leading zero (reading 38); in `pneuma-anchor/2` and `/1`, `tombstones`, and in `/2`, `acts`, that is not a list, a listed line with other members, a member out of its form, or seqs that do not rise or pass `size`.

`AnchorFile::signed_by()` checks the file offline, with nothing but its bytes, and gives the signer or nothing: the line is a witness attestation over the checkpoint object's id under the file's `store_key`, and its signature verifies; the object passes CER's object check, its canonical text is the file's, its actor is the line's signer, and CER reads it as a checkpoint of the file's `log_id`, `size`, `head` and `root` (reading 39); and each listed tombstone holds (reading 73): its `entry` is canonical, an object entry of the file's `log_id` at its `seq` whose `ref` is its `id`; its `object` passes CER's object check under that id, is canonical and is a record the profile accepts of kind `erasure`; and its `proof` takes the entry's leaf hash to the file's `root` (RFC 9162, section 2.1.3.2); and each listed act holds in the same way, its `object` a record the profile accepts of kind `act`, by a person, whose `act` is `withdraw` or `restore` (reading 81). So an edit of any listed tombstone or act fails the check as `signature`, and so does a copy, an act by a service, or a tombstone listed as an act. A file that lists fewer tombstones or acts than its log holds is not seen offline: only the log can show it (reading 73).

### 14.3 The check

`check_anchor_file(log, anchor)`, and `Vault::check_anchor_file`, give `Equal`, `Grown(size)` or `Mismatch`, checking in this order (reading 37):

| Step | Mismatch | Code |
|---|---|---|
| The file's `log_id` is the log's | `LogId` | `log-id` |
| The file's `store_key` is the genesis key, and `signed_by()` is the genesis signer | `Signature` | `signature` |
| The log's newest checkpoint covers at least the file's `size` | `Size` | `size` |
| At equal size, the root of entries 1 to `size` (CER's `prove::inclusion`) is the file's; after growth, CER's `prove::consistency` from the file's size to the newest checkpoint's verifies against the file's root | `Root` | `root` |

A read of the checkpoints that fails, and a proof CER refuses as damage, are `Root`. The verifier reports a mismatch as `anchor-mismatch` naming the code ([verify.md](verify.md), section 1.3).

### 14.4 Writing it, and retries

`Vault::write_anchor_file(path)` writes the newest checkpoint's file to a path the caller names, never inside the vault folder's layout (reading 40): the bytes to `.<name>.tmp` beside it with mode 0600, synced; renamed over `path`; the folder synced. `FaultPoint::anchor_file` stops it after each `AnchorStep`: `Written`, `Renamed` and `Synced`. A retry that finds `path` with identical bytes writes nothing, syncs the folder once, since a stop after the rename may have left it unsynced, and succeeds; other bytes there are `exists`, and the file is kept. A path with no file name is `io`.

### 14.5 Export retries

`Vault::export(out, codes)` to a folder that exists is a retry (reading 42). It checks the codes first, as section 12.1 says, then builds the export in memory with CER's `export_files`: every name in `out` must be one of its files, `pneuma.json` or `.pneuma.json.tmp`; every one of CER's files must be there with identical bytes; and `pneuma.json`, when there, must be identical. A missing `pneuma.json`, which an export cut after CER's files leaves, is written through the durable seam. Anything else is `store: S_EXISTS`, CER's refusal of a path that exists, with nothing written. A retry of an export that matches writes nothing and syncs nothing.

### 14.6 Tests

`tests/anchor_file.rs`, on `MemLog` and `SqliteLog` unless named:

| Test | What it checks |
|---|---|
| `anchor_file::a_checkpoint_goes_through_the_store_key_s_signer_as_a_batch_of_its_own` | Another key: `store: S_STORE_KEY`, nothing written or synced, the batch time unmoved; the store key's: the object and witness after the head at one `received_at` past the last batch's, the write-ahead log synced through them, and the next batch past it; a reopen checks against it. |
| `anchor_file::a_checkpoint_stopped_after_its_commit_leaves_a_vault_that_opens_and_verifies` | Stopped at `Committed` and `Synced`: the vault reopens with the checkpoint, its root holds, CER finds nothing, and its anchor is `Equal`. |
| `anchor_file::the_anchor_file_is_the_newest_checkpoint_with_its_signature_line` | `no-checkpoint` before any, with no file written; after two, the newest's object, witness line, size, head and root; its signer; its bytes canonical with every member a string, read back as written; the temporary file and the folder synced, and no temporary file left. |
| `anchor_file::the_anchor_file_is_checked_after_growth_and_at_equal_size` | `Equal` at equal size, and with entries after it and no newer checkpoint; `Grown` after each of two more checkpoints; the newest `Equal`; the same after a reopen. |
| `anchor_file::a_sqlite_vault_opened_from_its_folder_checks_the_anchor_file_it_wrote` | On `SqliteLog`, the file read back from disk after a fresh open is `Grown`. |
| `anchor_file::a_mismatched_log_id_signature_root_or_size_gives_its_mismatch` | Two vaults of the same calls hold the same log; one grown is behind neither, the other behind it (`size`), and a vault with no checkpoint is behind every anchor; the same genesis with other entries, at equal size and after growth (`root`); another vault's name (`log-id`) and its file renamed to this log (`signature`); ten edits of the file, each `signature` and `signed_by()` none; a signature by another key, and by another signer name, over the same checkpoint (`signature`). |
| `anchor_file::an_edited_entry_the_anchor_file_covers_gives_a_root_mismatch` | Through `Edited`, a covered entry's `received_at` changed: `root` at equal size and after growth, and the check holds again once the edit is gone. |
| `anchor_file::a_fault_at_each_step_of_an_anchor_file_write_leaves_a_vault_that_opens_and_verifies` | A stop after each `AnchorStep`: no file before the rename and the whole file after; the vault reopens and CER finds nothing; the same write again succeeds, writing again from the start or syncing the folder once. |
| `anchor_file::a_crash_at_each_step_of_an_anchor_file_write_leaves_a_sqlite_vault_that_opens_from_its_folder` | On `SqliteLog`, the same with the vault opened afresh from its folder. |
| `anchor_file::retries_of_anchor_files_and_exports_succeed_only_on_identical_bytes` | An anchor written again: nothing written; a newer anchor over it, or a file cut short: `exists`, the file kept; a path with no file name: `io`. An export written again: the same `ExportInfo`, nothing written or synced; `pneuma.json` removed with a temporary file left: written alone; other codes, a segment changed or removed, a stray file, another `pneuma.json`, a file in place of the folder, and a log grown since: `store: S_EXISTS`. |

`tests/vectors.rs` plays each case's script on CER's `MemLog` with `SeedSigner` and `ScriptClock`, and checks A1's, A26's and A44's files byte for byte, A26's listed tombstones and A44's listed acts by seq and id, every verdict and consistency proof, and every refusal's code. `tests/anchor_file.rs`'s `the_anchor_file_is_the_newest_checkpoint_with_its_signature_line` checks the empty lists of a log with no erasure and no act, and `an_anchor_file_s_size_is_a_decimal_from_1_to_2_to_the_53_less_1` a `pneuma-anchor/1` file read and refused with an act list, a `pneuma-anchor/2` file refused without one, and a `pneuma-anchor/0` file read and refused with a tombstone list. [verify.md](verify.md) section 11 checks the export after a checkpoint in a fresh process, and `anchor-mismatch`.

## 15. Erasure

Part 3's step F5.1b: the erasure of one blob record in foundation 3.3's seven steps, the matching copies it lists, the tombstone `pneuma/erasure@1` it appends, and question 26's erased row. Its sources are foundation 3.3 (`pneuma-vault`: "Erasure", "Matching copies", "Recovery", "Seams"), 5.8 ("Fault points", "Idempotency"), 7.1 (F5.1b) and open questions 20 and 26, whose defaults it takes ([decisions.md](../decisions.md), 2026-12-15); design 6 ("Erasure"); and [profile.md](profile.md) for the tombstone's kind. The canary that checks no file keeps the erased text, the remains check and the verifier's `erased` are F5.2's, section 15.8 ([E08-T03](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md)). `src/erasure.rs` holds this section; with the start-up sweep it is the only place the vault removes a file ([scan.md](scan.md), section 12).

### 15.1 The call and its refusals

`Vault::erase(self, record, why, recovery, derived)` takes the vault and gives it back in `Erased { vault, result }`, since step 6 drops the log's writer (reading 47). `why` is an `ErasureReason`: `by`, the person who asks, `human:` and 32 lowercase hex, the tombstone's actor; and `kept`, the record's key built from a client event id, if it has one (reading 46). `recovery` seals the new key-encryption key at step 2, as for a change (section 13.1). `derived` are the stores derived from the log beside the map (reading 50). The result is an `Erasure`: the tombstone, whose `copies` are the matching copies, and CER's receipt of it. `Vault::is_erased(record)` says whether a tombstone names a record.

Before step 1, with nothing changed, the vault refuses:

| Check, in this order | Code |
|---|---|
| The fact log holds a blob record of that id | `unknown-record` |
| No tombstone names it | `already-erased` |
| Each derived store's role is one to 32 of `a`-`z`, `0`-`9` and `-`, not `idem`, `keys`, `store`, `blobs`, `similarity` or `exact-index`, and no other store's | `bad-role` |
| A key to keep names no other record in the map; and when the map names the record by keys, which it does for every key of a live blob, it is one of them | `wrong-key` |
| The profile takes the tombstone, built with the next generation and the last batch's time | `record` |

The last check runs before any content is gone, so a tombstone the profile would refuse, such as one whose actor is not a person, stops nothing half done (reading 55).

### 15.2 Matching copies

`Vault::matching_copies(record)` lists, before step 1 (reading 52):

- its siblings: each turn with the record's `client`, `session`, `turn` and `prompt` (the capture contract's versions of one reply);
- the records a witness event joins to it, either way: the event's subject when its `copy` is the record, and its `copy` when its subject is;
- the versions a fold names with it;
- each record whose keyed witness hash in the map is the record's own, read from the map and never from plaintext.

The record itself and records already erased are not copies. The vault erases none of them: the result returns them, and the caller may erase each in turn (`erase-one`, F5.4). Each stays, and the tombstone names it.

### 15.3 The tombstone

The tombstone is a record of kind `erasure`: subject the record, actor the person, `at` its batch's clock reading, no `prev`, and inline content:

| Member | What it holds |
|---|---|
| `generation` | The key file's generation once the erasure has changed it, a decimal string |
| `remains` | A set of `entry`, `exports` and `object`, always; `attestations` when the log holds one of the record's object, `checkpoints` when a checkpoint covers its entry, `events` when another record names it in its subject, content or profile data; `copies` when it has a matching copy; `idem-key` when a key is kept |
| `removed` | `blob`, `data-key`, `idem-rows`, `index-rows` and `similarity`, always |
| `copies` | The matching copies, a set of record ids, at most 1024 |
| `kept` | The kept key, 64 lowercase hex, or nothing |

`Tombstone::new(record, by, at, generation, found)` builds it from what the erasure found, and `Tombstone::seal` gives its id and canonical bytes, `record` when the profile refuses it (reading 51). `tools/ref/vault.py`'s `tombstone` builds the same from the same inputs; T1-T7 are its vectors, which `tests/vectors.rs` reproduces byte for byte.

### 15.4 The steps

Each step ends with `FaultPoint::erasure(step)`; `ErasureStep::ALL` lists them in order.

| `ErasureStep` | What it does |
|---|---|
| `DataKeyDeleted` | The data key of each blob file in the record's folder is dropped, unless another record's folder holds the same blob id, and the key file is written again at generation n (reading 48). |
| `NextWritten` | A change of generation (section 13.1) starts from that key file: `keys.next` at n + 1, with a new key-encryption key and a new snapshot key, then its recovery copy. The fault point follows the change's `RecoveryWritten`. |
| `KeyChanged` | The change ends: the new key put, key n deleted, the copy and the key file renamed into place. The vault holds generation n + 1. |
| `Removed` | The record's folder under `blobs/` is removed and `blobs/` synced; the map drops the record's witness row and every key row naming it but the kept one, which it holds as an erased row (section 15.5); each derived store drops the record. |
| `Resealed` | The map's file `idem` is sealed under the new snapshot key (section 9.3), and each derived store's snapshot, with its role and seq, as `pneuma-snapshot/0` in the vault folder under its role's name. |
| `LogReopened` | With `store/` holding only CER's names (`foreign-file` otherwise, before anything is dropped), the log's writer is dropped and opened again through the log's own open: on disk `SqliteLog::open`, so SQLite folds `log.db-wal` into `log.db` when the last connection closes (question 20). The writer's epoch goes up by one. |
| `Tombstoned` | The tombstone is appended as a batch of its own, past the last batch's time (section 8.3), read on and synced. |

`Vault::erase_without(…, Some(step))` runs every step but one: the removal seam of foundation 2.5, for the test that leaving out any step fails. Without `KeyChanged`, the change stops after its recovery copy, as a crash there would.

### 15.5 Question 26: the kept key and a re-delivery

The map keeps the kept key as an erased row: a key row that names the erased record, with no witness row. Its file's layout is unchanged (section 9.3). The tombstone names the key, so a map rebuilt from the log keeps the row: reading a tombstone, the start-up drops the record's rows but the kept key and adds that one (reading 57).

A batch every blob record of which is held, the last by an erased row, is `Written::Erased`: the receipts of the batch that wrote the erased record, read back from the log, each with `duplicate: true`, and nothing written (reading 56). A key built from the witness hash is dropped, so a re-delivery keyed by it writes a new record. `Vault::lookup` and `Vault::holder` read the erased row as any other.

### 15.6 A crash, and retries

A stop after any step, or a crash between two, leaves a vault that opens and verifies: every other blob live, every hit verified, CER's checks clean. The caller opens the vault again and erases the record again, which finishes it (reading 53):

- before `KeyChanged`'s put, `resume` leaves or finishes the change as section 13.2 says;
- the data key is gone from step 1, so the blob no longer opens and the start-up's rebuilt map holds no row for it; the kept key is then accepted unless the map names another record by it (reading 54);
- a retry changes generation again when step 3 had already passed, and removes again what is still there;
- a same-hash copy is found again only while the map still holds the record's witness row, that is when the crash came before `KeyChanged`; siblings, witness-joined copies and folds are found from the log every time;
- once the tombstone is appended, a retry is `already-erased`.

### 15.7 Tests

`tests/erasure.rs`, on `MemLog` and `SqliteLog` unless named, over a vault holding a turn whose blob carries an event key and a witness key, its prompt, a checkpoint, a witness event of the turn by its prompt, a sibling, a paste with the turn's witness bytes, a quote whose witness event names the turn as its copy, an unrelated capture whose turn a fold names with the turn, a prompt and a turn whose data names it, and the map sealed. `tests/common/erasure.rs` holds `Halt`, a fault point that stops an erasure after a step once; `Ids`, a derived store that keeps record ids; the vault; and `problems`, what an erasure left that it should have removed.

| Test | What it checks |
|---|---|
| `erasure::an_erasure_removes_the_content_and_lists_the_copies_in_memory`, `…_on_disk` | Every step's fault point in order; the copies are the prompt, the sibling, the paste, the quote and the folded turn; the tombstone's remains, removed, generation, kept key and actor; its receipt at the next seq, with its id, at its `at`; the writer's epoch one higher; no problem: no data key, generation n + 1 with one key-encryption key and no `.next` file, no blob folder, the event key held as an erased row and the witness key and witness row gone, the derived store without the record, `idem` and the derived snapshot opening under the new snapshot key, the tombstone at an epoch past the last entry's; `open_blob` gives `Erased`; every other blob live and verified; CER's checks clean; the same after a restart. |
| `erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_in_memory`, `…_on_disk` | A stop after each `ErasureStep`: the steps up to it seen; the vault, opened again, verifies with every other blob live; erased only after `Tombstoned`. Erasing again finishes it, with the paste listed only before `KeyChanged`, or is `already-erased`; then no problem, and after another restart the event key is held. |
| `erasure::leaving_out_any_erasure_step_fails_in_memory`, `…_on_disk` | `erase_without` each step: the steps seen are the others, and the problems name that step's: a data key, the key file unchanged, a `.next` file, the blob, the map's seal, the writer's epoch, the tombstone. |
| `erasure::a_redelivery_after_erasure_keeps_question_26s_default_in_memory`, `…_on_disk` | A delivery keyed by the event key is `Written::Erased` with the original receipts marked duplicate and the head unchanged, before and after a restart with `idem` removed; one keyed by the witness key writes a new record. |
| `erasure::an_erasure_is_refused_before_its_first_step` | `unknown-record` for an id the log does not hold and for an event; `wrong-key` for the prompt's key and for a key nothing holds; `record` for an agent actor and a short id; `bad-role` for twelve roles and a role twice; nothing changed after any; roles of 32 characters and with a digit and `-` taken; then `already-erased`. On `MemLog`. |
| `erasure::a_kept_key_is_checked_against_the_map_once_the_blob_is_gone` | After a stop at `KeyChanged`, the prompt's key is `wrong-key` and the event key is kept; after a stop at `DataKeyDeleted`, the blob `Missing`, a key nothing holds is `wrong-key` and the witness key, which the map still names, is kept. On `MemLog`. |
| `erasure::each_tombstone_lists_what_names_its_record` | Erased in turn: the paste lists the turn as its copy and nothing found; the prompt a turn's data names lists events; the quote lists the turn and events; the turn then lists neither erased copy, and checkpoints; the turn that named the prompt lists nothing found. On `MemLog`. |
| `erasure::an_attestation_of_the_record_is_listed_as_remaining` | Through `Edited` on `MemLog`, an author attestation of the turn: `attestations` remains. |
| `erasure::a_data_key_another_record_folder_holds_stays` | The turn's blob copied into the paste's folder, and a file named as a record folder under `blobs/`: the data key stays, and the turn's folder is gone. On `MemLog`. |
| `erasure::a_foreign_file_in_the_store_stops_the_erasure_before_the_writer_is_dropped` | `foreign-file` at step 6, the epoch unchanged and no tombstone. On `MemLog`. |
| `erasure::a_record_folder_that_is_not_a_folder_stops_the_erasure_before_its_first_step` | A file in place of the turn's folder: `io` before step 1, no step seen, the generation and the data key unchanged. On `MemLog`. |
| `erasure::a_blob_folder_the_system_will_not_remove_stops_the_erasure_at_step_4` | `blobs/` made read-only: `io` at step 4, after steps 1 to 3, where the system refuses the write. On `MemLog`, Unix only. |

### 15.8 The canary

Step F5.2 checks foundation 5.8's "Erasure canary" and "Matching copies" over one erasure on each log: MVP (e), erasure removes content and the chain verifies, and (k), erasure leaves only listed traces. Its sources are foundation 3.3 (`pneuma-vault`: "Erasure", "Matching copies"), 5.8 ("Erasure canary", "Matching copies"), 7.1 (F5.2) and 8.2 ((e) and (k)). It adds nothing to the crate: the canary is a test.

`tests/common/canary.rs` writes a vault in the test's temporary folder: the person's paste of a canary text, a `paste` turn; then a hook capture of the same text with its prompt, its blob keyed by an event key and a witness key, and a witness event that joins the capture to the paste; a checkpoint; the map sealed; and an export made before any erasure, with a code for the capture. The test erases the capture, keeping its event key, with a derived store, then exports again with the same code, writes a checkpoint and writes an anchor file beside the exports. It searches every file under the temporary folder (the vault's `store/` with `log.db`, `log.db-wal` and `log.db-shm`, `keys`, `keys.recovery`, `blobs/`, `idem`, the derived store's snapshot, the key store's folder, both exports and the anchor file) and every path's name, and the bodies of the key file, the map and the derived snapshot opened under the keys the vault holds after the erasure (reading 68), for:

| Needle | Forms | A hit |
|---|---|---|
| The canary text, and each of its words | raw, lowercase hex | fails |
| The capture's salt, its data key, the data key's wrap and the sealed key inside that wrap | raw, lowercase hex | fails |
| Generation n's key-encryption key | raw, lowercase hex | fails |
| The record id, the content hash and the blob id | the digest's raw bytes, its lowercase hex | lies in a class the tombstone lists, or fails |

Where a hit lies decides its class (reading 67):

| Where | Class |
|---|---|
| CER's files under `store/`, and CER's files of an export made after | Each class of the log's lines that hold the id: the record's own entry `entry`, its object `object`, a checkpoint `checkpoints`, an attestation `attestations`, any other record that names it `events`, and the tombstone, which is always allowed; no class when no line holds it |
| `pneuma.json` of an export made after | `object`: the codes of the record's object |
| An export made before | `exports` |
| The map's body, a key row naming the record | `idem-key` |
| Anything else, and any path's name | none |

`unlisted(hits, remains)` gives every hit of the first three rows' needles, every hit with no class, and every hit in a class `remains` does not list; the canary passes when it gives none.

| Test | What it checks |
|---|---|
| `canary::the_erasure_canary_leaves_only_listed_traces_on_disk`, `…_in_memory` | The tombstone names the paste as its one copy and the event key as kept. With the vault open: no hit of the canary text, a word of it, the salt, the data key, its wrap or generation n's key; the record id's hits in `entry`, `object`, `events`, `exports`, `idem-key` and the tombstone, the content hash's in `object` and `exports`, none of the blob id, each listed; with each of those classes left out of `remains`, the check fails on that class's hits and no other. CER's `verify_log`, and on disk `verify_store`, find nothing. The key store holds generation n + 1's key alone, that key does not open generation n's key file, which only the test kept, the vault's key file and recovery copy are generation n + 1's, and the file the test kept still holds the data key under the key the test kept. On disk, with the vault closed, the same. Opened again, the capture is `Erased`, the paste opens to the canary text and verifies as a hit, the capture does not, and CER's checks find nothing. |
| `canary::the_canary_search_finds_what_it_looks_for` | On both logs, before the erasure, the check fails: the blob's path names the record id and the blob id, the opened key file holds the blob id and the wrap, the opened map holds the record's witness row, and the key store's file holds generation n's key; the canary text, the salt and the data key give no hit. A file planted in the folder holding the canary text, one word of it, the salt in hex or the data key is found. |

The verifier's `erased` over a vault's erasure is [verify.md](verify.md)'s `erasure::a_record_the_vault_erases_is_listed_as_erased_never_as_a_finding`, and recall of the erased record's words is [recall.md](recall.md)'s `erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record` (reading 71).

## 16. Recovery

Part 3's step F5.5: the recovery key, the recovery copy `pneuma-recovery/0` of each generation's KEK, the seal that writes it at init and at every change, and `restore` from the recovery secret alone. Its sources are foundation 3.3 (`pneuma-vault`: "Key file", "Recovery", erasure steps 2 and 3, "Seams"), 4.3 (`x25519-dalek`), 5.8 ("Recovery", "Custody"), 7.1 (F5.5) and open question 7, whose default it takes ([decisions.md](../decisions.md), 2026-12-16); RFC 7748 (X25519) and RFC 5869 (HKDF). `src/recovery.rs` holds this section. The keychain and the screen that shows the secret once wait for the app ([E22-T03](../../development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md), [E25-T03](../../development/epics/epic-25-keys-and-signing/tickets/E25-T03-recovery-screens.md)).

### 16.1 The recovery key

The recovery secret is an X25519 secret of 32 bytes (RFC 7748, section 5), and the recovery public key, which every key file holds (section 4.1), is the secret times the base point, u = 9, the scalar clamped as RFC 7748 says. `RecoverySecret::new(bytes)` takes exactly 32 bytes (`short-key`, `long-key`), `RecoverySecret::draw` draws them from the entropy, and `public()` gives the public key. Its bytes are cleared when it is dropped and never formatted: its `Debug` prints `RecoverySecret(..)`. The vault never holds the secret: `init` takes the public key, and only `restore` and `open_recovery` take the secret (reading 65).

### 16.2 The recovery copy

| Bytes | What |
|---|---|
| 17 | the format id, `pneuma-recovery/0` |
| 1 | zero |
| 8 | the generation, big-endian |
| 32 | the ephemeral public key |
| 24 | the nonce |
| 48 | the KEK sealed under the wrap key, with its tag |

A copy is exactly 130 bytes. The AAD is its first 58 bytes, so the generation and the ephemeral key cannot be changed. The wrap key is HKDF-SHA256 (RFC 5869) of the agreed secret: the salt is the ephemeral public key then the recovery public key, the info the format id, and the length 32, so one block: PRK = HMAC-SHA256(salt, agreed), wrap key = HMAC-SHA256(PRK, `pneuma-recovery/0` and the byte 1). The agreed secret is X25519 of the ephemeral secret and the recovery public key, which is X25519 of the recovery secret and the ephemeral public key; when it is 32 zeros, the other key is of small order and the agreement gives a key anyone can compute: `low-order-key` (readings 58 and 59).

### 16.3 Sealing

`seal_recovery(generation, kek, public, entropy)` draws an ephemeral secret (32), then the nonce (24), agrees the wrap key with `public` (`low-order-key`), and seals the KEK under it. `X25519Seal`, which holds nothing, is the vault's own `RecoverySeal` and calls it: a change, and so an erasure's steps 2 and 3, is given the public key alone (section 13.1).

The copy is written at init and at every change. `create_keys`, and so `Vault::init` when the key store holds no key, draws generation 1's KEK and keys, seals `keys` and, with `X25519Seal`, the KEK's copy, then writes `keys`, then `keys.recovery`, then puts the KEK: a recovery key of small order is refused before any file is written, and an init cut before the put leaves files the next init writes over (section 7.1; reading 60). Each change writes `keys.recovery.next` before its KEK is put and renames it over `keys.recovery` after the previous KEK is deleted (section 13.1). So from init on, `keys.recovery` holds the copy of the key that opens `keys`, or, during a change, of `keys.next`'s (section 13.1).

### 16.4 Opening and restore

`open_recovery(file, secret)` checks, in order: the format id and zero byte (`bad-format`); exactly 130 bytes (`bad-layout`); the ephemeral key's order (`low-order-key`); the tag (`open-failed`). It gives the generation and the KEK.

`restore(dir, secret, into)` puts a KEK into an empty key store (`exists` when it holds any generation), from the vault folder and the secret alone:

1. it reads `keys.recovery.next`, then `keys.recovery`, each that is there;
2. it takes the first that opens under the secret and whose KEK opens a key file of its generation, `keys.next` or `keys` (`wrong-generation` when neither is of it);
3. it puts that generation's KEK into the store and returns `Restored { generation, copy }`.

With no copy, `missing`; when none is taken, the last copy's error, `keys.recovery`'s when it is there. The vault folder is only read. The vault then opens with that store as after any start-up: `resume` finishes a change whose next copy was taken, since its KEK is now the store's newest (section 6.1). So during a change cut at any step, a restore takes the newest generation whose copy and key file are both written (reading 62):

| Cut after | Copy taken | Generation |
|---|---|---|
| `NextWritten` | `keys.recovery` | n |
| `RecoveryWritten`, `KekPut`, `OldDeleted` | `keys.recovery.next` | n + 1 |
| `RecoveryRenamed`, `Renamed` | `keys.recovery` | n + 1 |

The secret reaches only the copies in the folder: each change replaces the previous copy (reading 34), and the key file it opens holds no erased record's data key (section 15.4), so a restore opens every record not erased and none that is (reading 64).

### 16.5 Vectors

`snapshot.json`: `{role, seq, key, context, body: {seed, length}, prefix_seed}` to `{pieces, length, sha256, header, prefix, tags}` and, for a short body, `file`; `{of, edit, open, sha256}` to an error, where `edit` is one of `{pieces}` (the named case's pieces in this order), `{cut}` (its first bytes), `{flip}` (one bit of the byte at this place), `{piece, prefix}` (that piece from the same body sealed under this prefix), `{empty_last}` (section 11.4) or nothing, and `open` holds a `role`, `context` or `key` asked in place of the named case's. `recovery.json`: R1-R3 seal a KEK from a seed to the public key of a secret, R2's being RFC 7748 section 6.1's, whose published public key it gives, and R3 at the largest generation; each gives the ephemeral secret and public key, the agreed secret, the wrap key, the nonce and the file, and opens back. R4-R15 are the refusals: another secret, an altered generation, ephemeral key or sealed byte (`open-failed`); another format id (`bad-format`); a copy a byte short or long, or the format id alone (`bad-layout`); an ephemeral key of small order, and a seal to a public key of small order (`low-order-key`); secrets of 31 and 33 bytes (`short-key`, `long-key`).

### 16.6 Tests

`tests/recovery.rs`, on `SqliteLog`, since a restored vault opens from its folder; `tests/vectors.rs` reproduces R1-R15.

| Test | What it checks |
|---|---|
| `recovery::init_writes_generation_1s_copy` | After init, `keys.recovery` alone, which the secret opens to generation 1 and the held KEK; the tests' public key is their secret's. |
| `recovery::a_restore_from_the_secret_alone_opens_every_surviving_blob_and_neither_erased_one` | Three captures, the blob files of two of their records kept aside, and two erasures, each changing generation, to 3. With the key store removed, `restore` into an empty file store gives generation 3 from `keys.recovery` and writes nothing in the vault folder. The vault opened with that store: the four other blobs live, opening to their words and verified, and `verify_store` clean; both erased records `Erased`; the restored key file holds neither erased blob id, and none of its data keys opens either blob kept aside. It writes on and changes generation again. |
| `recovery::a_restored_vault_signs_its_checkpoints_with_the_sealed_store_key` | Reading 80: two captures and an erasure, the key store removed, `restore` into an empty file store; the key file opened with it seals the tests' store key seed; the vault opened with it gives `store_signer`, whose public key is the store key's, and signs a checkpoint, and again after a rotation; the store verifies. |
| `recovery::a_rotation_runs_with_the_secret_absent` | A change and an erasure with `X25519Seal`, which holds nothing, and no secret made: each copy opens later under the secret to the held KEK, and a restore into a memory store puts it. |
| `recovery::a_restore_at_each_step_of_a_change_opens_the_vault` | A change from generation 2 cut after each `Step`, the key store lost: `restore` takes the copy and generation of section 16.4's table, and the vault opens there with every blob live and verified. |
| `recovery::a_restore_is_refused_and_changes_nothing` | A store holding a key: `exists`, the store unchanged. Another secret: `open-failed`. A copy beside another vault's key file: `open-failed`; with no key file: `wrong-generation`; with no copy: `missing`. Nothing put, and the folder unchanged. |
| `recovery::a_recovery_key_of_low_order_is_refused_at_init_before_any_file` | An all-zero public key: `low-order-key`, no key put, no `keys` and no `keys.recovery`; the folder then takes a vault with a recovery key. |
| `vectors::recovery_copies_reproduce_from_their_seed`, `vectors::recovery_refusals_give_their_codes`, `vectors::create_keys_writes_generation_1s_copy` | R1-R3 byte for byte through `seal_recovery` and `X25519Seal`, each part where the layout puts it, opened back; R4-R15's codes; `create_keys` writes a copy the secret opens to generation 1. |

The tests of sections 6.2, 13.3 and 15.7 seal with `X25519Seal` and open each copy with the tests' secret, so every copy they check, at every step of a change and an erasure, is a `pneuma-recovery/0` copy of the right KEK.

## 17. Erasure across a restore

E08-T07: a backup made before an erasure, restored, must not bring the erased content back unseen. Design 6 ("Erasure") keeps exports and backups made before an erasure outside the vault, and section 16 restores a vault folder from the recovery secret alone, so the restored log may lack a tombstone that the anchor file, kept off the machine, lists. A vault opened with that file re-applies each such erasure before it reads anything else. Its sources are design 6, foundation 3.3 (`pneuma-vault`: "Erasure", "Anchor file", "Recovery"), and the ticket ([E08-T07](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T07-erasure-survives-restore.md)). `src/reapply.rs` holds this section.

### 17.1 The open

`Vault::open_with_anchor_file(dir, seams, clock, rules, anchor, recovery, derived)` opens the vault as `Vault::open` does (section 7.2), with the newest anchor file the person kept, the recovery seal a change writes under (`X25519Seal`), and each derived store the caller keeps: `bad-role` for a derived store's role, before anything is opened (section 15.1). The start-up finishes a change cut short and opens the key file, as always; then it compares the log with the file and re-applies each erasure the log lacks (sections 17.2 and 17.3); only then does it read the log into memory, sweep and write the rule sets. `Vault::restore_check()` gives what it found (section 17.4). `Vault::open`, `Vault::reopen` and `Vault::init` compare nothing, and give `Unchecked(NoAnchor)`.

### 17.2 The comparison

It reads the log's lines and objects alone: no blob, no map file, no open-time check and no fact log (reading 78). In this order:

| Step | Found | `RestoreCheck` |
|---|---|---|
| `check_anchor_file` gives `log-id` or `signature`: another log's file, or one whose signature, checkpoint, a listed tombstone or a listed act does not hold | Nothing in the file is used | `Unchecked(Foreign(mismatch))` |
| The file is `pneuma-anchor/0` | It lists no tombstones | `Unchecked(Unlisted(verdict))` |
| The log's head ends before the file's `size`, or the log holds no object of a listed tombstone's or act's id | The log is behind (reading 74): each erasure it lacks is re-applied, then each act it lacks written again (section 17.3) | `Behind { verdict, reapplied, acts }`, the verdict read after |
| The verdict holds, and the log's last tombstone lies past the file's `size` | The file is older than the log's last erasure, so it cannot show that one undone | `Unchecked(Older { verdict, erasure })` |
| Otherwise | | `Checked(verdict)` |

A listed tombstone is re-applied when the log lacks it, and the log holds its record, the tombstone's subject, as a blob record that no tombstone in the log names, nor one re-applied before it; one whose record the restored log never held has nothing to remove and is not written (reading 75). A listed act is written again when the log lacks it, and the log holds its record, the act's subject, and no tombstone in the log, nor one re-applied, names that record: an act on a record the restored log never held, or on one erased, changes nothing (reading 81).

### 17.3 Re-applying an erasure

From the tombstone alone, in the anchored log's seq order, each as an erasure (section 15.4), with each step's fault point (reading 76):

1. the data key of each blob file in the record's folder is dropped from the key file;
2. and 3. the key file changes generation under the recovery seal;
4. the blob folder, the record's idempotency rows and its entries in each derived store given are removed;
5. the map and each derived store given are sealed again under the new snapshot key;
6. the log's writer is dropped and opened again;
7. one batch, opened past the last batch's `received_at`: the tombstone, sealed again from the record its object holds, which must give the listed id (`record` otherwise), so its bytes are the anchored ones; then its `erasure-reapplied` event. The log is synced, with a batch's fault points `Committed` and `Synced` after its commit and sync, and the erasure's `Tombstoned` after both.

The event is a record of the kind `erasure-reapplied` ([profile.md](profile.md), section 2.1; reading 77):

| Field | Value |
|---|---|
| `subject` | `record`, the tombstone's id |
| `actor` | `service:pneuma-ingester` |
| `at` | The batch's time, as a tombstone's |
| `prev` | None |
| `content.inline` | `seq`, the tombstone's seq in the anchored log, and `size`, the file's, as decimal strings |

After the erasures, the acts the log lacks are written again (reading 81): one batch, opened past the last batch's `received_at`, of each act sealed again from the record its object holds, which must give the listed id (`record` otherwise), so its bytes are the anchored ones, in the anchored log's seq order; then the log is synced, with a batch's fault points `Committed` and `Synced`. No event is written with them: an act is the person's own, and its bytes say so. A file that lists no acts writes none.

The map in memory is empty while this runs, since the log is not yet read: step 4 finds no row of the record in it, step 5 seals it empty at seq 0, and the read that follows rebuilds every row from the log, the kept key's erased row from the tombstone, as after any erasure's restart (section 9.3). So a re-application passes the erasure no kept key. A derived snapshot in the restored folder that the caller does not give keeps its sealing under the old snapshot key, which no longer opens; its owner rebuilds it from the log, as after any loss of its file.

### 17.4 What it says

`RestoreCheck` is `Checked(AnchorVerdict)`, `Behind { verdict, reapplied, acts }` or `Unchecked(Unchecked)`, and `checked()` is false only for the last. `acts` is `ActsAgain::Written(ids)`, the acts written again, in order, or `ActsAgain::Unlisted` for a `pneuma-anchor/1` file, which lists no acts: a withdrawal or restore the person made after the backup cannot be restored from it, and the person makes it again (reading 81). `Unchecked` is `NoAnchor`, `Foreign(AnchorMismatch)`, `Unlisted(AnchorVerdict)` or `Older { verdict, erasure }` (reading 79). Each `Reapplied` names the tombstone, the record it erases, the tombstone's seq in the anchored log (`anchored`) and in this one (`seq`), and the event's id.

Re-applying an erasure does not make the file hold: the restored log is not the anchored one, so the verdict after is a mismatch, `size` while the log's newest checkpoint is older than the file's and `root` after; that mismatch is the notice that the log was rolled back, and it stays. A later start-up with the same file finds the log behind again while its head is before the file's `size`, re-applying nothing, and after that `Checked` with the same mismatch.

### 17.5 A crash

A stop at any step makes `open_with_anchor_file` give the error and no vault, so nothing is read. Opened again with the file, the log still lacks the tombstone and the erasure is re-applied from step 1: the data key and the folder are gone already, and the key file changes generation once more. A stop after the batch's commit leaves the tombstone and its event in the log, and nothing is re-applied again. A stop in the acts' batch leaves them all or none: opened again with the file, those the log lacks are written again. Opened with no file after a stop before step 7, the record is not erased, but its data key went at step 1, so its blob is `Missing` and never read.

### 17.6 Tests

`tests/restore.rs`, on `SqliteLog`, since a backup copies the vault folder, which a log in memory is not in (as in section 16.6). Each backup is a copy of the vault folder made with the vault closed and kept outside the folder the canary searches; each restore replaces the folder with it and puts the key back from the recovery secret into an empty key store (section 16.4).

| Test | What it checks |
|---|---|
| `restore::the_anchor_file_lists_each_erasure_tombstone_by_seq_and_id` | After the canary's erasure (section 15.8) and a checkpoint, the file lists one tombstone, its id the receipt's, its record the capture and its seq covered; a file from before lists none; an edit of a listed tombstone's seq, proof, object or entry fails `signed_by()`, and a list left empty does not. |
| `restore::an_erasure_undone_by_a_restore_is_reapplied_before_any_read` | Restored with no file, the capture is live, and the search finds its data key's wrap and the backup's key-encryption key. Restored and opened with the file: every erasure step once, in order; one tombstone, byte for byte the listed one, and one `erasure-reapplied` event naming it, in the first batch past the backup's head, with `seq` and `size`; `Behind` with a `size` mismatch and that one erasure; the write-ahead log synced with the event before the vault was given back; the capture `Erased`, its kept key held, the paste live and verified, the derived store dropped and sealed again; no file under the test's folder holds the canary text, a word of it, the salt, the data key, its wrap or the backup's key-encryption key, and every hit of the record id lies in a class the tombstone lists; one generation in the key store, and `verify_store` clean. Closed and opened again with the file: the search still clean, `Checked` with the `size` mismatch, nothing re-applied. |
| `restore::a_restore_opened_without_an_anchor_file_reads_and_says_it_cannot_be_checked` | Opened with no file: `Unchecked(NoAnchor)`, `checked()` false, the capture live, opening to the canary and verified, no tombstone. Opened with a file from before the erasure, which the restored log holds: `Checked`, the capture live. |
| `restore::an_anchor_file_older_than_the_last_erasure_or_of_the_first_format_says_unchecked` | The vault that erased, opened with the file from before: `Older`, its verdict holding, naming the tombstone's seq; with the newest file: `Checked`; with the newest as `pneuma-anchor/0`: `Unlisted` with its verdict, and on the restored backup `Unlisted` with a `size` mismatch and the capture live; no erasure step run. |
| `restore::a_foreign_or_edited_anchor_file_is_not_used` | Another vault's file: `Foreign(LogId)`; this vault's file with its tombstone's object edited: `Foreign(Signature)`, the capture live and no step run; a derived store named `keys`: `bad-role`. |
| `restore::a_reapplication_stopped_at_each_step_finishes_when_opened_again_with_the_anchor_file` | A stop after each `ErasureStep`: no vault; opened again with the file, one tombstone and one event in the log, the capture `Erased`, the canary search clean and `verify_store` clean; after a stop at `Tombstoned`, nothing re-applied and `Checked` with the `size` mismatch. |
| `restore::a_restored_log_holding_every_listed_tombstone_is_behind_only_while_it_ends_before_the_file_s_size` | A backup made after an erasure, the file checkpointed at its head: opened with that file, `Checked` with a `size` mismatch and no step run; with a later file, after another capture, `Behind` with nothing re-applied and no event, the other record live. |
| `restore::only_erasures_whose_record_the_restored_log_holds_are_reapplied_in_seq_order` | Three erasures after a backup of two captures, one of a record of a third capture the backup lacks: the file lists all three; the restored vault re-applies the other two in the anchored order, two generations on, with two events, and the third is not written. |
| `restore::a_restore_writes_again_each_withdrawal_and_restore_the_anchor_file_lists` | After a backup, the person withdraws the paste, withdraws and restores the prompt, and withdraws the capture, which is then erased: the `pneuma-anchor/2` file lists the four acts by id, in seq order, and reads back as itself. Restored and opened with it: the erasure re-applied, then the first three acts written again byte for byte, in order, in one batch after the event, and `Behind` with `ActsAgain::Written` naming them; the capture's withdrawal is not written, as its record is erased; `verify_store` clean. Opened again with the file: nothing more written. Restored again and opened with the file as `pneuma-anchor/1`: the erasure re-applied, `ActsAgain::Unlisted`, and no act written (reading 81). |
| `anchor_file::*`, `canary::*` | As sections 14.6 and 15.8, on both logs, with the anchor file listing the tombstones. |

[synth.md](synth.md)'s `restore-after-erase` scenario plays the same through the runner (section 6.4).

### 17.7 Interruption checks for E44-T02

The synthetic checks stop after each named rotation, capture, erasure and anchored erasure step. They also refuse each of the eight sync calls in a file-backed rotation and each of the eight calls in a two-blob SQLite capture. The file-backed rotation includes the temporary KEK file and the key store directory. At a directory sync refusal after a rename, the new name is already visible to the process. The named `OldDeleted` cut follows removal of the previous KEK from the file key store.

The two recovery opens compare log lines, checkpoint anchors, readable records and store findings. Ordinary opening reports `missing` when both key files are absent, `wrong-generation` when the registered newest key has no matching file, `bad-format` for an unknown header, `bad-layout` for a truncated next file, and `open-failed` when the matching file fails authentication. The anchored cases check the erased record, surviving records, unique tombstone and replay event, and stable replay of withdrawal and restore acts.

The [E44-T02 result](../../development/epics/epic-44-replay-and-admission/tickets/E44-T02-recovery-cuts.md#result) preserves the original failures and the remedy. The two staging tests refuse each retirement and active rewrite sync during a capture or erasure. They then retry, restore from the secret and reopen. The sweep test refuses each key-file sync and the sync after orphan folder removal. It also refuses the directory sync again on retry after a key-file rename, with the orphan still there.

These tests use errors returned from the vault's seams, followed by controlled writer closure. The observed filesystem state is the state visible to the process. Power-loss ordering on internal and external Apple storage, drive cache behaviour across files, and Windows directory and WAL durability remain platform measurements for E45-T02 and E32-T01. On Windows the restore test scans the closed vault because the store's live writer lease holds a mandatory byte-range lock.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

| Case | Input | Expected |
|---|---|---|
| V1 | RFC 8439 section 2.8.2 | Its ciphertext and tag |
| V2 | draft-irtf-cfrg-xchacha-03 appendix A.3.1 | Its ciphertext and tag |
| V3 | V2 with its tag altered | `open-failed` |
| V4 | V2 with its AAD altered | `open-failed` |
| V5 | V2's key cut to 31 bytes | `short-key` |
| V6 | V2's key with a 33rd byte | `long-key` |
| V7 | A turn: witness bytes, one idempotency key, redacted bytes | Its salt, witness hash, plaintext, content hash, blob id, data key and file |
| V8 | Two idempotency keys and no bytes | As V7 |
| V9 | No idempotency keys, redacted bytes unlike the witness | As V7 |
| V10 | V7's file opened as another record's | `open-failed` |
| V11 | V7's file under another data key | `open-failed` |
| V12 | V7's file with the format id `pneuma-blob/1` | `bad-format` |
| V13 | V7's file cut to 69 bytes | `bad-layout` |
| V14 | V7's file opened under another blob id | `wrong-blob` |
| V15 | A plaintext whose count names two keys and holds one | `bad-layout` |
| V16 | A plaintext of 67 bytes | `bad-layout` |
| V17 | A data key of 31 bytes | `short-key` |
| V18 | V7's file with its last byte altered | `open-failed` |
| V19 | V7's first 13 bytes | `bad-format` |
| V20 | A witness key of 31 bytes | `short-key` |
| V21 | A new key file, no data keys | Its KEK, keys, body and file at generation 1 |
| V22 | A new key file with three data keys given out of order | As V21, data keys by blob id |
| V23 | V22's next generation, one data key dropped | Its new KEK and snapshot key, the rest kept, at generation 2 |
| V24 | V22 under another KEK | `open-failed` |
| V25 | V23 read as generation 1 | `wrong-generation` |
| V26 | V22 with the format id `pneuma-keys/9` | `bad-format` |
| V27 | V22 cut to 45 bytes | `bad-layout` |
| V28 | V21 cut to 385 bytes | `bad-layout` |
| V29 | A body with two data keys out of order | `bad-layout` |
| V30 | A body with one blob id twice | `bad-layout` |
| V31 | A body whose two data wraps' blob ids are exchanged | `open-failed` |
| V32 | A body with a trailing byte | `bad-layout` |
| V33 | A body whose count is one short | `bad-layout` |
| V34 | A KEK of 31 bytes | `short-key` |
| V35 | A KEK of 33 bytes | `long-key` |
| V36 | V22 with its first sealed byte altered | `open-failed` |
| V37 | A body with a named wrap altered | `open-failed` |
| V38 | V22's body sealed as generation 2 | `open-failed` |
| V39 | V7's file cut to 70 bytes, the least a blob file holds | `open-failed`, since its tag no longer matches |
| V40 | A new `pneuma-keys/1` file sealing the store key's seed, no data keys | Its KEK, keys, store seed, body and file at generation 1 |
| V41 | The next generation of a `/1` file holding three data keys, one dropped | Its new KEK and snapshot key, the store seed and the rest kept, at generation 2 |
| V42 | V40's file cut one byte below the least `/1` body | `bad-layout` |
| V43 | V40's body with the store seed's wrap altered, sealed again | `open-failed` |
| V44 | V40's `/1` body sealed under the format id `pneuma-keys/0` | `bad-layout` |
| V45 | A body of 131,077 seeded bytes sealed in pieces at seq 7 | Three pieces, the file's length and hash, its header, prefix and three tags |
| V46 | An empty body at seq 1 | One empty piece: the header, the prefix and a tag |
| V47 | A body of exactly 65,536 bytes at seq 2 | One whole piece, sealed as the last |
| V48 | A body of 5 bytes at seq 3 | One piece, the whole file |
| V49 | V45 without its first piece | `open-failed` |
| V50 | V45 without its middle piece | `open-failed` |
| V51 | V45 with its first two pieces swapped | `open-failed` |
| V52 | V45 with its middle piece twice | `open-failed` |
| V53 | V45 cut off after its second piece | `open-failed` |
| V54 | V45 one byte short | `open-failed` |
| V55 | V45 with the middle piece of the same body sealed under another prefix | `open-failed` |
| V56 | V45 opened with another context | `open-failed` |
| V57 | V45 with a bit of the header's seq changed | `open-failed` |
| V58 | V45 opened as the role `idem` | `bad-format` |
| V59 | V45 with the format id `pneuma-snapshot/0` | `bad-format` |
| V60 | V45's header and prefix alone | `bad-layout` |
| V61 | V45 with its last piece cut to 3 bytes | `bad-layout` |
| V62 | V47's body as a whole piece that is not the last, then an empty last piece | `bad-layout` |
| V63 | V45 opened under another key | `open-failed` |
| A1 | A log of two notes and a checkpoint, from a seed and a script of clock readings | Its anchor file's bytes, log id, store key, size, head, root and signer |
| A2 | A log of two notes and no checkpoint | `no-checkpoint` |
| A3 | A1's anchor against A1's log | `equal`, size 4 |
| A4 | A1's anchor against its log with a note after the checkpoint | `equal`, size 4 |
| A5 | A1's anchor against its log grown by two more checkpoints | `grown`, size 11, and the consistency proof |
| A6 | The anchor of the second checkpoint against the same log | `grown`, size 11, and the consistency proof |
| A7 | The anchor of another log name | `log-id` |
| A8 | A1's anchor with the first character of its signature changed | `signature` |
| A9 | A1's anchor signed again by another key, under the log's signer name | `signature` |
| A10 | A1's anchor with a size the checkpoint does not name | `signature` |
| A11 | A1's anchor with a root the checkpoint does not name | `signature` |
| A12 | A5's newest anchor against A1's log | `size` |
| A13 | A1's anchor against A2's log | `size` |
| A14 | A1's anchor against the same genesis with another second note | `root` |
| A15 | A14's anchor against A5's log | `root` |
| A16 | A1's file without its last byte | `bad-format` |
| A17 | `v` another format | `bad-format` |
| A18 | A space after a comma | `bad-layout` |
| A19 | A ninth member | `bad-layout` |
| A20 | `size` with a leading zero | `bad-layout` |
| A21 | `size` zero | `bad-layout` |
| A22 | `size` 2^53 | `bad-layout` |
| A23 | `head` in capitals | `bad-layout` |
| A24 | `store_key` with a character added | `bad-layout` |
| A25 | A1's anchor as `pneuma-anchor/0`, against A1's log | `equal`, size 4 |
| A26 | A log of notes, two erasure tombstones and a checkpoint after each | Its anchor file's bytes and signer, and the tombstones at seqs 5 and 10 |
| A27 | A26's anchor against its log | `equal` |
| A28 | The anchor of A26's first checkpoint, listing one tombstone, against A26's log | `grown` |
| A29 | A26's anchor with a tombstone's object edited | `signature` |
| A30 | A26's anchor with a hash of a tombstone's proof replaced | `signature` |
| A31 | A26's anchor with a tombstone's seq not its entry's | `signature` |
| A32 | A26's anchor with a tombstone's proof one hash short | `signature` |
| A33 | A26's anchor listing a note's entry, with its own valid proof | `signature` |
| A34 | `tombstones` a string | `bad-layout` |
| A35 | A listed tombstone with a sixth member | `bad-layout` |
| A36 | The tombstones out of seq order | `bad-layout` |
| A37 | A listed tombstone past `size` | `bad-layout` |
| A38 | A listed tombstone's seq with a leading zero | `bad-layout` |
| A39 | A listed tombstone's proof holding a short hash | `bad-layout` |
| A40 | A listed tombstone's id in capitals | `bad-layout` |
| A41 | A26's anchor with the first tombstone's object replaced by the second's, a canonical tombstone under another id | `signature` |
| A42 | A listed tombstone twice | `bad-layout` |
| A43 | A44's anchor as `pneuma-anchor/1`, against A44's log | `equal` |
| A44 | A log of notes, a withdrawal, a copy and a restore by the person, an erasure tombstone and a checkpoint | Its anchor file's bytes and signer, and the withdrawal and restore at seqs 5 and 7, not the copy |
| A45 | A44's anchor against its log | `equal` |
| A46 | A44's anchor with an act's object edited | `signature` |
| A47 | A44's anchor with a hash of an act's proof replaced | `signature` |
| A48 | A44's anchor listing the copy as an act, with its own valid proof | `signature` |
| A49 | A44's anchor listing the tombstone as an act, with its own valid proof | `signature` |
| A50 | `acts` a string | `bad-layout` |
| A51 | The acts out of seq order | `bad-layout` |
| A52 | A listed act with a sixth member | `bad-layout` |
| A53 | A44's file with `v` `pneuma-anchor/1`, keeping `acts` | `bad-layout` |
| T1 | A tombstone of an erasure that found nothing, at generation 2 | `remains` `entry`, `exports` and `object`; its canonical bytes and id |
| T2 | Attestations, checkpoints and events found, three copies out of order with one twice, and a kept key | Every class remains; the copies once each in byte order; the key in `kept` |
| T3 | Events found and two copies | `copies` and `events` remain beside the three |
| T4 | A checkpoint found and a kept key, no copy | `checkpoints` and `idem-key` remain beside the three |
| T5 | An agent as the actor | `record` |
| T6 | A person's id one digit short | `record` |
| T7 | 1025 copies | `record` |
| R1 | A KEK at generation 1 sealed from a seed to the tests' recovery public key | Its recovery public key, ephemeral secret and public key, agreed secret, wrap key, nonce and file |
| R2 | A KEK at generation 7 sealed to RFC 7748 section 6.1's Alice | As R1, with Alice's published public key |
| R3 | A KEK at generation 2^64 - 1 | As R1 |
| R4 | R1's copy under another secret | `open-failed` |
| R5 | R1's copy with the format id `pneuma-recovery/9` | `bad-format` |
| R6 | R1's copy a byte short | `bad-layout` |
| R7 | R1's copy with a trailing byte | `bad-layout` |
| R8 | R1's copy with its generation altered | `open-failed` |
| R9 | R1's copy with u = 1 as its ephemeral key | `low-order-key` |
| R10 | R1's copy with its ephemeral key altered | `open-failed` |
| R11 | R1's copy with its first sealed byte altered | `open-failed` |
| R12 | A secret of 31 bytes | `short-key` |
| R13 | R1's format id and zero byte alone | `bad-layout` |
| R14 | A KEK sealed to u = 1 | `low-order-key` |
| R15 | A secret of 33 bytes | `long-key` |

## Claims

| Claim (foundation 3.3 and 5.8) | Recomputed | Verdict |
|---|---|---|
| The AEAD vectors of RFC 8439 section 2.8.2 and the XChaCha draft's appendix A.3 pass | V1 and V2 in Python and Rust | Confirmed |
| Blob and key-file vectors round-trip | V7-V9 and V21-V23 are sealed in Python, reproduced byte for byte in Rust from the same seed, and opened in both | Confirmed |
| Keys shorter than 32 bytes are refused | V5, V17, V20 and V34; `custody::short_keys_are_refused` | Confirmed |
| At most two key generations exist at any point of a change, and the previous one opens its file until the change ends | Section 6.2's tests, at every step | Confirmed |
| No key sits under a backup path | `custody::no_key_under_a_backup_path` | Confirmed |
| `content.hash` is the SHA-256 of a plaintext that starts with a random salt | V7-V9's content hashes; the salt is the plaintext's first 32 bytes | Confirmed |
| Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on `MemLog` and `SqliteLog` (F4.2a) | Sections 7.4 and 8.7, each on both logs | Confirmed |
| The counting seam shows `sync_durable` before every receipt | `writes::sync_durable_runs_after_every_commit_and_before_any_receipt`, which reads the head from a fresh reader at each sync of the write-ahead log | Confirmed on `SqliteLog`; a log in memory has no file to sync (reading 13) |
| A capture batch flushes the vault's own files once per batch, not once per record, and no receipt goes out before its bytes are durable (E09-T05) | `writes::a_capture_hands_each_blob_and_folder_to_the_drive_once_and_flushes_twice` and `writes::no_receipt_before_the_batch_s_blobs_folders_and_keys_are_flushed`, each on both logs; `custody::write_out_is_fsync_without_the_full_flush` | Confirmed: two full flushes of the vault's files per capture batch, whatever its blobs, before the commit |
| Retries succeed only on identical bytes | `writes::retries_succeed_only_on_identical_bytes` and the retries after every fault point | Confirmed for blobs; exports and anchor files are part 3's |
| Retries of anchor files and exports succeed only on identical bytes (F5.3) | `anchor_file::retries_of_anchor_files_and_exports_succeed_only_on_identical_bytes` and the retries after each `AnchorStep` | Confirmed |
| The anchor file is checked after growth and at equal size, and a mismatched log id, signature or root gives its mismatch | A3-A15 in Python and Rust; `anchor_file::the_anchor_file_is_checked_after_growth_and_at_equal_size`, `anchor_file::a_mismatched_log_id_signature_root_or_size_gives_its_mismatch` and `anchor_file::an_edited_entry_the_anchor_file_covers_gives_a_root_mismatch`; the verifier's `anchor-mismatch` in [verify.md](verify.md) section 11.1 | Confirmed |
| `spikes/vectors/vault/anchor-file.json` is built with `SeedSigner`, `MemLog` and `ScriptClock` | `vectors::anchor_files_reproduce_from_their_scripted_logs` plays each script on CER's own and compares the bytes | Confirmed |
| Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at` | Section 8.7's `clock` tests | Confirmed |
| The orphan sweep removes a blob left by a crash before `commit` | `writes::the_start_up_sweep_removes_orphan_blobs_and_their_data_keys` and the fault-point tests | Confirmed |
| A second delivery of a turn, and of its prompt, returns the original receipts, creates no blob file and leaves the head unchanged; two stops with different bytes give two records (F4.2b) | `reads::a_second_delivery_returns_the_original_receipts_and_writes_nothing`, on both logs | Confirmed |
| A crash between the blob's sync and `commit`, then the same delivery, gives one record and no orphan | `reads::a_crash_between_the_blob_s_sync_and_commit_leaves_one_record`, on both logs | Confirmed |
| A crash after `commit` with the map's file lost, then the same delivery, returns the original receipts | `reads::a_crash_after_commit_with_the_map_s_file_lost_returns_the_original_receipts`, on both logs | Confirmed |
| After erasure, a delivery keyed by a client event id returns the original receipt marked erased and writes nothing, also after a rebuild; one keyed by the witness hash writes a new record (F5.1b) | `erasure::a_redelivery_after_erasure_keeps_question_26s_default_in_memory` and `…_on_disk` | Confirmed |
| A crash at each rotation step leaves a vault that opens (F5.1a) | `rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens`, on both logs, and `custody::a_fault_at_each_step_leaves_keys_that_open` on both stores | Confirmed |
| At most two generations, and their recovery copies, exist during a change, and the previous one opens its file until the change ends (F5.1a) | `rotation::at_most_two_generations_during_a_change_and_the_previous_one_opens_its_file`, on both logs, and section 6.2's tests on both stores | Confirmed |
| The recovery copy is written at every rotation before the previous one is deleted | The order, by the watched change and the hand list's first rotation mutant; every copy the tests of sections 6.2 and 13.3 check is a `pneuma-recovery/0` copy opened with the secret (F5.5) | Confirmed |
| After two erasures and rotations, a restore from the recovery secret alone, into an empty key store, opens every surviving blob and neither erased one (F5.5) | `recovery::a_restore_from_the_secret_alone_opens_every_surviving_blob_and_neither_erased_one`, and at each step of a change `recovery::a_restore_at_each_step_of_a_change_opens_the_vault` | Confirmed |
| No rotation reads the recovery secret (F5.5) | `RecoverySeal::seal` takes the public key alone, and `X25519Seal` holds nothing; `recovery::a_rotation_runs_with_the_secret_absent` | Confirmed |
| `keys.recovery` matches its layout vector (F5.5) | R1-R15 in Python and Rust; `vectors::create_keys_writes_generation_1s_copy` | Confirmed |
| A crash at every erasure step leaves a vault that opens and verifies, and erasing again finishes it (F5.1b) | `erasure::a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_in_memory` and `…_on_disk` | Confirmed |
| Removing any `ErasureStep` fails a test, and the hand mutants that drop a step fail (F5.1b) | `erasure::leaving_out_any_erasure_step_fails_in_memory` and `…_on_disk`; the hand list's three erasure mutants | Confirmed |
| The erasure result lists sibling, witness and same-hash copies, and the tombstone names each that stays (F5.1b) | `erasure::an_erasure_removes_the_content_and_lists_the_copies_in_memory` and `…_on_disk`, and `erasure::each_tombstone_lists_what_names_its_record` | Confirmed |
| The tombstone lists what remains and what was removed | T1-T7 in Python and Rust, the remains of each erasure in section 15.7, and the canary's check of every file against it in section 15.8 | Confirmed |
| No file holds the canary text, salt, data key or wrapped key after an erasure, and every hit of the record id, content hash or blob id lies in a class the tombstone lists; a test fails if the tombstone omits a class a hit falls in (F5.2; MVP (e) and (k)) | `canary::the_erasure_canary_leaves_only_listed_traces_on_disk` and `…_in_memory`, and `canary::the_canary_search_finds_what_it_looks_for` | Confirmed, on Linux in the `rust` job |
| The paste copy is named, and recall of the erased record's words finds it and never the erased record (F5.2) | The canary tests for the name; recall.md's `erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record` | Confirmed through the exact index and the vault's check, with the paste's grade read as in reading 71 |
| The old key-file generation no longer opens, and `verify_store` passes after an erasure (F5.2) | `canary::the_erasure_canary_leaves_only_listed_traces_on_disk` | Confirmed |
| A vault restored from a backup made before an erasure and opened with a later anchor file holds the canary text, the data key and its wrap in no file, and writes one `erasure-reapplied` event per listed tombstone before any read (E08-T07) | `restore::an_erasure_undone_by_a_restore_is_reapplied_before_any_read`, `restore::only_erasures_whose_record_the_restored_log_holds_are_reapplied_in_seq_order`, and at each step `restore::a_reapplication_stopped_at_each_step_finishes_when_opened_again_with_the_anchor_file`, on `SqliteLog`; synth's `restore_after_erase_on_sqlite_log` | Confirmed |
| A vault opened with no anchor file, or one older than its last erasure, reads and says its restore cannot be checked (E08-T07) | `restore::a_restore_opened_without_an_anchor_file_reads_and_says_it_cannot_be_checked`, `restore::an_anchor_file_older_than_the_last_erasure_or_of_the_first_format_says_unchecked` and `restore::a_foreign_or_edited_anchor_file_is_not_used` | Confirmed |
| The canary and anchor checks still pass on `MemLog` and `SqliteLog` with the anchor file listing tombstones (E08-T07) | `canary::*` and `anchor_file::*`, each on both logs, and A1-A53 on CER's `MemLog` | Confirmed |
| An object row edited in a copy of `log.db` fails that record's hits and leaves every other hit verified | `reads::an_edited_object_row_in_a_copy_of_log_db_fails_only_its_own_hit` on `SqliteLog`, and the same through `Edited` on both logs | Confirmed |
| An edited entry fails the open-time root check for the records its checkpoint covers; with no checkpoint, entries are checked along the chain from the first | `reads::an_edited_entry_in_a_copy_of_log_db_fails_the_open_time_check`, `reads::an_edited_object_fails_only_its_own_hit_and_an_edited_entry_the_open_time_check` and `reads::with_no_checkpoint_entries_are_checked_along_the_chain_from_the_first` | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/vault/` follows the envelope in [README.md](README.md). `aead.json`: `input` is `{aead, key, nonce, aad, plaintext}` to `{ciphertext, tag}`, or `{aead, key, nonce, aad, sealed}` to an error. `blob.json`: `{seed, witness_key, record, witness, idem_keys, redacted}` to `{salt, witness_hash, plaintext, content_hash, blob_id, data_key, nonce, file}`; `{file, blob_id, record, data_key}` or `{witness_key, witness}` to an error. `keys.json`: `{seed, recovery, data}` or, for V23, `{file, generation, kek, seed, drop}`, to `{generation, kek, witness_key, id_key, term_key, snapshot_key, recovery, data, body, file}`; `{file, generation, kek}` to an error. `recovery.json` (section 16.5): `{seed, recovery_secret, generation, kek}` to `{recovery_public, ephemeral_secret, ephemeral_public, shared, wrap_key, nonce, file}`; `{file, recovery_secret}`, or `{seed, recovery_public, generation, kek}`, to an error. `tombstone.json` (section 15.3): `{record, by, at, generation, found, copies, kept}`, where `found` lists what the erasure found of `attestations`, `checkpoints` and `events`, `copies` the matching copies in any order and `kept` at most one key in hex, to `{remains, canonical, id}`, or to `record`. `anchor-file.json`: `{log}` to `{file, log_id, store_key, size, head, root, signer}`, or for A26 `{file, signer, tombstones: [{seq, id}]}`, or an error; `{log, anchor_file}` to `{verdict, size}` (`equal`), `{verdict, size, proof}` (`grown`) or `{verdict, mismatch}`; `{file}` to an error. A `log` is `{name, seed, clock, steps}`: the store's name, its seed in hex, one clock reading per batch, the first the genesis's, and each step `{append}`, an object's canonical text appended as one batch, or `{checkpoint: "1"}`; from A25 an appended object may be an erasure tombstone of a note, sealed by `tools/ref/profile.py`.
- **Error codes.** `VaultError::ALL`, in this order: `short-key`, `long-key`, `bad-format`, `bad-layout`, `open-failed`, `wrong-blob`, `wrong-generation`, `generation-overflow`, `no-generation`, `third-generation`, `stale-generation`, `delete-newest`, `under-backup`, `exists`, `missing`, `entropy`, `io`, `clock-behind`, `blob-differs`, `blob-mismatch`, `record`, `foreign-file`, `store`, `partly-held`, `unknown-record`, `bad-code`, `no-checkpoint`, `already-erased`, `wrong-key`, `bad-role`, `low-order-key`, `damaged-log`.
  The generator passes the same list from `tools/ref/vault.py`, checks this line against it, and the crate's test checks it against `VaultError::ALL`. `io` carries the system's kind of error; no message carries a key, a path's contents or a blob's bytes.
  `clock-behind`, `blob-differs`, `blob-mismatch`, `record`, `foreign-file` and `store` are part 2's, and no vector carries them; `store` carries CER's code (`store: S_STALE_HEADS`), never CER's detail, which may name a path (reading 19).
  `partly-held`, `unknown-record` and `bad-code` are part 2's second half, and no vector carries them either.
  `already-erased`, `wrong-key` and `bad-role` are part 3's erasure (step F5.1b, section 15.1), and no vector carries them; T5-T7 carry `record`, the profile's refusal of a tombstone.
  `low-order-key` is part 3's recovery (step F5.5, section 16.2), and R9 and R14 carry it; R4-R15 carry the others of section 16.4.
  `no-checkpoint` is part 3's (step F5.3), and A2 carries it; A16-A24 and A34-A40 and A42 carry `bad-format` and `bad-layout` for the anchor file. An anchor's mismatch is a verdict, not an error: `log-id`, `signature`, `size` and `root` are `AnchorMismatch`'s codes, in the order the check runs.
- **Decimal members.** None beyond the envelope's: `generation` is a decimal string. An anchor's `size`, in its file and in the vectors, is a decimal string. An export's `pneuma.json` holds `size`, each rule-set record's `seq` and every code as decimal strings (section 12.1).
- **Byte for byte.** Every sealed file, body, plaintext, key, id, nonce and hash is compared as bytes; the content hash as its text. An anchor file is compared as its bytes, and a consistency proof as its hashes' texts.
- **Carried as text or hex.** Witness and redacted bytes and the published plaintext are `utf8_hex` carriers; everything else that is bytes is plain lowercase hex. The keys are synthetic, drawn from seeds that are SHA-256 of fixed labels. An anchor file, a log's notes and its clock readings are ASCII text, carried as JSON strings.

## Ablation

Part 1 has no rule-like part: its formats are layouts, which the vectors fix byte for byte, and each custody check is one comparison that cargo-mutants removes and a test of section 6.2 kills. Part 2 has none either: its guards are comparisons and orders, which cargo-mutants and the hand list below change. Step F5.3 adds none: the anchor check is four comparisons in order, which cargo-mutants changes and A3-A15 and section 14.6 kill, and each `AnchorStep` is a fault point, which section 14.6 stops at. Part 3's erasure steps are the rows below, one per `ErasureStep` in `ErasureStep::ALL` (foundation 5.1): `Vault::erase_without` leaves the step out, and `erasure::leaving_out_any_erasure_step_fails_in_memory` and `…_on_disk` each find what it leaves. Step F5.5 adds none: the copy is a layout, which R1-R15 fix byte for byte, and `restore` is an order of reads, which the hand list changes.

| Step left out | What the test finds |
|---|---|
| `DataKeyDeleted` | The record's data key in the next generation's key file |
| `NextWritten` | The key file at its generation, under the same snapshot key |
| `KeyChanged` | `keys.next` and `keys.recovery.next` left, and the key file unchanged |
| `Removed` | The record's blob folder |
| `Resealed` | `idem` that does not open under the new snapshot key, and no derived snapshot |
| `LogReopened` | The tombstone at the epoch of the entry before it |
| `Tombstoned` | No tombstone, and the record not erased |

## Mutants

### Hand list

Changes that cargo-mutants cannot make: each of part 1's drops a part of an AAD, and the vectors must fail; part 2's change the batch clock's comparison at the millisecond and its pause; part 3's change the order of a change's steps and how the start-up finishes one, drop an erasure step from every erasure, drop the kept key from a rebuilt map, make a restore read the current copy before the next one, drop the recovery public key from the wrap key's salt, and, at E08-T07, re-apply a restored log's missing erasures after the log is read rather than before; at E08-T99, write a restored log's missing act on an erased record again.

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-vault/src/blob.rs` | the record id in the blob's AAD | dropped | `vectors::blob_vectors_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/keyfile.rs` | the blob id in a data wrap's AAD | dropped | `vectors::new_key_files_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/keyfile.rs` | the role's name in a wrap's AAD | dropped | `vectors::new_key_files_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/keyfile.rs` | the file's own format id in its AAD (reading 80) | `pneuma-keys/0` whatever the file holds | `vectors::new_key_files_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/gate.rs` | a reading cut to the millisecond before it is compared with the last batch's | compared whole | `clock::no_two_batches_share_a_received_at_under_a_clock_that_repeats_steps_back_or_moves_too_little` |
| `crates/pneuma-vault/src/gate.rs` | the pause of `CLOCK_PAUSE` after a reading that is not past the last batch's | no pause | `clock::a_batch_whose_clock_never_passes_the_last_is_refused_and_writes_nothing` |
| `crates/pneuma-vault/src/custody.rs` | the recovery copy written, then the new KEK put | the KEK put first | `rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens` |
| `crates/pneuma-vault/src/custody.rs` | `keys.recovery.next` renamed into place, then `keys.next` | `keys.next` first | `rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens` |
| `crates/pneuma-vault/src/custody.rs` | `resume` renames a `keys.recovery.next` it finds | left where it is | `rotation::a_crash_at_each_rotation_step_leaves_a_vault_that_opens` |
| `crates/pneuma-vault/src/erasure.rs` | step 1, the record's data key deleted | never run | `erasure::an_erasure_removes_the_content_and_lists_the_copies_in_memory` |
| `crates/pneuma-vault/src/erasure.rs` | step 6, the log's writer dropped and opened again | never run | `erasure::an_erasure_removes_the_content_and_lists_the_copies_on_disk` |
| `crates/pneuma-vault/src/idem.rs` | the kept key added back when a tombstone is read | not added | `erasure::a_redelivery_after_erasure_keeps_question_26s_default_in_memory` |
| `crates/pneuma-vault/src/recovery.rs` | `restore` reads `keys.recovery.next`, then `keys.recovery` | `keys.recovery` first | `recovery::a_restore_at_each_step_of_a_change_opens_the_vault` |
| `crates/pneuma-vault/src/recovery.rs` | the recovery public key in the wrap key's salt | dropped | `vectors::recovery_copies_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/vault.rs` | the erasures a restored log lacks re-applied before the log is read | after it is read | `restore::an_erasure_undone_by_a_restore_is_reapplied_before_any_read` |
| `crates/pneuma-vault/src/reapply.rs` | an act on a record an erasure names is not written again (reading 81) | written again | `restore::a_restore_writes_again_each_withdrawal_and_restore_the_anchor_file_lists` |

### cargo-mutants

`cargo mutants -p pneuma-vault` with `.cargo/mutants.toml`, on 2026-12-13:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-vault` | 221 | 0 | 178 | 43 | 0 | 0 |

The first run, of 220 mutants, missed four, each a test gap and none excluded:

- `<` to `<=` in `open_blob`'s length check: a file of exactly 70 bytes gave `bad-layout` either way, because no case held one. V39 now does, and its tag fails first.
- `sync_durable` and `SyncDurable::sync` returning `Ok(())`: no test saw a sync fail. `custody::a_sync_the_system_refuses_is_an_error` now syncs a pipe, which every system refuses.
- `|` to `^` in the hex reader, which is equivalent there; the reader now adds `16 * high + low`, whose mutants the tests catch.

The second run, after those changes, gave the row above: no exclusion in `.cargo/mutants.toml` for this crate.

Part 2, on 2026-12-13, with the same configuration:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-vault` | 322 | 0 | 236 | 86 | 0 | 0 |

The first run of part 2, of the same 322 mutants, missed three, each a test gap and none excluded: the match guards that take a missing folder for an empty store (`only_names`), a folder that exists for one made (`make_dirs`), and a missing blob folder for one to make (`write_blob`), each replaced with `true`. No test made the system refuse those calls another way. `writes::a_store_that_is_not_a_folder_is_refused` and `writes::a_folder_the_system_refuses_is_an_io_error` now do, and the second run, after them, gave the row above.

Part 2's second half, on 2026-12-14, with the same configuration and one exclusion:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-vault` | 470 | 1 | 368 | 102 | 0 | 0 |

The first run of the second half, of 478 mutants, missed four and timed out on four, and none was left unexplained; the second run, after the changes below, gave the row above, with nothing missed:

- `IdemMap::holds` returning `false` is equivalent, and `.cargo/mutants.toml` excludes it: it only spares the vault opening again, after a commit, the blob of a record whose rows the map has just taken, and that blob gives the same rows.
- The match guards in `read_blob` that take a missing folder for `Missing` and a plaintext's hash for its record's, each replaced with `true`: test gaps. `reads::a_blob_is_live_erased_missing_or_altered` now puts a file where a folder should be (`io`) and seals another plaintext as the record's under its own blob id and data key (`Altered`).
- `>` to `>=` in `batch_of`'s walk back, and the four timeouts, steps of the walks in `follow` and `batch_of` that could stall (`+` to `-` or `*`, `-=` to `/=`, `+=` to `*=`): both walks now run over ranges, which have no step to change, and a seq the log does not hold gives no receipt.

Part 3's key-file rotation (F5.1a), on 2026-12-14, with the same configuration. Over the change's diff (`--in-diff`, `-j 1`):

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-vault` | 6 | 0 | 5 | 1 | 0 | 0 |

`--in-diff` mutates only changed lines, so the two files the change touches were also run whole (`-f custody.rs -f rotation.rs`): 16 mutants, 12 caught, 4 unviable, none missed and no timeouts. The comparison in `resume` that picks a `keys.next` of the newest generation is among those caught. The orders of the steps, which cargo-mutants cannot change, are the hand list's three rotation mutants, each killed.

Part 3's step F5.3, on 2026-12-15, `cargo mutants --in-diff` over this step's changes to `pneuma-vault` and `pneuma-verify`, with the same configuration and no exclusion:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The whole diff | 93 | 0 | 73 | 18 | 2 | 0 |
| `anchor_file.rs` again, after the changes below | 58 | 0 | 54 | 4 | 0 | 0 |

Both misses were in `anchor_file.rs`, and neither is excluded:

- `&&` to `||` in `AnchorFile::of`'s choice of the witness line by the store key: CER writes that line straight after the checkpoint, so it is always the first, and either test chose it. The purpose and the key are now two filters, each of whose comparisons, turned round, leaves no line (`store: S_IO`), which every test that writes an anchor file catches.
- The match guard that took an empty parent for the working folder, replaced with `true`: no test wrote to a bare file name. The folder is now the parent joined to `.`, which has no guard to change and gives the same folder for every path.

Part 3's erasure (F5.1b), on 2026-12-16, `cargo mutants --in-diff -j 1` over this step's changes to `pneuma-vault`, with the same configuration and no exclusion:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The whole diff | 129 | 0 | 91 | 37 | 1 | 0 |
| `IdemMap::erase` again, after the change below (`--re`) | 5 | 0 | 5 | 0 | 0 | 0 |

The miss, not excluded, was a test gap: `||` to `&&` in `IdemMap::erase`'s filter of key rows, which then dropped every other record's rows as well, and no test read another record's rows after an erasure. `erasure::an_erasure_removes_the_content_and_lists_the_copies_in_memory` and `…_on_disk` now check the prompt's and the paste's key rows and the paste's witness row, before and after a restart. Before the run, three checks whose mutants no test could tell apart were made simpler: a kept key is checked against the map alone, which holds every key of a live blob; siblings compare the four fields alone, since only a turn carries a `prompt` set; and step 1 writes the key file without asking whether it dropped a key. The orders of the steps, which cargo-mutants cannot change, are the hand list's three erasure mutants, each killed.

Part 3's recovery (F5.5), on 2026-12-16, `cargo mutants --in-diff -j 1` over this step's changes to `pneuma-vault`, with the same configuration and no exclusion:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The whole diff | 42 | 0 | 33 | 9 | 0 | 0 |

Eight of the unviable mutants return `Default::default()` of a type that has no default (`Key`, `KeyFile`, `RecoverySecret`, `Restored`). The ninth turns a `+` in `RECOVERY_HEADER` into a `-`, which overflows at compile time. The hand list's two recovery mutants were killed. Before the run, a test was added that the secret's `Debug` hides its bytes.

E08-T07, on 2026-12-16, `cargo mutants --in-diff -j 2` over this change to `pneuma-vault`, `pneuma-synth` and `pneuma-profile`, with the same configuration and no exclusion:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The whole diff | 146 | 0 | 88 | 53 | 5 | 0 |

None of the misses is excluded. After the changes below, each of the four that remain was made by hand and failed its test:

- `||` to `&&` in `AnchorTombstone::record`'s check of the object against its id and canonical text: A29's edit failed elsewhere too. A41 lists a tombstone with another tombstone's object, canonical and of kind `erasure` under another id, which only the id comparison refuses (`signature`).
- `<` to `<=` in `tombstone_list`'s rising seqs: no case listed a tombstone twice. A42 does (`bad-layout`).
- `<` to `==` and to `<=` in `compare`'s test of a log that ends before the file's size: in every test the restored log also lacked a tombstone. `restore::a_restored_log_holding_every_listed_tombstone_is_behind_only_while_it_ends_before_the_file_s_size` opens a backup that holds the file's one tombstone with a file of exactly its size, `Checked`, and with a later one, `Behind` with nothing re-applied.
- The deleted `kept` in the re-application's plan was equivalent: the map is empty until the log is read, and the read adds the kept key back from the tombstone. The plan now passes no kept key (section 17.3).

The hand list's restore mutant, the re-application run after the log is read, was killed by `restore::an_erasure_undone_by_a_restore_is_reapplied_before_any_read`.

**The snapshot in pieces (E54-T04), on 2026-12-24.** The mutants workflow ran the 136 mutants of the pull request's lines: 97 caught, 28 that do not compile, none missed and 11 timed out. The 11 are all one kind: `PieceReader::next_piece` or `IndexPieces::next_piece` made to give a piece at every call, so that no read of a whole snapshot ever reaches its end. `.cargo/mutants.toml` excludes those as endless, with that reason, as it does the endless mutants of other crates. The mutants of the same two functions that give no piece, or change a comparison, are run and caught.

## How this was checked

- `python3 tools/make_vault_vectors.py --check` checks the Python cipher against V1 and V2, seals V7-V9 and V21-V23 from their seeds, opens and parses each back, and gives every refusal its code; it runs in under a second.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools` runs `test_xchacha.py` (RFC 8439 section 2.8.2, the draft's sections 2.2.1 and A.3.1) and `test_vault.py` (the layouts and their refusals).
- `cargo test --locked -p pneuma-vault` reproduces every vector from its seed and checks every refusal, and runs the custody, store, durability and property tests; the `macos` job runs them on Apple's path.
- `cargo test --locked -p pneuma-vault --test writes --test clock` runs part 2's tests on `MemLog` and `SqliteLog`, in temporary folders, with synthetic records only.
- `cargo test --locked -p pneuma-vault --test reads` runs part 2's second half on `MemLog` and `SqliteLog`, in temporary folders, with synthetic records only; the hit tests edit the log's text through `Edited`, and two edit a closed copy of a `SqliteLog`'s `log.db`.
- `cargo test --locked -p pneuma-vault --test rotation --test custody` runs section 13.3's tests on `MemLog` and `SqliteLog` and section 6.2's on both key stores, in temporary folders, with synthetic records and keys only.
- `cargo test --locked -p pneuma-vault --test anchor_file --test vectors` runs section 14.6's tests on `MemLog` and `SqliteLog`, and plays A1-A15's scripts on CER's own `MemLog`; `python3 -B -m unittest discover -s tools/ref/tests -t tools` runs `test_anchor_file.py` (RFC 8032's first test vector, RFC 9162's proofs, the scripted log and the anchor file's refusals).
- `cargo test --locked -p pneuma-vault --test erasure` runs section 15.7's tests on `MemLog` and `SqliteLog`, in temporary folders, with synthetic records and keys only; `--test vectors` reproduces T1-T7, and `test_vault.py` builds them in Python.
- `cargo test --locked -p pneuma-vault --test canary` runs section 15.8's canary on `SqliteLog` and `MemLog`, in a temporary folder, with a synthetic canary text and synthetic keys only.
- `cargo run -p pneuma-scan -- deletes` passes: the sweep's removals are in `sweep.rs`, and the erasure's one, of the record's blob folder, in `erasure.rs`, each with `DELETE-OK` and its reason; the reads remove nothing; a change removes nothing itself, the key store's `delete` being the one removal it calls.
- `cargo test --locked -p pneuma-vault --test recovery --test vectors` runs section 16.6's tests on `SqliteLog`, in temporary folders, with synthetic keys and secrets only, and reproduces R1-R15; `test_x25519.py` checks the Python X25519 against RFC 7748, and `test_vault.py` the copy's layout.
- `cargo test --locked -p pneuma-vault --test restore --test anchor_file --test canary --test vectors` runs section 17.6's tests on `SqliteLog`, the anchor and canary tests on both logs, and A1-A53 on CER's `MemLog`, in temporary folders, with synthetic records, keys and a synthetic recovery secret only; `test_anchor_file.py` checks the Python inclusion proofs on every leaf of trees of 1 to 9 leaves, and A25-A42 are built in Python first (E08-T07, 2026-12-16).
- `cargo +1.89.0 check --workspace --all-targets --locked` and `cargo +1.89.0 deny --locked check`, the `msrv` and `deny` jobs' commands, take `x25519-dalek` 3.0.0 and `curve25519-dalek` 5.1.0, whose `rust-version` is 1.85 and licence BSD-3-Clause.
- `cargo test --locked -p pneuma-vault --test writes --test custody` runs E09-T05's tests of the batched syncs on `MemLog` and `SqliteLog`, and reads `write_out`'s call from the system's errors; `pneuma-flush-cost` measures the batch on a Mac with the flush on and off ([E09-T05](../../development/epics/epic-09-scale-and-gate-c/tickets/E09-T05-batch-vault-syncs.md), Result).
- `cargo mutants -p pneuma-vault` checks for unexplained mutants.

## Readings

1. **Which side makes the vectors' bytes.** Foundation 5.8 asks for seeded blob and key-file vectors "whose layouts the Python reference checks", and the reference uses the standard library only, which has no XChaCha20-Poly1305. Reading: the reference implements the cipher itself (`tools/ref/xchacha.py`, section 1.2), checked against the published vectors, and makes every sealed byte of the vectors; the crate reproduces them from the same seed with the RustCrypto crate. Python then checks more than layout: it opens what it seals.
2. **Keys longer than 32 bytes.** Foundation 3.3 refuses keys shorter than 32 bytes and says nothing of longer ones, which XChaCha20 cannot take. Reading: every key is exactly 32 bytes, and a longer one is refused as `long-key`, never cut.
3. **The entropy seam's failure.** Foundation 3.3's sketch gives `Entropy::fill` no result. Reading: it returns `entropy` when the system's randomness fails, so a failure can never leave a key or nonce of zeros.
4. **The keyed witness hash.** [profile.md](profile.md), reading 17, leaves it to F4.1. Reading: HMAC-SHA256 under the witness key of the bytes before redaction, with no label, since the witness key keys nothing else; 32 bytes, as `pneuma_profile::WITNESS_HASH_LEN` says.
5. **Wraps and the outer seal.** Foundation 3.3 seals the key file under the KEK "with format and generation (and each wrapped key's blob id) in the AAD", and 5.8's erasure canary looks for a record's wrapped data key. Reading: each key is wrapped on its own, its AAD naming format, generation, role and blob id, and the body is sealed again under the KEK with format and generation, so the recovery public key and the set of keys cannot be changed or swapped between files either.
6. **Backup paths.** Foundation 3.3 keeps keys "outside backup paths" without naming them. Reading: a backup path is a folder a backup copies; the vault folder is always one, and the caller may name more. Only KEKs are refused there; the key file is sealed and belongs in the vault folder.
7. **The order of a change.** Foundation 3.3's erasure writes generation n + 1, puts its KEK, then deletes generation n's. Reading: the next file is written as `keys.next`, its KEK put, KEK n deleted, and only then is `keys.next` renamed over `keys` (section 6.1). So KEK n opens its own file until it is deleted, a crash at any step leaves a file the newest key opens, and `resume` finishes the change. `create_keys` writes the file before putting its KEK, so a crash between leaves a key file with no data keys and no key, which `create_keys` refuses to overwrite; part 2's `init` decides what to do with it.
8. **The blob's idempotency keys.** Foundation 3.3 puts "the record's idempotency keys" in the plaintext. Reading: their 32 raw bytes each, after a four-byte count, in the order given; a note or another record with none holds a count of zero.

9. **Where a record's blob lies.** Foundation 3.3 lays blobs out as `blobs/<random id>` and asks the sweep for "a blob no record names", but no record names its blob: a record carries only `content.hash`, the key file holds data keys by blob id, and a blob opens only under its record id, which its file does not hold. Reading: each blob lies in a folder of its own named by its record id's 64 hex digits, `blobs/<record>/<blob id>`, so the file system names the record of each blob, the sweep asks the log for that record, and reads (F4.2b) find a record's blob without a map. The blob id stays random and names the file, as section 3.2 says, and a folder holds one blob. The record id is in the log already; erasure removes the folder with the blob. This is a reading the owner may change: a map kept beside the log, or the record id in the key file's data entries, would keep the foundation's flat layout at the cost of a new file or a new key-file layout.
10. **Who seals a capture's blobs.** Foundation 3.3 builds the plaintext, then the record, then seals the blob, and retries succeed only on identical bytes, but a blob sealed again draws a new blob id, data key and nonce. Reading: the caller seals each blob once, with the vault's entropy and keys (`Vault::plain`, `Vault::seal_blob`), and passes the sealed blob in the batch; the vault checks that each opens as its record's and hashes to its content, so a retry of the same batch passes identical bytes.
11. **Which events compare heads.** Foundation 3.3 says events in a lane use `append_if_heads`, "so a race gives `S_STALE_HEADS`, never a fork", and a fork needs two records replacing one. Reading: a kind whose `prev` replaces is appended with its `prev` as the heads its subject and lane must have, compared as a set, all of a batch's records in one `commit`; a kind whose `prev` is always empty replaces nothing, cannot fork, and is appended with no comparison. A batch of duplicates is success, writes nothing and moves no time.
12. **How long a batch waits for its clock.** Question 28's default waits for the clock "or refuses the write" without a bound. Reading: at most 100 readings, with a 1 ms pause after each that is not past the last batch's millisecond, so a system clock that repeats or moves less than a millisecond is waited out within about 0.1 s, and one set back further refuses with `clock-behind`, writing nothing, rather than waiting it out.
13. **A log in memory.** `MemLog` has no file, and keeps the clock it was created with across `reopen`. Reading: nothing is synced after its commit, and the counting test of the write-ahead log runs on `SqliteLog`; the batch clock the vault gives a log is one the vault keeps, so `Vault::reopen` hands the same clock to either log and a `MemLog` reopened still opens its batches through it.
14. **Rule-set records from the caller.** Foundation 3.3 writes "every shipped rule set" and the lookup "by hash"; `pneuma-decide` builds the records, and foundation 3.2 gives the vault no dependency on it. Reading: the vault takes the records as a function of the read seq and its `received_at` (`RuleRecords`), calls it at each start-up with the head seq and the last batch's time, and reads "the log holds its hash" as one of the heads of the set's subject in the rule-set lane naming that hash in its profile data. The records' order is the caller's.
15. **Init after an init cut short.** Reading 7 leaves a key file whose KEK was never put to part 2, and CER takes over what a killed init of its own leaves. Reading: `init` writes the key file, then the folders, then the log, then the rule sets. A key file the key store opens is kept; when the store holds no key, the vault has no log and so no record sealed under any key file there, and `init` writes generation 1 over it. `store/` may hold what a killed CER init leaves, which CER removes. A cut after the log is finished by `open`, which writes the missing rule sets. The owner chose on 2026-12-14 (F4 milestone review, K02) that `init` refuses `exists` over a folder whose `blobs/` holds a record folder or whose key file holds a data key: a vault whose `store/` is gone is a vault, not an init cut short, and `init` must not make a new log beside its blobs, which the start-up sweep would then remove.
16. **CER's files only.** Foundation 3.3 says `store/` holds CER's files only. Reading: `open` refuses `foreign-file` for any other name in it, and `init` refuses `exists` for anything but what a killed CER init leaves; `MemLog` leaves it empty.
17. **What the sweep removes.** Foundation 3.3 deletes "a blob no record names". Reading: the folder of a record that no object entry of the log names, with its files, and in a held record's folder only the temporary files a cut write leaves; then the removed blobs' data keys are dropped from the key file at its own generation, save one that a held record's blob of the same id still needs. This is not an erasure: nothing an orphan sealed ever reached the log, so no tombstone is written and the key file's generation does not change. The owner chose on 2026-12-14 (F4 milestone review, K01) that the sweep never deletes on damage: "held" is read from the entries' refs, not from `log.object`, and the sweep is skipped whenever the open-time check finds damage, so a record whose object row is lost keeps its blob and data key and the verifier can report it.
18. **The key file per batch.** A capture's data key must be in the key file before its record is committed, or a crash between would leave a record whose blob nothing opens. Reading: the key file is written again at its generation, under the same KEK with fresh nonces, after the batch's blobs and before its `commit`, and only when it lacks one of the batch's data keys; the generation changes only in a change of section 6.
19. **CER's refusals.** CER's errors carry a detail that may name a path. Reading: every CER error is `store`, carrying CER's code (`S_STALE_HEADS`, `S_NOT_A_STORE`, `S_IO`), so no message carries a path, a key or a blob's bytes.

20. **The map's file.** Foundation 3.3 seals the map "beside the index snapshot under the snapshot key" and rebuilds it "past its header's seq", and names no layout. Reading: the map is a snapshot of its own, `idem` in the vault folder, in a format the index snapshots of F9.1a can share: `pneuma-snapshot/0`, a role, the seq, a nonce, and the body sealed under the snapshot key with the header as AAD (section 9.3). The role is in the AAD, so one snapshot's file cannot be passed off as another's. F9.1a may fix the format another way; the map's file is derived and is rebuilt from the blobs when it does not open.
21. **When the map is sealed.** No index snapshot exists before F9.1a, and foundation 3.3 says the map is sealed beside it. Reading: the vault seals the map only when its caller calls `Vault::seal_map`, at the end of an idle pass and after an erasure; between, the rows of later batches are only in memory, and a start-up reads them from the blobs past the file's seq. A file that does not open, or names a seq past the head (a log restored from an older copy), is ignored and the map is rebuilt from the first entry; it is never removed by a read.
22. **A batch some of whose blobs are held.** Foundation 3.3 returns a hit's receipts and writes nothing, and decides "the prompt if new" by the prompt's key, but `write_capture` is given a whole batch. Reading: `Vault::lookup` is how the capturer decides, before it seals a blob; in `write_capture`, a batch whose every blob record has a held key is `Written::Already`, with the receipts of the batch of the record the last blob's key names (a capture's turn), and a batch with some held and some not is `partly-held`, writing nothing, so `Written` is never half new.
23. **The original receipts.** Foundation 3.3 reads a hit's receipts "back from the log". Reading: the receipts of every entry with the record's `received_at`, which section 8.3 makes the batch's alone, rebuilt from each stored entry (its kind, ref, seq, hash and time) with `duplicate: true`, as CER marks a receipt that wrote nothing. A retry of a committed capture is now `Written::Already`, read back from the map and log, where part 2's first half had CER give duplicates and synced the log. It follows foundation 3.3's "before any receipt is returned": the owner chose on 2026-12-14 (F4 milestone review, K04) that the vault keeps the seq it has synced through, 0 at each start-up, and syncs once before `Written::Already` or `lookup` returns receipts past it, so a stop between `commit` and the sync cannot hand out receipts that were never flushed.
24. **The fact log.** Foundation 3.3 exposes `facts()` as a `FactLog`. Reading: a `pneuma_profile::MemFactLog` the vault holds in memory, read whole at start-up and on after each batch it writes, and `facts()` returns a reference to it; the vault's own reads are what keep it current, so there is no error to return.
25. **Records that fail their checks.** A line whose entry does not parse, whose object row is missing, or whose stored bytes do not pass CER's object check with its ref or the profile check, cannot give a record. Reading: it is left out of the fact log and the start-up goes on; its hit check reports it (`unknown-record`, `Unverified` or `ObjectAltered`), so damage to one record does not stop the vault from opening. Such damage also stops the start-up sweep (section 8.5); an object CER accepts that is not a pneuma record, such as the log's genesis, is not damage.
26. **Blob states.** Foundation 3.3 names the four states and says only that `Erased` means a tombstone exists. Reading: a tombstone naming the record as its subject is `Erased` whatever the folder holds; no folder, no blob file, or a blob id with no data key is `Missing`, since the key file is the other half of the blob; more than one blob file, or one that does not open as its record's or hash to its `content.hash`, is `Altered`. Names in the folder that are not blob ids are not blob files: the sweep removes them at the next start-up.
27. **Where the chain breaks.** Foundation 3.3 checks the entries after the checkpoint "along the entries' hash chain from it". Reading: a link joins two entries, and a failed link cannot say which of them changed, so both are unverified, and every entry after them, since the chain no longer ties them to the checkpoint. The first entry of the tail links to the last covered entry as stored, or to the log id; the last entry links to the head's entry hash, which CER keeps apart from the entries. Any refusal of `prove::inclusion` (a root that differs, a signature that fails, a checkpoint object missing, a read that fails) leaves every covered entry unverified, and the tail is checked as before.
28. **What the check keeps.** Foundation 3.3 keeps "every entry's leaf hash in memory". Reading, a departure: once `prove::inclusion` has passed or failed, a leaf hash is never read again, and a hit needs only its entry's verdict and the ref the entry names. So the vault keeps one verdict per entry and each object entry's seq by its ref, and per hit checks the object's stored bytes against that ref (section 11.2). The owner may restore the leaf hashes if a later step reads them, at 32 bytes an entry.
29. **The codes an export carries.** Foundation 3.3 exports "each record's codes by name as decimal strings and the rule-set records", and the vault derives no code and depends on no crate that does. Reading: the caller passes each record's codes by name; the vault checks each is a coordinate/0 decimal string below 2^1024 for a record it holds (`bad-code`), and writes them with the rule-set records the export holds as `pneuma.json` beside CER's files (section 12.1). Rule-set records are listed by id, seq, set and hash, since CER's segments hold their objects whole.
30. **What export leaves to part 3.** Foundation 3.3's retries succeed on an export "already written" with identical bytes, and step F5.3 owns the export with codes and rule sets, checked offline by `pneuma-verify`. Reading: part 2 gives the export its form (section 12.1); an export to a folder that exists is CER's `S_EXISTS`, and a cut export is left for its caller to remove. Retries with identical bytes, the offline check and the anchor file are F5.3's ([E08-T04](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)). Part 2 writes no checkpoint either: the tests write one through the log, and the vault reads it at its next start-up.
31. **Why a blob is not live.** Foundation 3.3's verifier tells `hash-mismatch` from `blob-altered` and `decrypt-failed` from `blob-missing`, which the four states of section 10.2 do not. Reading: `Vault::blob_detail` gives the reason within each state, found by the same read as `open_blob`, and the states are unchanged; the verifier maps each reason to its finding ([verify.md](verify.md), section 7, and its reading 17). Added at F4.6 ([E07-T07](../../development/epics/epic-07-vault-and-spine/tickets/E07-T07-thin-verify.md)).

32. **The recovery copy before F5.5.** Foundation 3.3 writes `keys.recovery` "at every rotation before the previous one is deleted"; step F5.1a orders that write, and F5.5 fixes the copy's layout, the sealing of question 7 and `restore`. Reading: a change takes a `RecoverySeal`, which gives the copy's bytes from the generation, its KEK and the recovery public key, and the change writes and renames those bytes as it writes and renames a key file. F5.5 implements the seal, and may make it the vault's own and drop `Vault::rotate`'s parameter; it also writes generation 1's copy at init, which F5.1a does not, so until then a vault has no recovery copy before its first change. The tests' stand-in seals under the public key itself, which is not the vault's layout and stands in only for the order of the writes. Added at F5.1a ([E08-T01](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md)).
33. **When the recovery copy is written.** Part 1's section 6.1 put the copy between `KekPut` and `OldDeleted`; foundation 3.3's erasure step 2 writes generation n + 1 "and" seals its key to the recovery public key before step 3 puts that key. Reading, a change to part 1's sentence that follows the foundation: the copy is written after `keys.next` and before the new KEK is put. Written after the put, a crash between the two would leave a put key with no copy, which `resume` could finish only by sealing at start-up, so every open would need the seal. Written before, a copy whose key was never put stays with its `keys.next`, as part 1 leaves `keys.next`, and the next change overwrites both; `resume` renames `keys.recovery.next` only when `keys.next` is of the newest generation, which holds only from `KekPut`. Every copy in the folder names a key file still there (section 13.1); which one `restore` reads during a cut change is F5.5's.
34. **Deleting the previous generation.** Foundation 3.3's erasure step 3 deletes generation n's KEK "and its recovery copy". Reading: KEK n is deleted from the key store, whose `delete` is the one removal a change calls; generation n's recovery copy and key file are replaced by the renames of `keys.recovery.next` and `keys.next` over them, after that delete. A change has no removal call of its own, so `pneuma-scan deletes` has nothing new to allow. The two renames are two steps, each with its fault point, the copy's first, so a `keys.recovery.next` never outlives its `keys.next`.
35. **The map after a change.** A change gives a new snapshot key, and the map's file is sealed under the previous one. Reading: `Vault::rotate` does not seal the map (reading 21); its file no longer opens, and the next start-up rebuilds the map from the first entry, which reads every live blob once and loses nothing, since the map is derived. Erasure's step 5 reseals it; a caller that changes generation for another reason may call `seal_map`.
36. **After an error.** Reading: `Vault::rotate` holds the new key file only when the change ends, and after any error its caller opens the vault again, whose start-up finishes or leaves the change as section 13.2 says. Before `KekPut` the vault in hand is still whole and writes on. From `KekPut`, a batch that adds data keys is refused with `wrong-generation`, since the store's newest key is no longer the key file's, so nothing is sealed under a generation the store has moved past; the blobs such a batch wrote are orphans, which the start-up sweeps.
37. **The size an anchor is checked at.** Foundation 3.3 checks the anchor file "with consistency proof after growth and root compare at equal size". A checkpoint's own object and witness follow the entries it covers, so the log's head is never a checkpoint's size. Reading: the log's size is its newest checkpoint's, the newest size it has signed; at equal size the roots are compared, through CER's `prove::inclusion`, which also checks the newest checkpoint; after growth CER's `prove::consistency` runs to the newest checkpoint's size, and the proof is checked against the file's root. A log with no checkpoint, or whose newest covers less than the file, is behind it: `size`. Added at F5.3.
38. **The anchor file's layout.** Foundation 3.3 lists the file's members, "log_id, store_key, checkpoint object, signature line, size, head, root", without a layout. Reading: canonical JSON with each member a string, the checkpoint object and the witness line carried as the exact texts CER stores, so the file holds no JSON number and the signed bytes are kept as signed; `size` is a decimal string; no final line feed, so the file's bytes are its canonical form. The tombstone list of design 6 ("Erasure") is E08-T07's, which gives it as `pneuma-anchor/1` and reads both. Added at F5.3.
39. **What the signature check covers.** The file names its own store key and log id, which a rebuilt store could name too. Reading: "signature" fails when the line does not verify, and also when the file does not hold together (the checkpoint's own log, size, head or root differ from the file's, its text is not canonical, or its actor is not the line's signer) and when the key or signer is not the log's genesis's, so a file signed by another key over the same checkpoint does not match. `signed_by()` needs only the file. Added at F5.3.
40. **Where the anchor file lies.** Design 5 has the person keep the anchor file, and only that copy detects a rebuilt store. Reading: `Vault::write_anchor_file` writes to a path its caller names and the vault keeps no copy, since a copy beside the log is rebuilt with it; the write is the vault's durable one (section 14.4), with the folder synced once on a retry that finds identical bytes. Another anchor over a kept one is `exists`, never an overwrite: the caller names a new path for each, and keeps the older. Added at F5.3.
41. **The checkpoint as a batch.** Foundation 3.3 writes a checkpoint "through a `&dyn Signer`". Reading: the vault checks the signer's key before the gate opens, so a wrong key reads no clock and writes nothing, then writes the checkpoint as it writes an event batch: past the last batch's time, read on, and synced before it returns, with the `Committed` and `Synced` fault points. The vault does not decide when to checkpoint; its caller does. Added at F5.3.
42. **Export retries.** Reading 30 left an export written again, and one cut short, to F5.3. Reading: an export to a folder that exists succeeds when it holds this export, CER's files byte for byte and `pneuma.json` identical or missing, which it writes; any other file, any byte that differs, a missing CER file, or a log grown since gives CER's `store: S_EXISTS`, with nothing written. An export cut inside CER's files is still for its caller to remove, since the vault removes nothing outside its folder. Added at F5.3.
43. **The anchor file's vectors.** Foundation 2.2 gives the vault's Python reference "blob, key-file, tombstone and anchor file layouts", and F5.3 builds `anchor-file.json` "with SeedSigner, MemLog and ScriptClock". An anchor file holds a signed checkpoint, so its layout cannot be written without a log and a signature. Reading: `tools/ref/cerlog.py` models what CER's `MemLog` writes for a scripted log (genesis, author attestation, one batch per note, checkpoints and witnesses), with `tools/ref/ed25519.py` for `SeedSigner`'s signatures and RFC 9162's trees and proofs, standard library only; `tests/vectors.rs` plays each script on CER's own `MemLog` with `SeedSigner` and `ScriptClock` and checks the bytes, so a model that drifts from CER fails. No CER code is used in Python. Added at F5.3.
44. **No checkpoint.** An anchor file needs a checkpoint, and a vault may have none. Reading: `no-checkpoint`, a new error code, appended after `bad-code`, from `AnchorFile::of`, `Vault::anchor_file` and `Vault::write_anchor_file`, with nothing written. Added at F5.3.
45. **Names.** Foundation 3.3 sketches `check_anchor`, and F5.3 names the vector file `anchor.json`; the leak scan refuses the design's term for the anchor file in a name pneuma declares unless "file" follows it (scan contract, sections 2.1 and 3). Reading: the function is `check_anchor_file`, the write `write_anchor_file`, the fault point `FaultPoint::anchor_file`, the module and test files `anchor_file.rs` and `test_anchor_file.py`, and the vector file `anchor-file.json`, with the same content the step asks for. Added at F5.3.
46. **Which key is kept.** Question 26 keeps a key built from the client's own event id and drops one built from the witness hash. Both are HMACs under the id key, and the log keeps neither the client's ids nor which delivery a key came from, so the vault cannot tell them apart. Reading: the caller names the kept key in `ErasureReason::kept`, as the capturer, which built it, can; the vault checks it is the record's (`wrong-key`, a new error code after `already-erased`), and keeps at most one. A blob layout that tags each key with its delivery would let the vault choose; the owner may take that instead. Added at F5.1b.
47. **The call takes the vault.** Foundation 3.3 sketches `erase(&mut self, id, why, derived) -> Result<Erasure, VaultError>`. Step 6 drops the log's writer, and `Ledger::reopen` takes it by value, as `Vault::reopen` does. Reading: `erase(self, record, &why, recovery, derived) -> Erased<L>`, which gives the vault back with the result; the vault is `None` only when the writer, once dropped, cannot be opened again, and then the caller opens the vault from its folder. `recovery` is the change's seal until F5.5 makes it the vault's own (reading 32). `already-erased`, a new error code after `no-checkpoint`, refuses a second erasure. Added at F5.1b.
48. **Which data key.** Step 1 deletes "the record's data key". A record has one blob, whose id is its file's name; a copy of a live blob in another record's folder is kept by the sweep with its key (section 8.5). Reading: step 1 drops the key of each blob file in the record's folder that no other record folder holds, and writes the key file again at generation n, so a crash after it leaves a vault whose key file lacks the key and whose blob no longer opens. Step 2 starts its change from that file. Added at F5.1b.
49. **Rebuilding the write-ahead log** (question 20's default). Reading: step 6 checks that `store/` holds only CER's names, then drops the writer and opens it again through `Ledger::reopen`: `SqliteLog::open` on disk, after which SQLite has folded `log.db-wal` into `log.db` on the last connection's close; `MemLog::reopen` in memory. The vault keeps no reader of its own open, so its readers are closed. CER is unchanged. The writer's epoch, one higher on the tombstone's entry, is what a test sees; that no stale page survives in any file is the canary's, F5.2's. Added at F5.1b.
50. **Derived stores.** Foundation 3.3 sketches `Derived { drop_record, reseal(k) -> Vec<u8> }`. Reading: `Derived { role, drop_record, snapshot }`: the store gives its body and seq, and the vault seals them as `pneuma-snapshot/0` under the new snapshot key with the store's role, and writes them to the vault folder under the role's name, so no derived store holds a key. A role is one to 32 of `a`-`z`, `0`-`9` and `-`, not a name of the vault's own nor another store's; otherwise `bad-role`, a new error code after `wrong-key`. At F5.1b the vault reseals the map and the tests pass a stand-in for the derived stores. E09-T09 reserves the `exact-index` role for the vault-bound thin snapshot in section 11.1. F9.1a brings the full recall path.
51. **What the tombstone lists.** Design 6 and foundation 3.3 list what remains and what was removed. Reading: the vault lists the record's object, its entry and exports always, since the object and entry stay in the log and exports made before lie outside the vault, which keeps no list of them; attestations, checkpoints and events only when the log holds them; copies when there is one; the kept key when there is one. `removed` lists all five classes always: a class the vault held none of, such as index rows before an index exists, is removed too, since none of it remains. The schema's sets are sorted by bytes, so the tombstone's order is fixed. `events` is any record whose subject, a pair's either half, content or profile data names the record; a `prev` names only records of an inline kind, never a blob record. Added at F5.1b.
52. **Matching copies.** Foundation 3.3 lists records joined "by sibling or witness events" and same keyed witness hash. Reading: siblings are the turns of the record's client, session, turn key and prompt, the capture contract's versions of one reply, and the versions a fold names with the record; witness events join both ways; same-hash copies come from the map's witness rows. The vault erases none of them, and a record already erased is not listed. Added at F5.1b.
53. **Retries.** Reading: after a stop the caller opens the vault again and calls `erase` again, which runs every step from the first; a step already done does nothing or does it again (a second change of generation when step 3 had passed, the folder already gone). A same-hash copy is found again only while the map, opened from its file, still holds the record's witness row: before step 3. After the tombstone, `already-erased`. Added at F5.1b.
54. **A kept key on a retry.** Once the data key is gone and the map rebuilt, the record's keys are unknown. Reading: the key is then kept unless the map names another record by it; while the map still names the record by keys, as it does for every key of a live blob, it must be one of them. Added at F5.1b.
55. **The tombstone checked first.** The tombstone is appended last, after the content is gone, and the profile may refuse it (an actor that is not a person, more than 1024 copies). Reading: before step 1 the vault seals the tombstone it would append, with generation n + 1 and the last batch's time, and refuses with `record` if the profile does; the appended one differs only in its time and, after a retry, its generation, neither of which the profile can refuse. Added at F5.1b.
56. **`Written::Erased`.** Question 26 returns "the original receipt marked erased". Reading: a new variant of `Written`, carrying the original batch's receipts each with `duplicate: true`, as `Already` does (reading 23), when the record the last blob's key names is erased; nothing is written. `lookup` and `holder` are unchanged. The capturer looks keys up before it builds a batch, and marks a held batch erased in the same way when the record its key names is erased (capture contract, reading 43). Added at F5.1b.
57. **A tombstone read at start-up.** Reading: reading a tombstone, the vault drops the record's rows from the map but the kept key, which it adds, whether the map was opened from its file or is being rebuilt; a map sealed after the tombstone holds that already, and erasing again changes nothing. Added at F5.1b.

58. **The copy's layout** (question 7's default). Foundation 3.3 seals each KEK to the recovery public key "(X25519 key agreement, then XChaCha20-Poly1305)" and names no layout or key derivation. Reading: a fresh ephemeral X25519 secret per copy, drawn through the entropy seam, so no wrap key is used twice; the wrap key HKDF-SHA256 of the agreed secret, salted with both public keys so it is bound to both, with the format id as info; the KEK sealed under it with the format id, the generation and the ephemeral public key as AAD, so a copy names its generation and cannot be moved to another. `hmac` and `sha2`, in use already, give HKDF's two HMACs; no HKDF crate is added. Added at F5.5.
59. **Keys of small order.** X25519 with a public key of small order agrees 32 zeros, a key anyone can compute, so a copy sealed to one would give the KEK to whoever reads the vault folder. Reading: the seal refuses such a recovery public key and `open_recovery` such an ephemeral key, with `low-order-key`, a new error code after `bad-role`, as x25519-dalek's `was_contributory` and the Python reference's comparison with zeros find. `init` refuses before any file is written. The thin MCP spike gave the vault an all-zero key until this step ([docs/spikes/mcp-thin.md](../spikes/mcp-thin.md)); it now draws a secret, gives the vault its public key and keeps the secret nowhere, until the app's screen shows it. Added at F5.5.
60. **Generation 1's copy at init.** Reading 32 left it to F5.5. Reading: `create_keys`, and so `init`, seals the copy with the vault's own seal `X25519Seal`, which `init` takes no parameter for, so every caller of `init` is unchanged; it writes `keys`, then `keys.recovery`, then puts the KEK, so a put key always has its copy, as reading 33 asks of a change. Its two draws come after the key file's, so `keys` is the same bytes as before (V21), and every later draw of a seeded vault moves by 56 bytes, which changes the record ids a seeded test sees but no vector. A vault made before F5.5 has no copy until its first change. Added at F5.5.
61. **The seal stays a parameter.** Reading 32 allowed F5.5 to make the seal the vault's own and drop `Vault::rotate`'s parameter. Reading: `Vault::rotate` and `Vault::erase` keep it, and the caller passes `X25519Seal`, so a test can still stop or fail a seal (`FailingSeal`) at the step where the copy is written; the seal takes the public key alone, so no caller can make a change read the secret. The tests' stand-in is gone: their `TestSeal` is `X25519Seal`, and their copies are opened with their secret, whose public key every test vault carries. Added at F5.5.
62. **Which copy a restore reads during a change.** Reading 33 left it to F5.5. Reading: the newest copy whose KEK opens a key file of its generation, `keys.recovery.next` before `keys.recovery`, so the secret opens the newest generation whose copy and key file are both written. A `keys.recovery.next` whose `keys.next` was written again by a later change no longer opens it, and the restore takes `keys.recovery`. Taking the next generation finishes its change at the next start-up, as a crash after `KekPut` would; in an erasure, steps 1 and 2 have already dropped the data key from both files. Added at F5.5.
63. **What a restore writes.** Foundation 3.3 sketches `restore(dir, secret, into) -> Restored`. Reading: `into` must hold no generation (`exists`), since a restore adds a key and a store holds at most two; the vault folder is only read; the KEK is put, and the start-up of section 7.2 does the rest. `Restored` names the generation and the copy. Added at F5.5.
64. **What the secret reaches** (question 7's default). The default seals each new KEK to the recovery public key so that "a rotation never needs the recovery secret", and the secret "opens the newest generation". Reading: the secret opens any copy whose bytes it is given; erasure holds because each change replaces the previous copy and deletes the previous KEK, so no copy in the folder opens a key file that still holds an erased record's data key. A copy kept outside the vault folder from before an erasure, with its key file, still opens that older generation: that is the tombstone's `exports` class, "exports and backups made before", and erasure across a restored backup is [E08-T07](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T07-erasure-survives-restore.md)'s. The alternative, a stable vault key the recovery key wraps, would open every older key file it ever wrapped. Added at F5.5.
65. **The secret's form.** Reading: 32 raw bytes, an X25519 secret as RFC 7748 gives it; how the app shows it once (words, a code, a file) and stores the vault key in the keychain are E25-T03's and E22-T03's. `RecoverySecret::draw` lets the app draw one through the entropy seam. Added at F5.5.
66. **`x25519-dalek`'s features.** Foundation 4.3 pins 3.0.0 with default features off and `zeroize` and `static_secrets`. Reading: as pinned; `static_secrets` lets the ephemeral secret come from the entropy seam, as every other key does, rather than from x25519-dalek's own randomness, which its `getrandom` feature would bring and which stays off; precomputed tables stay off, since a copy is sealed once per change. `curve25519-dalek` 5.1.0 was in the graph already, through CER's `ed25519-dalek`. Added at F5.5.
67. **Where a hit lies.** Foundation 5.8 asks that every hit of the record id, content hash or blob id lie "in a class the tombstone lists", and the classes name what remains, not files. Reading: a hit is placed by what holds it (section 15.8). SQLite keeps the log's lines in pages that cannot be cut back into lines without reading its format, so a hit in CER's files, or in an export made after the erasure, lies in the classes of the log's lines that hold the id, each classed by what the line is; a hit there that no line holds would be a stale page and has no class. The tombstone's own line names its record and is the list itself, so it is always allowed. An export made before the erasure is `exports`, whatever it holds. The codes an export's `pneuma.json` gives the record are its object's, as foundation 3.3 lists "the record object (salted hash, codes, ids, counts)". A key row of the map naming the record is the kept key's erased row, `idem-key`. Anything else, the key file, the recovery copy, the blobs, the derived snapshots, the key store, the anchor file and every path's name, has no class, so any hit there fails. Added at F5.2. Since E08-T07 the anchor file lists the tombstones it covers (reading 72), so a hit of the record id in a listed tombstone's object is the tombstone's, as its line in the log is; any other hit in the anchor file still has no class.
68. **What is searched.** Reading: each needle as its raw bytes and as lowercase hex, the forms the vault, CER and the exports write; the canary text whole and each of its words; the wrapped data key as its 72-byte wrap and as the 48 sealed bytes inside it. The key file, the map and the snapshots are sealed, so their bodies are also opened under the keys the vault holds after the erasure and searched: a wrap or a witness row left in a body sealed again would show nowhere else. The data key is only ever written wrapped, and the salt and the text only sealed, so a test plants each in a file to show that the search finds it. Generation n's key-encryption key is a needle too (reading 70). Added at F5.2.
69. **Similarity folders.** Foundation 5.8 lists the similarity folders among the files searched. `pneuma-similar` has no snapshot file before F9 (reading 50), so a vault holds no `similarity/` folder yet. The search reads every file under the vault folder, so it covers them once they exist; F6.1 ([E09-T01](../../development/epics/epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)) tests that erasure removes entries in every similarity folder. Added at F5.2.
70. **The old generation no longer opens.** Reading: after the erasure the key store holds generation n + 1's key-encryption key alone, no file holds generation n's, the vault's key file and recovery copy are generation n + 1's, and n + 1's key does not open generation n's key file, a copy of which only the test kept. A backup made before the erasure keeps generation n's file, and its key if the key store was backed up too; that is design 6's restore ([E08-T07](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T07-erasure-survives-restore.md)). Added at F5.2.
71. **Recall finds the paste.** Foundation 5.8 says recall of the erased record's words "then finds the paste, never the erased record", and recall's skip states read a record's grade. The fold grades a paste by the person Collapsed: in `pastes-and-siblings` both pastes end Collapsed, the matched one too, and only the hook capture is a hit. Reading: [recall.md](recall.md)'s `erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record` erases a hook capture with a paste of the same words in a vault: the exact index, kept in step through the tombstone or rebuilt from the log, reaches the paste alone; the paste, matched and graded as a hit's candidate, is the hit, checked by the vault; and the erased record is never a hit, skipped as `erased` when a stale index reaches it and failed by the vault's check when it is not. Through the fold's own grades, a paste whose capture is erased stays Collapsed and recall skips it; whether it should then be recalled is for the owner ([decisions.md](../decisions.md), 2026-12-16). Added at F5.2.
72. **The list's form, `pneuma-anchor/1`.** The ticket asks for every erasure tombstone "by seq and id" in the anchor file, and `pneuma-anchor/0` shipped at F5.3. Reading: a new format id, `pneuma-anchor/1`, whose `tombstones` lists each tombstone the checkpoint covers with its entry's canonical text, its object as CER stores it and the inclusion proof of its entry beside its seq and id, so that the file alone shows each is in the anchored log, and a restored vault re-applies an erasure from the file without the lost log. The vault writes `/1` only and reads both; a `/0` file lists nothing, so a vault opened with one cannot be checked (reading 79). Added at E08-T07.
73. **What the offline check proves.** Reading: `signed_by()` checks each listed tombstone's entry, object and proof against the signed root, so an edit of any of them fails as `signature`, and a tombstone the file lists is one the anchored log holds at that seq. It cannot prove the list complete: a file with a tombstone left out still holds, since the proof shows inclusion, not absence. Completeness is the writer's: `AnchorFile::of` lists every entry up to `size` whose object names the erasure schema. A person who can rewrite the anchor file can already replace it with an older one, which the anchor file was never meant to resist. Added at E08-T07.
74. **Behind.** The ticket: a log that ends before the anchor's size or lacks a listed tombstone is behind. Reading: "ends before" is the head's seq, and "lacks" is by the tombstone's id, the object CER holds, not by its seq, so a restored log written on since, whose seqs no longer match the anchored ones, is still behind while it lacks the tombstone. Added at E08-T07.
75. **What is re-applied.** Reading: a listed tombstone the log lacks, whose record the log holds as a blob record that no tombstone names; in the anchored log's seq order, one batch each. A tombstone whose record the backup never held is not written, since there is nothing of it to remove and its subject would name a record the log lacks; the record, once delivered again, is new. Added at E08-T07.
76. **"From its tombstone alone".** Reading: the record is the tombstone's subject; the kept key, its `kept`, comes back when the log is read with the tombstone in it; the steps are the erasure's own of section 15.4, with its fault points; the matching copies the tombstone names are not erased again, being the caller's to erase as before. The tombstone is written again byte for byte: sealed from the record its object holds, which must give its id, so its `at`, generation, `remains` and `copies` are the anchored vault's, and its generation may differ from the restored key file's. Added at E08-T07.
77. **The `erasure-reapplied` event.** The ticket names it. Reading: a 24th profile kind, after `session` ([profile.md](profile.md), reading 1), subject the tombstone's id as a record, actor the ingester, `at` the batch's time, and inline `seq`, the tombstone's seq in the anchored log, and `size`, the file's; it follows the tombstone in one batch, so a reader sees both or neither. No other kind changes, and the profile is not yet frozen. Added at E08-T07.
78. **"Before any read".** Reading: the comparison and the re-application run in the start-up after the key file is opened and before the log is read into memory: before the map's file is opened, the open-time check, the fact log and any blob; only the log's lines and objects are read. `open_with_anchor_file` gives no vault until the batch is synced, so a stop gives nothing to read from, and the vault given back reads the log with the tombstone in it. Added at E08-T07.
79. **What a vault that cannot check says.** Reading: `RestoreCheck::Unchecked`, naming why: no file (`Vault::open`, `reopen` and `init` too), a file not of this log or that fails offline (`Foreign`), a `/0` file (`Unlisted`), or a file that holds against the log but is older than its last tombstone (`Older`). The vault still opens and reads in each case; telling the person is the app's. A file that does not hold against a log that holds every tombstone it lists is `Checked` with the mismatch, the rolled-back notice. Added at E08-T07.
80. **The store key across a restore** (E08-T99, the F5 milestone review's L02, decided by the owner on 2026-12-16). Section 16 restored a vault's KEK from the recovery secret alone, but the store key, which signs the log's genesis and every checkpoint, lived only with the caller, so a restored vault could read and write but not sign a checkpoint, and so not make the anchor file section 17 needs. Reading: the key file seals the store key's seed beside the named keys, as format `pneuma-keys/1`; `Vault::init` and `create_keys` take the seed and write it, `KeyFile::next` keeps it, and `Vault::store_signer` gives CER's signer from it, so a vault restored from the secret signs its checkpoints. A `/0` file, which a vault made before this reading holds, is still read, with no store key, and is written again as `/0` at its next generation, since the vault has no seed to seal; its caller still signs with the key it kept. The seed is a key like the others: the key file's outer seal and the wrap's AAD cover it, and no other file holds it. `recovery::a_restored_vault_signs_its_checkpoints_with_the_sealed_store_key` and V40-V44 check it.

81. **The person's acts across a restore** (E08-T99, the F5 milestone review's L01, decided by the owner on 2026-12-16). Section 17 re-applied each erasure a restored log lacked, but a withdrawal or a restore the person made after the backup was lost with it, and nothing said so: a withdrawn record came back to recall unseen. Reading: the anchor file becomes `pneuma-anchor/2`, which lists every withdrawal and restore by the person among the entries its checkpoint covers, as it lists tombstones, each with its entry and the inclusion proof of that entry, so the file alone shows each is in the anchored log; a restored vault opened with it writes each act its log lacks again, byte for byte, in the anchored order, as one batch after the erasures, unless an erasure names the act's record or the log never held it. Only withdrawals and restores are listed, since they alone change what is served without a grade, and only the person's, since no service makes them. No event is written with them, as an act is the person's own and its id is the anchored one. A `pneuma-anchor/1` file, which lists no acts, still re-applies its erasures, and `RestoreCheck::Behind` says with `ActsAgain::Unlisted` that the acts after the backup cannot be restored from it. A44-A53 and `restore::a_restore_writes_again_each_withdrawal_and_restore_the_anchor_file_lists` check it.
82. **One flush per batch** (E09-T05; the owner chose on 2026-12-17 to batch the vault's syncs after E20-T01's Mac numbers, `docs/decisions.md`). The owner's words are that the vault flushes once per batch rather than once per record, and that a receipt still goes out only after its bytes are durable. On a Mac every `File::sync_all` is a full flush, about 19 ms whatever it flushes (E20-T01), so fewer syncs of the same kind could not make a batch cheaper: a blob file, its record's folder and `blobs/` are each written once a batch already. Reading: the vault hands each blob file and folder to the drive with plain `fsync` (`write_out`), which on a Mac moves the file's data and metadata to the drive but not through its cache, and flushes the drive's cache once at the end, with the key file's full flush; Apple's `fcntl(2)` gives `F_FULLFSYNC` as `fsync` followed by a flush of the drive's cache, so every file handed on before it is durable after it. Plain `fsync` on a Mac needs a call std does not expose and the workspace forbids unsafe code, so `pneuma-vault` takes `rustix`'s safe `fsync` on Apple targets only, the one new dependency, already in the lock as `tempfile`'s (foundation 4.3's list gains it). The key file keeps two full flushes, not one: a drive may write what it holds in any order, so a rename handed on with only `fsync` could reach the disk before the file's bytes and leave `keys` unreadable after a power loss, and a commit could reach it before the rename and leave committed records whose data keys are lost. The log's own full flush after the commit stays, as the owner said. A batch therefore makes three full flushes in all, whatever its blobs, where it made 3n + 3. A retry hands every blob record's folder and `blobs/` on again, even for a blob an earlier try wrote, since a stop after `BlobWritten` leaves files whose folders were never handed on; when no data key is new there is no key file to flush, and `blobs/` takes the full flush. A stop or a power loss before the last full flush leaves at most blobs and data keys no entry names, which the start-up sweep removes (section 8.5).
83. **The index snapshot in pieces** (E54-T04; the owner's decisions of 2026-12-23 and 2026-12-24, `docs/decisions.md`). Reading 20 let index snapshots share `pneuma-snapshot/0`. The owner asked for a sealed form read in pieces under a new format id, for the exact index alone, and said to build it after seeing that it would save tens of megabytes of a load's peak and no more. Reading: the new id is `pneuma-snapshot/1`; the header keeps `/0`'s layout; the chaining is STREAM's with the `StreamBE32` nonce layout and nothing of this contract's own; a piece is 64 KiB, the size the audit named; the binding of section 11.1 moves from the end of the sealed body into every piece's AAD, so a snapshot bound to another open is refused at its first piece and before any row is decoded; a `/0` file under the role `exact-index` is stale and the index rebuilds. The map and other derived stores keep `/0`. The profile's list of file format ids holds each format's first id and is unchanged, as it was for `pneuma-keys/1` and `pneuma-anchor/2`; the design's table of versioned readers lists both snapshot ids.
