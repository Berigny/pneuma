# Vault: contract

This contract fixes the vault of design 6 ("Writing", "Erasure") and foundation section 3.3's `pneuma-vault`. Part 1, written for step F4.1, fixes the cipher, the blob format `pneuma-blob/0`, the key file `pneuma-keys/0`, the seams for keys, entropy and durable writes, and key custody across a change of generation. Later parts append their own sections after section 6: part 2 (F4.2a and F4.2b) the writes, batches, the idempotency map and reads; part 3 (F5) erasure, recovery, checkpoints and the anchor file. Each part adds its cases after the last id here. Part 2's first half, written for step F4.2a, is sections 7 and 8: init and open over a CER log, rule-set records, write batches, batch times, the durable sync after each commit, the start-up sweep, fault points and retries. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design section 6 ("Writing", "Erasure"); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (mutants), 3.2 (dependencies and the delete guard), 3.3 (`pneuma-vault`: the blob, the key file, recovery's public key and the seams), 4.3 (the pinned crates), 5.8 (the crate's tests) and 7.1 (F4.1); [profile.md](profile.md) section 9, for the idempotency key the blob carries and the keyed witness hash it leaves to this step; [scan.md](scan.md) section 12, for the delete guard. RFC 8439 section 2.8.2 and draft-irtf-cfrg-xchacha-03 appendix A.3.1 for the AEAD vectors. Ayva `deploy/ubuntu/appdeploy/tests/test_e55_t29_seal_custody.py:78`, `:97` and `:112` for the shape of the custody tests, and Ayva `packages/evidence/dss_evidence/activity_peo.py:31` for the minimum key length, as foundation 3.3 cites them; no Ayva code is used. No CER code is used in part 1.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_vault_vectors.py` | The generator. Before it writes anything it checks the Python cipher against the published vectors, seals every blob and key-file vector from its seed, opens each back and parses its layout, and gives every refusal its code. `--check` fails when a committed file differs from a fresh run, a case id below has no vector case, or "Conformance" lists other error codes than `tools/ref/vault.py`. There are no checks against CER (`--cer`). |
| `tools/ref/xchacha.py` | A Python ChaCha20, HChaCha20 and Poly1305 and their two AEADs, standard library only, for the vectors (section 1.2). |
| `tools/ref/vault.py` | The layouts: the seeded stream, the blob's plaintext and file, the key file's body and file, the witness and content hashes, and `ERRORS`. Standard library only, sealing through `tools/ref/xchacha.py`. |
| `spikes/vectors/vault/aead.json` | V1-V6: the published vectors, and refusals of an altered tag, an altered AAD and keys of 31 and 33 bytes. |
| `spikes/vectors/vault/blob.json` | V7-V20 and V39: three blobs sealed from seeds, and the refusals of section 3.4. |
| `spikes/vectors/vault/keys.json` | V21-V38: two key files created from seeds and the next generation of one, and the refusals of section 4.4. |
| `crates/pneuma-vault/` | The crate: an impure crate, since it writes files and reads the system's randomness. |
| `crates/pneuma-vault/tests/vectors.rs` | Every vector case through the crate. |
| `crates/pneuma-vault/tests/custody.rs` | The custody, key-store and durability tests of sections 5 and 6. |
| `crates/pneuma-vault/tests/props.rs` | Round trips of both formats with `proptest`. |
| `crates/pneuma-vault/src/vault.rs`, `ledger.rs`, `gate.rs`, `sweep.rs` | Part 2: the vault and its batches, the two CER logs, the batch clock, and the start-up sweep. |
| `crates/pneuma-vault/tests/writes.rs` | The init, open, rule-set, batch, duplicate, stale-heads, sweep, fault-point, retry and durability tests of sections 7.4 and 8.7. |
| `crates/pneuma-vault/tests/clock.rs` | The batch-time tests of section 8.7. |
| `crates/pneuma-vault/tests/common/writes.rs` | Synthetic records, rule sets and seams for the write tests. |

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
| `create_keys` | the KEK (32), then `KeyFile::create`, then `KeyFile::seal` |
| `rotate` | the new KEK (32), then `KeyFile::next`, then `KeyFile::seal` |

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

## 4. The key file `pneuma-keys/0`

### 4.1 The file and its body

| Bytes | What |
|---|---|
| 13 | the format id, `pneuma-keys/0` |
| 1 | zero |
| 8 | the generation, big-endian |
| 24 | the outer nonce |
| the rest | the body sealed under the generation's KEK, with its tag; the AAD is the 22 bytes before the nonce |

| Body bytes | What |
|---|---|
| 32 | the recovery public key (foundation 3.3; used from F5.5) |
| 72 each | the witness, id, term and snapshot keys, each wrapped, in that order |
| 4 | the count of data keys, big-endian |
| 88 each | each data key: its blob id (16), then its wrap, by strictly ascending blob id |

A wrap is a nonce (24) and the key sealed under the KEK with its tag (48). Its AAD is the format id, a zero byte, the generation (8), the role (`witness`, `id`, `term`, `snapshot` or `data`), a zero byte, and for a data key its blob id. So each wrapped key names its format, generation, role and blob in its AAD, as foundation 3.3 asks, and the outer seal covers the recovery public key and which keys the file holds (reading 5).

### 4.2 Generations

`KeyFile::create` gives generation 1, with no data keys. `KeyFile::next` gives the next generation, with the same keys but a fresh snapshot key, as foundation 3.3's erasure step 2 asks; after the largest generation, `generation-overflow`.

### 4.3 Opening

`KeyFile::open(file, generation, KEK)` checks, in order: the format id and zero byte (`bad-format`); at least the least key file, 386 bytes (`bad-layout`); the header's generation (`wrong-generation`); the outer tag (`open-failed`); the body's length against its count, and its blob ids strictly ascending (`bad-layout`); then each wrap's tag, the named keys first (`open-failed`). `KeyFile::generation_of` reads the header alone, with the first two checks.

### 4.4 Tests

- **V21-V23.** A new file with no data keys, which is what `create_keys` writes; a new file with three data keys, given out of order and written in order; and the next generation of that file with one data key dropped, which is what `rotate` writes. Each reproduced from its seed (the KEK, every key, the body and the file) and opened back.
- **V24-V38.** Another KEK, an altered body byte, an altered named wrap, wraps whose blob ids are exchanged, a body sealed for another generation: `open-failed`; a generation-2 file read as generation 1: `wrong-generation`; another format id: `bad-format`; files of 45 and 385 bytes, data keys out of order, a blob id twice, a trailing byte, a count one short: `bad-layout`; KEKs of 31 and 33 bytes: `short-key` and `long-key`.
- `props.rs`: any key file round-trips under its KEK and generation.

## 5. The seams

### 5.1 The key store

`KeyStore` keeps each generation's KEK outside the vault folder: `generations`, `get`, `put`, `delete`, and `current`, the newest generation and its key (`no-generation` when there is none). Every store keeps the custody rules (foundation 5.8, "Custody"):

- `put` refuses a generation not after the newest held (`stale-generation`), and a third generation (`third-generation`), so no store ever holds more than two;
- `delete` refuses the newest generation (`delete-newest`), so a store that holds a key never loses its last; a generation not held is already deleted.

`MemKeyStore` holds keys in memory. `FileKeyStore` holds each as a file `kek-<generation>` of 32 bytes, readable by its owner only, in a folder of its own. `FileKeyStore::open(dir, backups, durable)` refuses (`under-backup`) a folder that is, or lies under, any backup path it is given, compared after symbolic links are resolved; the vault folder is always one of them (reading 6). Its `delete` is the one removal in part 1, marked `DELETE-OK` with its reason ([scan.md](scan.md), section 12). The system keychain waits for the app.

### 5.2 Durable writes

`sync_durable(f)` is `File::sync_all`, which issues `F_FULLFSYNC` on Apple targets and `fsync` on Linux (foundation 3.3; question 25). Every sync goes through the `Durable` seam, given the file and its path, so tests count and order them; `SyncDurable` is the real one. Every file the vault writes in part 1, the key file and a file store's KEK, is written to `.<name>.tmp` in its folder, synced, renamed over `<name>`, and the folder synced: two syncs per write, the file's then the folder's. A rename on its own, as at the end of a change, syncs the folder once.

### 5.3 Tests

- Each custody rule of a store, on both stores; a file store under a backup path, at it, through a symbolic link, and beside it; a store's KEK files and their mode; a store reopened sees its generations.
- The durability seam records the temporary file's sync before the folder's, for the key file and a KEK. With a memory store, `create_keys` makes two syncs and `rotate` three; a file store's `put` adds two.

## 6. Custody

### 6.1 Files and steps

The vault folder holds `keys`, the key file, and during a change `keys.next`. `create_keys` refuses (`exists`) when the store holds a generation or the folder a key file; otherwise it draws the KEK, writes `keys`, then puts the KEK (reading 7). `open_keys` opens the file of the store's newest generation, `keys.next` if a change has put its key and `keys` otherwise; `missing` when there is no key file, `wrong-generation` when neither is of that generation.

`rotate` changes generation n to n + 1, after `resume` finishes any change a crash cut short, in four steps, a fault point after each:

| Step | What | Store holds | Key files |
|---|---|---|---|
| `NextWritten` | `keys.next` written: generation n + 1 under a new KEK | n | `keys` (n), `keys.next` (n + 1) |
| `KekPut` | the new KEK put | n, n + 1 | the same |
| `OldDeleted` | KEK n deleted: the change has ended | n + 1 | the same |
| `Renamed` | `keys.next` renamed over `keys` | n + 1 | `keys` (n + 1) |

Until KEK n is deleted it still opens `keys`, its own file; no point holds more than two generations or two key files. The recovery copy of each new KEK (F5.5) is written between `KekPut` and `OldDeleted`. `rotate` lets its caller change the next generation's data keys, as an erasure removes one (F5).

`resume`: with two generations held, the next file was written before its key was put, so it deletes the older key; then it renames a `keys.next` of the newest generation over `keys`. A `keys.next` whose key was never put is left for the next change to overwrite.

### 6.2 Tests

| Test | What it checks |
|---|---|
| `custody::at_most_two_generations_at_every_step` | After a fault at each step, and after `resume`, the store holds one or two generations and the folder one or two key files, and both stores refuse a third. |
| `custody::the_previous_key_opens_its_file_until_the_change_ends` | After a fault at `NextWritten` and at `KekPut`, KEK n opens `keys` as generation n; after `OldDeleted`, KEK n is gone. |
| `custody::a_fault_at_each_step_leaves_keys_that_open` | After a fault at each step, `open_keys` gives generation n before `KekPut` and n + 1 from it, with the edited data keys; after `resume` it opens the same generation, and a second `rotate` runs to the next and leaves one generation and `keys` alone. |
| `custody::no_key_under_a_backup_path` | A file store under, at, or linked into the vault folder is refused; after a create and two rotations with the store beside the folder, no file under the folder holds any KEK or any unwrapped key. |
| `custody::short_keys_are_refused` | Keys of 0, 16 and 31 bytes give `short-key` from `Key::new`, and a KEK file of 31 bytes from a file store. A key file cannot hold a short key: each wrap is 72 bytes, so the key it opens to is 32. |

## 7. Init and open

Part 2 begins here, written for step F4.2a: the vault over a CER log, its rule-set records and its write batches (section 8). Its sources are foundation 3.3 (`pneuma-vault`: "Layout", "Init and open", "One batch per capture", "Durable on macOS", "Retries", "Start-up sweep", "Seams"), 5.8 ("Batches", "Rule-set records", "Durability seam", "Fault points", "Retries"), 7.1 (F4.2a) and 12 (questions 25 and 28); [state.md](state.md), reading 1; and CER at the pinned commit, used unchanged: `commit` and `append_if_heads` (CER `crates/evidence-store/src/api.rs:506`, `:521`), its batch rules (`api.rs:36-60`), `MemLog` (`mem.rs:34`), `SqliteLog::init` and `::open` (`sqlite/mod.rs:238`, `:286`) and the clock rules (`crates/evidence-log/src/clock.rs:74-79`).

### 7.1 The layout and init

The vault folder holds `keys` (section 6), `store/`, which holds CER's files only, and `blobs/`, which holds one folder per blob record, named by the 64 hex digits of its record id, holding that record's one blob file, named by its blob id (section 3.2; reading 9). `blob_folder(dir, record)` names the folder.

`Vault::init(dir, seams, clock, name, signer, recovery, rules)`, in order:

1. `exists` unless `store/` is absent, empty, or holds only what a killed CER init leaves (`LOCK`, `log.db.init` and its `-journal`, `-wal` and `-shm`), which CER's init takes over.
2. The key file: the one an init cut short left, when the key store opens it; when the key store holds no key, a new generation 1, written over any key file there, which can seal nothing since the vault has no log (reading 15). A key store that holds a key with no key file is `missing`.
3. `store/` and `blobs/`, each made if absent; the vault folder synced once if either was.
4. The log, through `Ledger::create`: `SqliteLog::init` in `store/`, or `MemLog::init`, which leaves `store/` empty. CER reads the batch clock once for its genesis (section 8.3).
5. The start-up of section 7.2, which writes every rule set as its record.

A cut at any step leaves a folder that `init` takes over, or, once the log exists, one that `open` finishes.

### 7.2 Open and start-up

`Vault::open(dir, seams, clock, rules)` refuses `foreign-file` when `store/` holds any name but `log.db`, `log.db-wal`, `log.db-shm` and `LOCK`, then opens the log through `Ledger::open` (`SqliteLog::open`; a log in memory cannot be opened from its folder, so `MemLog` gives `store: S_NOT_A_STORE`). `Vault::reopen(rules)` closes the writer and opens the same log again, with the same seams and batch clock (`MemLog::reopen` for a log in memory, which keeps its clock; reading 13).

Then the start-up, in order: `resume` finishes a change of generation a crash cut short (section 6.1); the key file opens; the last batch's `received_at` is read from the log's last entry; the sweep of section 8.5 runs; and the rule-set records of section 7.3 are written.

### 7.3 Rule-set records

The vault takes the rule-set records from its caller, as a function of a read seq and its `received_at` (`RuleRecords`, which `pneuma_decide::Shipped::records` is), so the vault does not depend on the rule engine (reading 14). At each start-up it calls it with the log's head seq and the last batch's `received_at`, and writes, in one batch, every record whose set the log holds under no record of the same hash: the log holds a set's hash when one of the heads of the set's subject (`set`, the set id) in the rule-set lane is an object whose profile data names that hash. A rule-set record's `prev` is always empty, so every record of a set is a head of its subject. `init` therefore writes each shipped set once; an open writes nothing until a shipped set's hash changes, and then that set alone. A record of another kind, or one with no hash, is refused with `record`.

### 7.4 Tests

`tests/writes.rs`, each on `MemLog` and `SqliteLog` unless it names one:

| Test | What it checks |
|---|---|
| `writes::rule_sets_are_written_at_init_and_again_only_for_a_new_hash` | `init` writes the six shipped sets in one batch, after the genesis; a second open writes nothing; a decay set with `fade_out` moved is written at the next open, once, and the old hash stays held. |
| `writes::a_rule_set_record_that_is_not_one_is_refused` | A record of another kind, and a rule-set record with no hash: `record`. |
| `writes::init_needs_an_empty_store_and_open_its_files_only` | A foreign file in `store/`: `exists` from `init` on either log, `foreign-file` from `open` and `reopen`; what a killed CER init leaves is taken over; a store that exists: `exists`. |
| `writes::a_sqlite_vault_opens_again_from_its_folder_and_a_memory_one_cannot` | A `SqliteLog` vault opened from its folder keeps its log and keys and writes on; `MemLog` gives `store: S_NOT_A_STORE`. |
| `writes::init_takes_over_the_keys_an_init_cut_short_left` | A key file whose key the store holds is kept byte for byte; one whose key was never put is replaced by generation 1; a key with no key file: `missing`. |
| `writes::an_init_stopped_after_its_rule_sets_commit_opens` | An init stopped after its rule sets' batch commits opens from its folder with the six records and writes nothing. |

## 8. Batches

### 8.1 A capture

The caller builds each blob's plaintext with `Vault::plain` (a fresh salt, and the witness bytes hashed under the key file's witness key), builds its record with the plaintext's `content.hash`, and seals the blob once with `Vault::seal_blob`, so that a retry passes the same bytes (reading 10). `Vault::write_capture(&CaptureBatch { blobs, records })` then, in order:

1. Seals every record (`pneuma_profile::seal`; `record` when the profile refuses one).
2. Checks the blobs: every blob record of the batch has exactly one blob, which opens as its record's under its data key and whose plaintext's hash is its `content.hash`, and every blob is a blob record's; `blob-mismatch` otherwise.
3. Opens the batch past the last batch's `received_at` (section 8.3).
4. Writes each blob in its record's folder (the folder made and `blobs/` synced if it is new; the file to a temporary name, synced, renamed, the folder synced), with the retry rule of section 8.6.
5. Writes the key file again at its generation with the batch's data keys (`blob-differs` when a blob id already holds another key), unless it holds them all.
6. Commits the records, in batch order, as one CER `commit`: all or nothing.
7. Syncs `store/log.db-wal` (section 8.4).
8. Returns CER's receipts, one per record, in batch order.

A batch with no record writes nothing and reads no clock.

### 8.2 Events

`Vault::append_events(records)` is the same batch with no blob; a blob record in it is `blob-mismatch`. Each record whose kind replaces its `prev` goes in with `if_heads` its `prev`: its subject and lane must have exactly those heads (none for an empty `prev`), so a race, or an event read at a stale head, gives `store: S_STALE_HEADS` and fails the batch, never a fork. A record of a kind whose `prev` is always empty is appended with no comparison: it replaces nothing, so it cannot fork (reading 11). These are CER's `append_if_heads`, as one `commit`. A record the log already holds gets the original entry's receipt with `duplicate: true`, which is success: a deterministic event run again, alone or among new ones, writes nothing for itself. A batch of duplicates only writes nothing and leaves the last batch's time unchanged.

### 8.3 Batch times

CER truncates its clock's reading to the millisecond and gives a batch the last one's `received_at` when the reading is not past it (CER `crates/evidence-log/src/clock.rs:74-79`), and `pneuma-state` reads a run of equal times as one write batch ([state.md](state.md), reading 1). So the vault opens each batch itself (question 28's default): it reads its own clock until the reading, truncated to the millisecond, is past the last batch's `received_at`, pausing 1 ms (`CLOCK_PAUSE`) after each that is not, at most 100 readings (`CLOCK_READS`); then it keeps that reading, and the clock it gave CER returns it, once, to the commit that follows. When no reading passes, the batch is refused with `clock-behind` before anything is written (reading 12). The last batch's time is read from the log at start-up and moved by each batch that writes a new entry. Init's genesis takes the first reading.

### 8.4 Durable after commit

After each `commit` and before any receipt is returned, the vault opens `store/log.db-wal` read-only and calls `sync_durable` on it through the `Durable` seam (foundation 3.3, "Durable on macOS"; question 25's default, `docs/decisions.md`, 2026-12-13): on Apple targets `File::sync_all` issues `F_FULLFSYNC`, which flushes the drive's cache, the pages SQLite has handed to the system included, since CER's writer sets no full-flush pragma and CER stays unchanged. A log in memory has no file to flush, so `Ledger::wal` names none and nothing is synced after its commit (reading 13). Every other write of part 2, a blob, a blob's folder and the key file, goes through the same seam: a capture of two blobs syncs nine times on `SqliteLog` (three per blob, two for the key file, then the log), the log last.

### 8.5 The start-up sweep

At every start-up, `init`'s included, `sweep` reads `blobs/`: a record folder whose record the log does not hold is an orphan from a crash before `commit`, and is removed with its files; in a held record's folder, any file that is not a blob file (a cut write's temporary file) is removed. Each removed folder syncs `blobs/`, and a folder that lost a file is synced. An entry whose name is not 64 lowercase hex digits is not a record folder and is left. The data keys of the blobs removed are then dropped from the key file, written again at its generation (reading 17). The sweep is in `crates/pneuma-vault/src/sweep.rs`, which `pneuma-scan deletes` does not read ([scan.md](scan.md), section 12); its removals carry `DELETE-OK` with their reasons all the same.

### 8.6 Fault points and retries

`FaultPoint::batch(step)` is called after each `BatchStep`, in order: `BlobWritten` (after each blob), `KeysWritten`, `Committed` and `Synced`; an error stops the batch there, as a crash would. Rule-set and event batches have no blob, so they reach only the last two. A stop before `Committed` leaves orphan blobs and data keys, which the next start-up sweeps; a stop after it leaves a committed batch.

A retry that finds a blob already written for its record succeeds only if the bytes are identical, and writes nothing for it; another blob in the record's folder, or other bytes under its name, give `blob-differs` (foundation 3.3, "Retries"; Ayva `packages/evidence/dss_evidence/activity_ledger.py:55-70`). So the same batch run again after any stop succeeds: before `Committed` it writes what is missing, after it CER gives every record's receipt as a duplicate.

### 8.7 Tests

`tests/writes.rs` and `tests/clock.rs`, each on `MemLog` and `SqliteLog` unless it names one:

| Test | What it checks |
|---|---|
| `writes::a_capture_is_one_batch_with_its_blobs_and_data_keys` | A prompt, a turn and a witness: one receipt each, consecutive seqs, one `received_at`; each blob in its record's folder, opening under the key file's data key. |
| `writes::a_batch_is_all_or_nothing_whichever_item_is_refused` | A batch whose first, second or third item alone is stale writes nothing and moves no time; a capture whose last item is refused writes no entry, and its blobs and data keys are swept at the next open. |
| `writes::a_deterministic_event_run_again_is_a_duplicate_and_success` | The same events again: success, `duplicate: true`, the original seqs and times, the head unchanged; a capture's witness run again beside a new event is a duplicate and the new one is written. |
| `writes::stale_heads_give_s_stale_heads_never_a_fork` | A setting replacing one already replaced, and a first setting of a scope that has one: `store: S_STALE_HEADS`, nothing written; the change of the current head is written; two witnesses of one record are not compared. |
| `writes::a_blob_belongs_to_its_record_in_its_batch` | A blob record with no blob, a blob with no record, two records' blobs exchanged, a blob over another plaintext, a blob given twice: `blob-mismatch`; a record the profile refuses: `record`; empty batches write nothing. |
| `writes::a_fault_at_each_step_of_a_batch_leaves_a_vault_that_opens_and_verifies` | A stop at each `BatchStep`, then a reopen: `verify_log`, and on `SqliteLog` `verify_store`, report nothing; before `Committed` no blob or data key is left, after it each blob opens; the same batch again succeeds, as duplicates with only the log synced once committed. |
| `writes::a_crash_at_each_step_leaves_a_sqlite_vault_that_opens_from_its_folder` | The same, with the writer dropped and the vault opened from its folder. |
| `writes::the_start_up_sweep_removes_orphan_blobs_and_their_data_keys` | Orphans from a stop after `KeysWritten` and a temporary file beside a live blob are removed, with the orphans' data keys; folders that are not a record's are left; the syncs are counted. |
| `writes::retries_succeed_only_on_identical_bytes` | After a stop, the same batch writes only what is missing; a blob sealed again for its record, a blob file altered on disk, and a blob id under another data key: `blob-differs`; a key that does not open its blob: `blob-mismatch`; identical bytes: success. |
| `writes::sync_durable_runs_after_every_commit_and_before_any_receipt` | On `SqliteLog`: the write-ahead log is synced once per batch, init's rule sets and duplicates included, as the last sync before the receipts, when a fresh reader already sees the batch's last seq; a refused batch, and an open that writes nothing, sync nothing. |
| `writes::a_memory_log_syncs_its_blobs_and_key_file_only` | On `MemLog`: a capture's syncs are its blobs' and the key file's, the key file's folder last; init syncs the vault folder only when it makes a folder. |
| `writes::blob_folders_are_named_by_their_record` | Each blob's folder is `blobs/` and its record id's hex digits. |
| `writes::a_store_that_is_not_a_folder_is_refused` | A file named `store`: `io`, never taken for an empty store. |
| `writes::a_folder_the_system_refuses_is_an_io_error` | On Unix, a vault folder that cannot be written and a blob folder that cannot be listed: `io` with the system's kind. A process the permissions do not bind, such as root, skips the check. |
| `clock::no_two_batches_share_a_received_at_under_a_clock_that_repeats_steps_back_or_moves_too_little` | Under a `ScriptClock` that repeats a reading, steps back twice, moves half a millisecond, and reads in the last batch's millisecond with more digits, seven batches get seven increasing times, each the first reading past the last, and every reading is used. |
| `clock::a_batch_whose_clock_never_passes_the_last_is_refused_and_writes_nothing` | 100 readings at or behind the last batch's millisecond: `clock-behind` after at least 100 pauses, with no entry, blob or time written; the batch tried again writes at the next reading. |
| `clock::a_reopened_vault_opens_past_the_last_batch_in_its_log` | A `SqliteLog` vault opened from its folder reads the last batch's time from its log and waits past it. |
| `clock::a_batch_waits_at_most_100_readings_1_ms_apart` | `CLOCK_READS` and `CLOCK_PAUSE` are the numbers above. |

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
| Retries succeed only on identical bytes | `writes::retries_succeed_only_on_identical_bytes` and the retries after every fault point | Confirmed for blobs; exports and anchor files are part 3's |
| Under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at` | Section 8.7's `clock` tests | Confirmed |
| The orphan sweep removes a blob left by a crash before `commit` | `writes::the_start_up_sweep_removes_orphan_blobs_and_their_data_keys` and the fault-point tests | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/vault/` follows the envelope in [README.md](README.md). `aead.json`: `input` is `{aead, key, nonce, aad, plaintext}` to `{ciphertext, tag}`, or `{aead, key, nonce, aad, sealed}` to an error. `blob.json`: `{seed, witness_key, record, witness, idem_keys, redacted}` to `{salt, witness_hash, plaintext, content_hash, blob_id, data_key, nonce, file}`; `{file, blob_id, record, data_key}` or `{witness_key, witness}` to an error. `keys.json`: `{seed, recovery, data}` or, for V23, `{file, generation, kek, seed, drop}`, to `{generation, kek, witness_key, id_key, term_key, snapshot_key, recovery, data, body, file}`; `{file, generation, kek}` to an error.
- **Error codes.** `VaultError::ALL`, in this order: `short-key`, `long-key`, `bad-format`, `bad-layout`, `open-failed`, `wrong-blob`, `wrong-generation`, `generation-overflow`, `no-generation`, `third-generation`, `stale-generation`, `delete-newest`, `under-backup`, `exists`, `missing`, `entropy`, `io`, `clock-behind`, `blob-differs`, `blob-mismatch`, `record`, `foreign-file`, `store`.
  The generator passes the same list from `tools/ref/vault.py`, checks this line against it, and the crate's test checks it against `VaultError::ALL`. `io` carries the system's kind of error; no message carries a key, a path's contents or a blob's bytes.
  `clock-behind`, `blob-differs`, `blob-mismatch`, `record`, `foreign-file` and `store` are part 2's, and no vector carries them; `store` carries CER's code (`store: S_STALE_HEADS`), never CER's detail, which may name a path (reading 19).
- **Decimal members.** None beyond the envelope's: `generation` is a decimal string.
- **Byte for byte.** Every sealed file, body, plaintext, key, id, nonce and hash is compared as bytes; the content hash as its text.
- **Carried as text or hex.** Witness and redacted bytes and the published plaintext are `utf8_hex` carriers; everything else that is bytes is plain lowercase hex. The keys are synthetic, drawn from seeds that are SHA-256 of fixed labels.

## Ablation

None. Part 1 has no rule-like part: its formats are layouts, which the vectors fix byte for byte, and each custody check is one comparison that cargo-mutants removes and a test of section 6.2 kills. Part 2 has none either: its guards are comparisons and orders, which cargo-mutants and the hand list below change. Part 3's erasure steps add rows here with `ErasureStep::ALL` (foundation 5.1).

## Mutants

### Hand list

Changes that cargo-mutants cannot make: each of part 1's drops a part of an AAD, and the vectors must fail; part 2's change the batch clock's comparison at the millisecond and its pause.

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-vault/src/blob.rs` | the record id in the blob's AAD | dropped | `vectors::blob_vectors_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/keyfile.rs` | the blob id in a data wrap's AAD | dropped | `vectors::new_key_files_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/keyfile.rs` | the role's name in a wrap's AAD | dropped | `vectors::new_key_files_reproduce_from_their_seed` |
| `crates/pneuma-vault/src/gate.rs` | a reading cut to the millisecond before it is compared with the last batch's | compared whole | `clock::no_two_batches_share_a_received_at_under_a_clock_that_repeats_steps_back_or_moves_too_little` |
| `crates/pneuma-vault/src/gate.rs` | the pause of `CLOCK_PAUSE` after a reading that is not past the last batch's | no pause | `clock::a_batch_whose_clock_never_passes_the_last_is_refused_and_writes_nothing` |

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

## How this was checked

- `python3 tools/make_vault_vectors.py --check` checks the Python cipher against V1 and V2, seals V7-V9 and V21-V23 from their seeds, opens and parses each back, and gives every refusal its code; it runs in under a second.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools` runs `test_xchacha.py` (RFC 8439 section 2.8.2, the draft's sections 2.2.1 and A.3.1) and `test_vault.py` (the layouts and their refusals).
- `cargo test --locked -p pneuma-vault` reproduces every vector from its seed and checks every refusal, and runs the custody, store, durability and property tests; the `macos` job runs them on Apple's path.
- `cargo test --locked -p pneuma-vault --test writes --test clock` runs part 2's tests on `MemLog` and `SqliteLog`, in temporary folders, with synthetic records only.
- `cargo run -p pneuma-scan -- deletes` passes: the sweep's removals are in `sweep.rs`, with `DELETE-OK` and their reasons.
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
15. **Init after an init cut short.** Reading 7 leaves a key file whose KEK was never put to part 2, and CER takes over what a killed init of its own leaves. Reading: `init` writes the key file, then the folders, then the log, then the rule sets. A key file the key store opens is kept; when the store holds no key, the vault has no log and so no record sealed under any key file there, and `init` writes generation 1 over it. `store/` may hold what a killed CER init leaves, which CER removes. A cut after the log is finished by `open`, which writes the missing rule sets.
16. **CER's files only.** Foundation 3.3 says `store/` holds CER's files only. Reading: `open` refuses `foreign-file` for any other name in it, and `init` refuses `exists` for anything but what a killed CER init leaves; `MemLog` leaves it empty.
17. **What the sweep removes.** Foundation 3.3 deletes "a blob no record names". Reading: the folder of a record the log does not hold, with its files, and in a held record's folder only the temporary files a cut write leaves; then the removed blobs' data keys are dropped from the key file at its own generation. This is not an erasure: nothing an orphan sealed ever reached the log, so no tombstone is written and the key file's generation does not change.
18. **The key file per batch.** A capture's data key must be in the key file before its record is committed, or a crash between would leave a record whose blob nothing opens. Reading: the key file is written again at its generation, under the same KEK with fresh nonces, after the batch's blobs and before its `commit`, and only when it lacks one of the batch's data keys; the generation changes only in a change of section 6.
19. **CER's refusals.** CER's errors carry a detail that may name a path. Reading: every CER error is `store`, carrying CER's code (`S_STALE_HEADS`, `S_NOT_A_STORE`, `S_IO`), so no message carries a path, a key or a blob's bytes.

## Done when

- `python3 tools/make_vault_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- `cargo test --locked -p pneuma-vault` passes, the custody tests included.
- Every hand mutant fails its test.
- `cargo mutants -p pneuma-vault` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- `cargo run -p pneuma-scan -- deletes` passes.
- Every reading has a default.
