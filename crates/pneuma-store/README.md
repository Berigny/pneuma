# pneuma-store

> **Provenance.** This crate is a copy of `evidence-store` from CER (<https://github.com/Berigny/CER_CENTR>), Apache License 2.0, at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`, taken into the app on 2026-12-16 (design section 1; Epic 43). It has been changed since: the crate and its use paths are renamed, the test vectors are read from `evidence/test-vectors/`, its removals carry their marks (one moved to a line of its own for it), its root denies the float lint, its manifest names SQLite at `=0.43`, as the dependency rules ask, and takes the app's lints but for `unwrap_used`, with `unsafe_code` denied rather than forbidden and allowed, with its reason, only on the five blocks that call `libc` (Epic 43, E43-T03; `tests/unsafe_code.rs` checks it). For the mutants bar (Epic 43, E43-T01) it has three more test hook points, `lease:exists`, `place:checked` and `import:built`, each a call that does nothing outside the crate's own tests (`src/hook.rs`), and `import` names both options of its fold, with the values it took before. The record formats and their bytes are unchanged. CER's notice is in the repository's `NOTICE`. The text below is CER's README, with names and paths made the app's; CER's spec and design documents it cites, `spec/store-0.md` and `docs/m1-store-spec.md`, were not copied (Epic 43, finding 01).

The store/0 library (CER `spec/store-0.md`): an append-only log of evidence/0 objects and attestations in one SQLite file, with the store's own position (`seq`) and received time for every entry, hash-chained entries and signed checkpoints over an RFC 9162 Merkle tree.

- **The writer**, `SqliteLog`: creates a store (`init`) or opens one, appends objects and attestation lines through the intake rules, with compare-and-set on a subject's heads, and writes signed checkpoints. Each call is one transaction.
- **The reader**, `SqliteReader`: reads a store without the lease, in one snapshot when asked, while a writer appends.
- **Export and import**: the portable form, a `manifest.json` and canonical JSON Lines segment files (segments/0). An export verifies offline.
- **Verification**: `verify_store` checks a live store (its lines, and the tables and triggers beside them), `verify_export_dir` an export, and `verify_log` any log; each returns a store-report/0 with every finding.
- **Proofs**: `inclusion` and `consistency` proofs against the log's tree.
- `MemLog`, an in-memory reference log that writes the same lines as `SqliteLog`, used in tests.

The formats and the export verifier are pure and live in [`pneuma-log`](../pneuma-log/). This crate adds the clock, the store key, storage and files.

## A store on disk

```
<store>/
  log.db            the log, an SQLite database in WAL mode (SQLite keeps log.db-wal and log.db-shm beside it)
  LOCK              the writer's lease; its text ("pid <pid>", "epoch <n>") is for diagnostics only
  log.db.init       only while init builds the store, or after an init that was killed
```

`log.db` holds the entries, the objects and attestations they carry, and two projections written in the same transaction: the heads of each subject and lane, and the checkpoints. Triggers refuse UPDATE and DELETE on the log tables. `init` builds the store under another name and renames it to `log.db` when it is complete, so `log.db` only ever names a complete store. Export and import do the same with their target directory. Seed files are never kept in the store. The store must be on a local disk.

**Lease.** A writer holds an OS file lock on `LOCK` (`File::try_lock`) from the moment it opens the store until it is dropped. Another writer, in this process or another, gets `S_LOCKED` at once and does not wait. The operating system releases the lock when the process ends, even when it is killed, so there is nothing to clean up. Readers take no lease. A reader whose user does not own `log.db` (another user, a member of its group, or root) creates no file in the store: with no writer open it reads `log.db` as an immutable file, and otherwise through the writer's own `log.db-wal` and `log.db-shm`.

**Epoch.** Every writer has an epoch: 1 for the writer `init` returns, and one more each time `SqliteLog::open` takes the lease, which it records before it appends anything. Every entry carries its writer's epoch, and verification reports an entry whose epoch is lower than the one before it (`S_EPOCH_REGRESSION`). `import` sets the epoch to the highest in the export, so the next writer appends above it.

## Example

```rust
use std::path::Path;

use pneuma_log::VerifyOptions;
use pneuma_store::{verify_store, LogWrite, SeedSigner, SqliteLog, StoreError, SystemClock};

fn main() -> Result<(), StoreError> {
    // The public test key: for tests only.
    let signer = SeedSigner::from_file(Path::new("evidence/test-vectors/keys/store-demo.seed"))?;
    let dir = Path::new("demo-store"); // absent or empty

    let mut log = SqliteLog::init(dir, "demo", &signer, Box::new(SystemClock))?;
    let object = std::fs::read("evidence/test-vectors/objects/001-create-inline/object.json")?;
    let receipt = log.append(&object)?;
    println!("seq {}: {}", receipt.seq, receipt.entry_hash);
    let checkpoint = log.checkpoint(&signer)?;
    println!("checkpoint of size {}: root {}", checkpoint.size, checkpoint.root);
    drop(log); // closes the store and releases the lease

    let report = verify_store(dir, VerifyOptions::default())?;
    println!("ok: {}", report.ok());
    Ok(())
}
```

Run from the repository root, it prints `seq 3: sha256:…`, `checkpoint of size 3: root sha256:…` and `ok: true`. An object refused at intake is `StoreError::Rejected`, with its code; nothing of its transaction is written.

## More

- The writer's rules (transactions, the clock, batches, creating a store, checkpoints, epochs, errors) are in the rustdoc of [`src/api.rs`](src/api.rs): `cargo doc -p pneuma-store --no-deps`, then open `target/doc/pneuma_store/api/index.html`.
- The formats, intake, verification order and codes: CER `spec/store-0.md`. The design and the acceptance tests: CER `docs/m1-store-spec.md`, sections 7 and 11.
- Tests: `cargo test -p pneuma-store` runs the contract suite against `MemLog` and `SqliteLog`, the SQLite-only, lease and killed-init tests, a property test (`PROPTEST_CASES` sets its cases, 256 by default), and the replay of every valid export case byte for byte.
- Mutants (Epic 43, E43-T01): `tests/surface.rs` and new cases in the unit tests kill the mutants CER's tests missed, and the unit tests start with `a_bound_stops_a_run_that_hangs`, which fails a run that passes 120 seconds (`docs/contracts/ci.md`, reading 54). `.cargo/mutants.toml` excludes as equivalent, each with its reason: `|` made `^` among open flags (in `read_bounded`, import's `build` and `settle_and_place`, `SqliteLog::open`, `connect_reader`, `frozen`, init's `build` and `open_lock`); `|` made `&` once in `frozen` and once in `open_lock`; the versions of `has_other_links` and `still_named` for systems other than Unix; the `NotFound` guard in `claim_dir`; the `report.ok()` guard of `import` made false; and the arm of `rows_match` for an item row of the other kind. Three more, `give_to_store_owner` emptied or made to skip only for root and `owns` made always true, change only what the store does for root, so the mutants workflow runs them as root (reading 55). Finding 01 of Epic 43 gives the counts.
