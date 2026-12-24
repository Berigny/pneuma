# E48-T03 · Load the compact index's snapshot within Gate C's limits

## Record

```record
trace = "ticket-walk/0"
subject = "task:compact-snapshot"
context = "epic-48"
goal = "E09-T09's Result and second audit section 2.3. Load the compact index's snapshot within Gate C's limits."
commit = "ed47ad14095c57b1f99e9ad0a200196391c3ca0d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-03"
says = "The sealed snapshot of the compact index loads within 2 s and rebuilds within 60 s at 50,000 records, with peak memory during load reported and within the limit, and the open-time checks of E09-T09 unchanged."
artifacts = [
  { path = "crates/pneuma-recall/src/index/snapshot.rs", sha256 = "64bbd5c7f12a0644dd04cd63612d55db7ac70aee003a1126c3179cbc30da2b0e" },
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "03983bffaa93dbf11d0d40c4687182abd0d79254fe9095dae296c354769d3e80" },
  { path = "crates/pneuma-synth/src/timing/scale.rs", sha256 = "a3e68ea87b40f57f29491bca98366b519954cbf8910e6a57aa227bcd73b4333d" },
  { path = "crates/pneuma-vault/src/reads.rs", sha256 = "fd35d1c7f0e700c9e8b28faa44027150abb66e3830fc66c40afb71fb9b44ab21" },
  { path = "crates/pneuma-vault/src/hits.rs", sha256 = "ac1a337b03333879872f227d4a9deaf9fe86aa018f140af24a6e5cede90f4aee" },
  { path = "crates/pneuma-vault/src/sweep.rs", sha256 = "9ea942d43feed5fb84271307a076241c6b23c46c927ea77f956b353bd6f45d48" },
  { path = "crates/pneuma-vault/src/vault.rs", sha256 = "e0348edf217487900e87fb5831426bce9a374e09531885c6defe7adce8312612" },
  { path = "crates/pneuma-profile/src/log.rs", sha256 = "3f9061875ea7b6ca275a9ef164cf779bcb553a4c32e23b33f953e1e09f581df7" },
  { path = "crates/pneuma-profile/tests/api.rs", sha256 = "3eeb187d1c1b945d8f451a9fd652483ee40f7c0f7942e82875f6f5f4b1137a9b" },
  { path = "crates/pneuma-evidence/src/canon.rs", sha256 = "35e6336cf11860869824ad57a24f4297814cad1c58a568e995d609a73fa8778a" },
  { path = "crates/pneuma-evidence/src/object.rs", sha256 = "5c7cefe9ebfbaf6c2847156141cdac7b7788374cb6b9baa612f1ceca48448a7f" },
  { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "7b6fc429c1c8b3b9a7209ef560f6f177b4edb2ea92702b9e956e47ae07e7837a" },
  { path = "crates/pneuma-vault/src/pieces.rs", sha256 = "39f6b80a1eae0bd6d8c39e967c78d69fb72bb137ef2b2bcfb307a8bc5bed8019" },
  { path = "docs/decisions.md", section = "Five answers on the third audit's work", sha256 = "ba53d8f0dca90d2c825e3a3d7e66dbc460c9e9c60ee9c918f81dd97a0c072915" }
]
captured = [
  { run = "51460743861", job = "scale" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::reads::an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_matches_rebuild_and_thin_recall_on_a_checked_vault", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" }
]
```

## Summary

**Role** engineer. **Depends on** [E48-T01](E48-T01-record-handles.md).

**Origin** E09-T09's Result and second audit section 2.3. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Measure load time and peak memory during load in the `scale` job.
2. Only if the peak is over, read the snapshot in fixed chunks so ciphertext, plaintext and the built index are not all held at once.
3. Keep E09-T09's binding of the checked checkpoint, head, rule hashes and key inventory.

## Acceptance criteria

- [x] RULE-48-03. The sealed snapshot of the compact index loads within 2 s and rebuilds within 60 s at 50,000 records, with peak memory during load reported and within the limit, and the open-time checks of E09-T09 unchanged.

## Verification

```sh
hence query explain ready-compact-snapshot development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-vault an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Implemented on 2026-12-22, not yet closed: no CI run has passed on it, so the record stays unpinned.

**Where load time went.** Gate C's load sample is the vault's whole open, its checked root and tail included, then the snapshot's read, authentication and decode (synth contract, section 10.2). Timed in phases on the owner's Mac on the seed-193 vault of 8,000 records, a load took 2.43 s: 1.78 s reading the log, of which 0.87 s was the fact log sealing each record a second time; 0.15 s for the start-up sweep; 0.08 s reading and authenticating the snapshot; 0.2 s decoding it. So task 2's chunked read would not have helped, and the owner chose on 2026-12-22 to speed up the open while keeping every check.

**What changed.**

- `pneuma-profile`: `ReadItem::new` takes the item and the stored object that CER's check accepted under its id. It holds the item when the record's object equals that object less its `id`, but for the order of members, and gives the item back, whole, when it does not. Equal objects have the same canonical bytes, so the same id. A first version hashed the record's object instead; comparing saves that hash. `MemFactLog::push_read` takes a `ReadItem` and refuses the rest as `push` does. `push` seals the record again, repeating CER's object check and the profile check that the vault's read has already passed. The test `api::a_read_item_is_refused_and_taken_as_push_refuses_and_takes_it` runs every refusal case of T17 through both and compares the logs.
- `pneuma-vault`: each chunk of 1024 lines is read on up to eight threads, as many as the machine has cores. Each line's reading is its own: the entry parsed and hashed for the chain, CER's object check, the profile check, and the `ReadItem`. The readings are then applied one by one in log order, as before. The chain check takes the entry's hash from the reading.
- `pneuma-recall`: the snapshot's posting rows are decoded on up to eight threads against the held documents, then taken in the bytes' order. The order checks and refusals are those of the one-thread decode.
- `pneuma-vault`'s start-up sweep reads its listing of `blobs/` on a thread of its own while the log is read, and judges it after, as before.
- `pneuma-synth`: on Linux, the load measure reports `peak_resident_bytes` and `peak_added_bytes`. It resets `VmHWM` through `/proc/self/clear_refs` before each sample, outside the timer. The figures are report only.

The bytes of every file and record are unchanged. The workspace's 1,394 tests pass locally, with fmt and clippy clean.

Measured locally on the owner's Mac (x86_64, 16 cores), with `pneuma-time-index --runs 3` on the seed-193 vault of 8,000 records; these are checks and support nothing:

| Step | Load median |
|---|---|
| Before | 2.43 s |
| Fact log hashing once (`push_read`) | 1.77 s |
| And each chunk read on its cores | 1.23 s |
| And entry hashes in the parallel read | 1.01 s |
| And `ReadItem` made in the parallel read | 0.79 s |
| And the snapshot's rows decoded on its cores | 0.68 to 0.70 s |

| And objects compared rather than hashed, and the sweep's listing read beside the log | 0.58 to 0.59 s |

**First scale run** ([run 50939717874](https://github.com/Berigny/pneuma/actions/runs/50939717874), Linux, four cores, at `ea0a367`, before the last two changes): at 50,000 records the load's median was 2.54 s and its p95 2.61 s, down from 5.62 s, so still over 2 s. At 8,000 records the p95 was 0.44 s. Index memory was 96.0 MB and rebuild p95 2.28 s, both within their limits. A load's peak added 469 MB at 50,000 records and 89 MB at 8,000. No limit is set for memory during a load; this is over the indexes' 300 MB. The run failed also for two measures this ticket does not touch: recall's p95 at 50,000 was 54 ms against 50 ms, and capture wait was not measured.

With four threads, as on that runner, the 8,000-record load on the owner's Mac went from 0.88 s to 0.69 s with the last two changes, which puts 50,000 records near 2.0 s on Linux. A second scale run measures it.

**Second scale run** ([run 50949309485](https://github.com/Berigny/pneuma/actions/runs/50949309485), Linux, four cores, at `48ce562`, with both changes):

| Measure | 8,000 records | 50,000 records | Limit |
|---|---|---|---|
| Load, median | 0.29 s | 1.71 s | |
| Load, p95 | 0.30 s | 1.73 s | 2 s, within |
| Peak added during a load | 92 MB | 542 MB | none set |
| Peak resident during a load | 208 MB | 923 MB | none set |
| Index memory | 19.5 MB | 95.9 MB | 300 MB, within |
| Recall, p95 | 4.3 ms | 35.5 ms | 50 ms, within |

Every timed measure was within its limit at both sizes. The job failed only because capture wait was not measured at either size, which is E09-T03's gap, not this ticket's. Recall changed though this ticket does not touch it; the difference from the first run is the runner's. The peak added during a load is over the indexes' 300 MB, and no limit is set for it. A scale run supports nothing here: it is cited when the ticket closes only if the scale job passes.

**More margin (2026-12-22, after the first close attempt).** Codex's E09-T03 runs measured the 50,000-record load at p95 1.79 s, 2.28 s and 2.31 s, so the first pass was not reliably under 2 s. Profiled with four readers, as on CI's runner, the load at 50,000 records spent about half its time on the snapshot (decrypting 200 MB, decoding 573,627 posting rows and building their maps), and most of the rest checking each record. Four changes, keeping every check and every output byte:

- **The canonical form** (`pneuma-evidence`): an object's id is hashed without first copying the object to drop its `id`; strings are written in runs between escapes; a digest's hex comes from a table; and an integer below 2^53 is written as its digits, skipping the 800-digit tie check, which no such integer can need. The store's vectors pass, and a new test compares the integer path with the general one over 200,000 values and every power of two and ten near the bound.
- **The log read is pipelined**: one chunk's lines are read while the chunk before is checked, and a checked chunk is applied while the next is checked, still whole and in order. A new vault test reopens a log of more than two chunks and checks every record is held, in order, and verified.
- **Posting rows look their ids up by text** in a hash map of the held documents, rather than parsing each id first; every held id is in the form, so the outcome is the same. Each row's handles are trimmed to size by its reader, so the shrink after loading has nothing left to do.
- **Each scope's postings are built at once** from its run of rows, after checking the run's terms are in order, rather than inserted one by one.

| Load at 50,000 records, owner's Mac, four readers, five loads | Median | p95 |
|---|---|---|
| main at `0046407` | 3.24 to 3.40 s | 3.43 to 3.45 s |
| this change | 2.01 to 2.11 s | 2.06 to 2.79 s |

The 50,000-record figures on CI's Linux runner come from the scale job.

**The scale job passes (2026-12-22).** On this change at `b161c72`, the scale job concluded success at 8,000 and 50,000 records ([run 50997228538](https://github.com/Berigny/pneuma/actions/runs/50997228538)), the first run where every limit held, capture wait included. The two later commits on this branch change only how a decoded row's order is checked and how a string's escapes are split off, with the same output.

| 50,000 records, CI's Linux runner, four CPUs | Before this change | This change | Limit |
|---|---|---|---|
| Load, median | 1.71 s | 1.26 s | — |
| Load, p95 | 1.73 to 2.31 s | 1.27 s | 2 s |
| Peak added during a load | 542 MB | 427 MB | 512 MB, set below |
| Index memory | 95.9 MB | 95.3 MB | 300 MB |
| Recall, p95 | 35.5 ms | 33.5 ms | 50 ms |

**The load's memory limit.** The owner set it at 512 MB added at the peak ([decisions](../../../../docs/decisions.md), 2026-12-22). The scale job now judges a load's `peak_added_bytes` against it on Linux and fails past it, in an `index-load-peak` row of its table, so a passing scale job supports this criterion's memory part. Condition 2 below is met by that decision; condition 1 needs a passing scale job at the commit the record is pinned at.

**On main, not closed (2026-12-22).** The change was merged as `b85c2e5`, and main's CI passed on it ([run 50958340840](https://github.com/Berigny/pneuma/actions/runs/50958340840)). The record stays unpinned, by the owner's choice, until two conditions hold:

1. **A passing scale job.** The load and rebuild figures can be cited only from a `scale` job that concluded success, and that job fails while capture wait is not measured. Capture wait is E09-T03's ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)): repeating the 200-capture window on fresh copies of the vault would reach the 200 full batches its p95 needs. Then the job is rerun at 8,000 and 50,000 records on `main`.
2. **A limit for memory during a load.** The claim asks for peak memory during a load "within the limit", and none is set. The peak added was 542 MB at 50,000 records, over the indexes' 300 MB. The owner sets a limit, or amends the claim, in `docs/decisions.md`. If the limit is under 542 MB, task 2's chunked read comes back.

When both hold, the record is pinned at the commit of the passing scale run, citing its `scale` job and the `rust` job's tests of the open-time checks.

**Main scale evidence at `ed47ad1`.** The passing Linux scale job measured five snapshot loads and five rebuilds at 50,000 records. Load p95 was 0.856649 s, rebuild p95 was 1.884092 s, and peak memory added during a load was 104,345,600 bytes against the 256,000,000-byte limit adopted after Epic 54. These measurements use the compact snapshot sealed in pieces. The pin covers that implementation, and the earlier measurements above describe the earlier snapshot forms. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [E54-T04](../../epic-54-snapshot-in-pieces/tickets/E54-T04-sealed-pieces.md#result)

The same run's Rust report confirms the checkpoint, tail, rule and key binding test and the loaded-index comparison with rebuild and thin recall in debug and release. The macOS job was cancelled before running. A load above either limit, a refused snapshot treated as valid, or a change to the open-time binding would reopen the claim. Hence 0.7.0 was used through WSL. [Rust report](https://github.com/Berigny/pneuma/actions/runs/51460743861/artifacts/17719015438)
