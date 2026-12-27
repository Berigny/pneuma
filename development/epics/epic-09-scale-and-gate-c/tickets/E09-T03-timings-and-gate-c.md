# E09-T03 · F6.3 Timing binaries, scale job and gate C

## Summary

**Role** engineer. **Target** release timing binaries in `pneuma-synth`, the nightly `scale` job writing `timings.json`, and gate C's note in `docs/decisions.md`. **Depends on** [E09-T02](E09-T02-record-generator.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md), and on [E48-T99](../../epic-48-compact-index/tickets/E48-T99-finalise.md) for the compact index (planned 2026-12-21, after the 50,000-record run at `fa99c75` measured index memory at 441,995,264 bytes).

The scale rerun and final review also require [E09-T07](E09-T07-indexed-verification.md), [E09-T08](E09-T08-capture-contention.md) and [E09-T09](E09-T09-snapshot-load.md). Keep the original 200-event comparison. Report index load with the actual open-time check and index rebuild as separate measures. Reuse the [measurement findings](../findings/04-after-the-fold.md).

## Tasks

1. Build a release timing binary for every measure of foundation 5.11 except the quote check: write, exact recall, full recount, capture wait during an idle batch, checkpoint, erase one, index load and rebuild, verify, brute-force similarity and memory.
2. Time the recount as a `pneuma-state` fold from scratch that writes its due events in batches, and the capture wait against a writer of 200-event batches.
3. Add the nightly and manual `scale` job, pinned like the other Rust jobs, writing `timings.json` with the median and p95 of each measure.
4. Keep the case of gate A's reading 54 in the job: many heads under one key, where the fate step's comparisons grow with their square.
5. Record gate C in `docs/decisions.md`, with the defaults of questions 11 and 23.

## Acceptance criteria

- [x] RULE-09-05 and RULE-09-06. Gate C is recorded in docs/decisions.md.
- [x] RULE-09-05. `timings.json` gives the median and p95 of each measure at 50,000 records, in release builds on the Linux runner.
- [x] RULE-09-06. Every measure is within its limit, or within 3 times with the amendment recorded. Beyond 3 times, wider work stops until the owner picks the amendment.
- [x] RULE-09-01. CI is green, and the defaults of questions 11 and 23 are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo build --locked --release -p pneuma-synth
python3 -B tools/toolchain.py jobs
python3 -B tools/check_workflow.py
```

The `scale` job runs nightly and on demand on GitHub Actions; read `timings.json` from its artefact. `toolchain.py jobs` checks that the new job installs the pin. Once gate C's result is in `docs/decisions.md`, the reviewer records it on the owner's Mac with `hence task assert '(given gate-c-recorded)' "$P" --agent reviewer --task timings-and-gate-c`, where `P=development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl`. If a measure is outside its limit, the reviewer asserts `scale-limit-unproven` instead.

## Notes

Step F6.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). The measures are in [foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c), and gate C in [7.2](../../../../docs/foundation.md#72-gates).

F6.3 needs F6.2 and F5.4 ([E08-T05](../../epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md)), so gate B comes first. Handoffs are whole-epic, so the plan waits for E08-T99.

The [state crate contract](../../../../docs/contracts/state.md), reading 52: the fold keeps each write batch's evidence and each record's place whole between seqs, so one item builds at most one evidence batch and one place batch, but each item still costs time in proportion to the log. On one machine a synthetic log of 1,442 items took 2.26 s item by item; with each item's cost linear in the log, a 50,000-record log folded item by item would take about three quarters of an hour, far past gate C's 60 s. The timing of the full recount here decides whether the rest of the incremental fold or gate C's amendment follows.

Gate A's third recheck left reading 54's case to F6.3's scale job ([decisions](../../../../docs/decisions.md#gate-a)). The job becomes a pinned job when it lands ([ci.md](../../../../docs/contracts/ci.md#7-the-pinned-jobs)).

The same binaries run on a Mac in [E20-T02](../../epic-20-mac-timings-and-idle/tickets/E20-T02-mac-timings.md).

## Result

Built; gate C does not hold. Not closed: the reviewer records the outcome and the owner picks the amendment.

**What was built.**

- **The timing binaries.** In `crates/pneuma-synth/src/timing/`, `pneuma-time-write`, `-index`, `-recall`, `-verify`, `-memory`, `-checkpoint`, `-capture-wait`, `-recount`, `-erase`, `-similarity` and `-fate` cover every measure of foundation 5.11 but the quote check, with gate A's reading 54 kept as `-fate`.
- **How each measure is taken.** The recount is a `pneuma-state` fold from scratch that writes its due events in batches of 200. The capture wait is timed against a writer of idle batches of up to 200 events.
- **The driver.** `pneuma-time-scale` runs each measure in a process of its own at 2,000, 4,000, 8,000, 16,000 and 50,000 records, inside one deadline. It writes `timings.json` with each measure's median, p95, limit and verdict, and exits 3 when a limit does not hold ([synth.md](../../../../docs/contracts/synth.md), section 10, readings 38 to 44).
- **The `scale` job.** It is in `ci.yml`, nightly and by hand with `scale` set, pinned like the other Rust jobs: `scale` joins `PINNED`, and J33 checks it. It uploads `timings.json` as the artefact `timings` ([ci.md](../../../../docs/contracts/ci.md), section 13). A push or pull request skips it.
- **Tests.** `tests/timing.rs` runs every binary over 40- and 80-record vaults and checks the job's trigger. J51 now counts only test reports, since the job uploads another artefact.

**The run.** CI run 49943964682 at `639e3e4`, started by hand, ran on `ubuntu-latest` (`linux`, `x86_64`, 4 CPUs) for the driver's full 18,000 s. `timings.json`'s sha256 is `f607deb29756da20c4152a172a374100dd5c570f33054e3def6807749291e2ea`. Its numbers are in gate C's entry ([decisions](../../../../docs/decisions.md), 2026-12-17, "Gate C").

| Measure, at 8,000 records | Value | Limit | Verdict |
|---|---|---|---|
| verify | 817.51 s | 60 s | beyond 3 times |
| full recount | 1150.24 s | 60 s | beyond 3 times |
| capture wait, p95 | 35.09 s | 250 ms | beyond 3 times |
| recall, p95 | 5.3 ms | 50 ms | within |
| index rebuild, p95 | 346.6 ms | 60 s | within |
| erase, p95 | 637.5 ms | 5 s | within |
| memory of the indexes | 85.5 MB | 300 MB | within |

- **Similarity**, over 50,000 entries: p95 32.5 ms and 33.4 ms, with identical lists in the two runs.
- **16,000 records.** Writing the vault took 3952 s, and verification was killed at the deadline after 5515 s.
- **The fate cases.** Many heads under one key took 63.62 s at 8,000 heads, about four times per doubling.
- **Gate C.** Three measures are beyond 3 times their limits. By RULE-09-06, wider work stops until the owner picks the amendment. Gate C's entry lists the options: the incremental fold of state reading 52, incremental verification, question 11's SQLite index, or a smaller scope. It records question 11's default as standing and question 23's as taken.

**Not checked.**

- **Nothing at 50,000 records.** Except similarity, no measure ran at 50,000 records, so `timings.json` does not give the median and p95 of each measure at 50,000 records. The vault could not be built inside the job, so RULE-09-05's second criterion holds only at 2,000 to 16,000 records.
- **The index load from a snapshot.** It is not timed: no snapshot is written yet.
- **The nightly runs.** The cited run was started by hand, and no nightly run has run yet.
- **Workflow and rust-job tests on macOS.** The tools' tests `test_hand_mutants` J22 and `test_no_network` J1 fail on this Mac for reasons of the Mac's own: a `/private` path prefix, and no `unshare`. They pass in CI's `rust` job.
- **The cited run's commit.** `639e3e4` is earlier than the pull request's head. Between the two, only the driver's arguments to each measure, J51 and a table header changed; no measure's code changed.

### Capture-wait scale rerun

The scale driver runs 200 capture attempts per window. It keeps the original window for recount and erase, then repeats from copies of its starting checkpoint. The verdict uses the first 200 attempts in window order with receipts for a full 200-event idle batch. The 250 ms p95 limit and the complete-series requirement still apply.

All three Linux runs collected 200 qualifying samples at each size. Each window at a given size had the same starting sequence and entry hash. The selected series and percentiles below were checked against the per-attempt receipts and timings.

| Run | Records | Windows | Full batches observed | Full batches judged | Median | p95 | Capture-wait verdict |
|---|---:|---:|---:|---:|---:|---:|---|
| 50970714616 | 8,000 | 17 | 204 | 200 | 92.663 ms | 154.089 ms | within |
| 50970714616 | 50,000 | 3 | 279 | 200 | 161.262 ms | 466.114 ms | within 3 times |
| 50973371199 | 8,000 | 17 | 204 | 200 | 102.096 ms | 150.036 ms | within |
| 50973371199 | 50,000 | 3 | 279 | 200 | 183.547 ms | 204.886 ms | within |
| 50976151543 | 8,000 | 17 | 204 | 200 | 102.963 ms | 152.455 ms | within |
| 50976151543 | 50,000 | 3 | 279 | 200 | 186.012 ms | 203.044 ms | within |

- Run 50970714616 at `1314664` missed the capture-wait limit at 50,000 records. Of the selected samples, 32 exceeded 250 ms. The idle-write component alone was 275.177 ms p95. Vault creation took 330.35 s, compared with 237.84 s in run 50949309485. The other limited measures passed, including 50,000-record snapshot load at 1.787 s p95. The `timings.json` SHA-256 was `ac60b9b739ce7c4f19ba509446fa543c6aee19b20f7d0cbd59f880f875d78101`. [Scale job](https://github.com/Berigny/pneuma/actions/runs/50970714616/job/157355151646) · [Timings artifact](https://github.com/Berigny/pneuma/actions/runs/50970714616/artifacts/17510773968) · [Previous scale run](https://github.com/Berigny/pneuma/actions/runs/50949309485)
- Run 50973371199 at `1314664` passed capture-wait at both sizes. The scale job failed because the 50,000-record snapshot load was 2.283 s p95 against 2 s and recall was 56.319 ms p95 against 50 ms. Index memory was 96,100,352 bytes, within its 300,000,000-byte limit. The `timings.json` SHA-256 was `d36a4edb0164b4467df71f958202b06fe26b0dd5a99d18287dbfca889701ef3e`. [Scale job](https://github.com/Berigny/pneuma/actions/runs/50973371199/job/157363913881) · [Timings artifact](https://github.com/Berigny/pneuma/actions/runs/50973371199/artifacts/17512194209)
- Run 50976151543 at `f8d7741` passed capture-wait at both sizes and recall at 50,000 records (48.522 ms p95). The only missed limit was 50,000-record snapshot load at 2.312 s p95 from five loads. Peak memory added during load was 489,209,856 bytes, and index memory was 95,969,280 bytes. The `timings.json` SHA-256 was `8edfc28ca625ef71b7cdf4f47a1ae520f08d52e388d5bb30011c1683727296e8`. [Scale job](https://github.com/Berigny/pneuma/actions/runs/50976151543/job/157373011653) · [Timings artifact](https://github.com/Berigny/pneuma/actions/runs/50976151543/artifacts/17513428656)

The second run's Rust job exposed an assumption in the small snapshot test. A load can reuse resident pages and report zero added bytes. The test now checks that the two reported values imply a valid resident baseline. [Rust job](https://github.com/Berigny/pneuma/actions/runs/50973371199/job/157363913584)

A full passing scale run is still needed. The combined job's remaining miss is snapshot load. E48-T03 also needs the owner's decision on peak memory during load before it can close. [E48-T03](../../epic-48-compact-index/tickets/E48-T03-compact-snapshot.md#result)

### Passing scale job on main

Run 51460743861 at `ed47ad1` passed the Linux scale job at 8,000 and 50,000 records. The owner set a 256,000,000-byte limit for the peak a load adds. The exact index snapshot is now opened in pieces. This later result supersedes the snapshot-load miss in the preceding runs. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [E54-T04](../../epic-54-snapshot-in-pieces/tickets/E54-T04-sealed-pieces.md#result)

| Measure | 8,000 records | 50,000 records | Limit |
|---|---:|---:|---:|
| Capture wait, p95 over 200 full batches | 185.613 ms | 219.100 ms | 250 ms |
| Snapshot load, p95 | 0.144971 s | 0.856649 s | 2 s |
| Peak memory added during load | 15,532,032 bytes | 104,345,600 bytes | 256,000,000 bytes |
| Index rebuild, p95 | 0.236463 s | 1.884092 s | 60 s |
| Index memory | 19,763,200 bytes | 80,912,384 bytes | 300,000,000 bytes |
| Recall, p95 | 4.144 ms | 44.474 ms | 50 ms |
| Verification | 1.141750 s | 6.937712 s | 60 s |
| Full recount | 0.490948 s | 3.162319 s | 60 s |
| Erase, p95 | 0.603835 s | 2.854626 s | 5 s |

The timings archive covers the original 200-event comparison. The Rust job passed the replay and open-time tests. The macOS job was cancelled before it started, so the workflow's overall conclusion was failure. Main CI at `f3b4632` passed every job scheduled on the push. The tree changes between these revisions are the eleven ticket closures and their plan facts. [Timings archive](https://github.com/Berigny/pneuma/actions/runs/51460743861/artifacts/17717406618) · [Main CI](https://github.com/Berigny/pneuma/actions/runs/51470220182)

The reviewer still needs to accept E48-T99 before recording the Gate C outcome in the plan.

The 50,000-record handoff checks at `b6e3f58` matched all 200 replies from the loaded and rebuilt indexes. Timed recall was 68.121 ms and 60.124 ms p95 against 50 ms. The scale jobs failed on that limit. The equality check moved to its own on-demand test job, outside the scale workload. The preceding main run remains the passing measurement. [Run 51478012445](https://github.com/Berigny/pneuma/actions/runs/51478012445/job/159083413198) · [Run 51480975361](https://github.com/Berigny/pneuma/actions/runs/51480975361/job/159093188069)

The isolated exact-reply check passed at `1f82426`. The E48 finalisation record gives the comparison and the passing measurements together for the receiving reviewer. [Snapshot recall job](https://github.com/Berigny/pneuma/actions/runs/51483987420/job/159103216861) · [E48-T99](../../epic-48-compact-index/tickets/E48-T99-finalise.md#result)

### Gate C recheck after the Epic 48 handoff

The owner accepted Epic 48's handoff on 2026-12-25 ([decision](../../../../docs/decisions.md#epic-48s-handoff-accepted-for-gate-c)), and `epic-48-handoff-accepted` is in the plan. A fresh scale job then ran on main at `c855a64`, started by hand as run 51784271680. Every measure is within its limit at 2,000, 4,000, 8,000, 16,000 and 50,000 records. `timings.json`'s sha256 is `60bc762e897c5f4716bb0f8fd5b2caf616d428eb33c5d2d91fb81a6904b87f27`. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51784271680) · [Gate C](../../../../docs/decisions.md#gate-c)

| Measure at 50,000 records | Result | Limit |
|---|---:|---:|
| Recall, p95 | 41.309 ms | 50 ms |
| Capture wait, p95 over 200 full batches | 185.797 ms | 250 ms |
| Snapshot load, p95 | 1.074527 s | 2 s |
| Peak memory added during load | 91,222,016 bytes | 256,000,000 bytes |
| Index rebuild, p95 | 1.929902 s | 60 s |
| Index memory | 95,457,280 bytes | 300,000,000 bytes |
| Verification | 8.155160 s | 60 s |
| Full recount | 3.839110 s | 60 s |
| Erase, p95 | 2.814255 s | 5 s |

Gate C's section in `docs/decisions.md` now records that it holds on the Linux runner, with the defaults of questions 11 and 23. The run's macOS job was cancelled before a runner took it, so the workflow's overall conclusion was failure. Recall's margin is thin: 44.474 ms and 41.309 ms in the two runs of the scale job alone, and 68.121 ms and 60.124 ms in the two runs that also compared replies in the same job. The quote check is F7.1's. Mac timings are E20-T02's.

**Not closed here.** The record is unpinned. It is pinned, and `gate-c-recorded` asserted, at a commit whose own CI and scale job pass with this text in place.

### Closed at the commit that records Gate C

Run 51788461070 at `09c92d9`, started by hand on this ticket's branch, passed every job, the scale job and the macOS job included. That commit holds Gate C's recheck in `docs/decisions.md`, so the record is pinned there and cites the run's `scale` and `rust` jobs. `timings.json`'s sha256 is `1f2cf07ab7259743e15a8e1e4d33a1a60d049aa368a96325a50d759ea39922af`. No verdict in it is outside its limit at any size. [Run](https://github.com/Berigny/pneuma/actions/runs/51788461070)

| Measure at 50,000 records | Result | Limit |
|---|---:|---:|
| Recall, p95 | 30.694 ms | 50 ms |
| Capture wait, p95 over 200 full batches | 115.005 ms | 250 ms |
| Snapshot load, p95 | 0.780598 s | 2 s |
| Peak memory added during load | 88,809,472 bytes | 256,000,000 bytes |
| Index rebuild, p95 | 1.516090 s | 60 s |
| Index memory | 95,907,840 bytes | 300,000,000 bytes |
| Verification | 5.989351 s | 60 s |
| Full recount | 2.796437 s | 60 s |
| Erase, p95 | 2.229499 s | 5 s |

This is the third passing run of the scale job alone, after `ed47ad1` and `c855a64`. Recall's p95 in the three was 44.474 ms, 41.309 ms and 30.694 ms, so one shared runner moves it by a third. The two misses at `b6e3f58` stand as recorded. The pull request's own run on the same commit got no macOS runner. `gate-c-recorded` is asserted in the plan. Hence 0.7.0 on the owner's Mac.

**Not checked here.** The quote check, which is F7.1's. Timings on a Mac, which are E20-T02's. Reopen if a nightly scale job reports a measure outside its limit, or if Gate C's section changes.

### Subsequent nightly miss

The [new observation](../findings/10-recall-recheck.md) reopens the measurement. The original passing pin remains unchanged. The [following scale job](https://github.com/Berigny/pneuma/actions/runs/52083587487/job/161045776107) passed at 49.911 ms. Review both results before the receiving reviewer clears the scale condition.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:timings-and-gate-c"
context = "epic-09"
goal = "Time every measure of foundation 5.11 but the quote check in release builds on the Linux runner, in a nightly and manual scale job that writes timings.json, and record gate C with the defaults of questions 11 and 23."
commit = "09c92d999be58ada1d68f7a55cc16a37c8c9ab86"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-05-06-gate-c-recorded"
says = "Gate C is recorded in docs/decisions.md, from the scale run it cites."
artifacts = [{ path = "docs/decisions.md", section = "Gate C", sha256 = "e9603dab9d7e5abedbba0f5cdb580e03b28009a94e664f5f1255359ec63df062" }]
checks = [{ command = "gh run download 49943964682 -n timings", by = "local" }]
captured = [{ run = "51788461070", job = "scale" }]

[[claim]]
id = "rule-09-05-timings"
says = "timings.json gives the median and p95 of each measure, at each size up to 50,000 records that the deadline reaches, in release builds on the Linux runner."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "4e63d0be39d11dcdfe97e74225495e11b437b68e49757902f7c82e11d009f3b0" },
             { path = "docs/contracts/synth.md", section = "10. Timings", sha256 = "e46b40d08d57ec3597cad78f0371e5cb0f99def93a7b6a804451fe387f48372a" },
             { path = "docs/contracts/ci.md", section = "13. The scale job", sha256 = "7642f0227f436b0a007525b4112bf820eaa9c9566eea0b0aeb01c36501d5dd74" },
             { path = "crates/pneuma-synth/src/timing/scale.rs", sha256 = "a3e68ea87b40f57f29491bca98366b519954cbf8910e6a57aa227bcd73b4333d" },
             { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "91bcd2a6b8610ebc0df6e3dc4100cf8b058949d471ba8d344e248d05f3e7870e" },
             { path = "crates/pneuma-synth/src/timing/mod.rs", sha256 = "4082821387c72cad4a3c07eac446217ac625ffc6bbcb1865f9923791eb9f08cd" },
             { path = "crates/pneuma-synth/tests/timing.rs", sha256 = "864a273d93ac6f5f54641405f9f403519147bf17e50dc298179394b68161f3c1" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test timing", by = "local" },
          { command = "gh workflow run ci.yml --ref e09-t03-timings-gate-c -f scale=true", by = "local" }]
captured = [{ run = "51788461070", job = "scale" }]

[[claim]]
id = "rule-09-06-limits"
says = "Each measure is within its limit, or within 3 times with the amendment recorded; a measure beyond 3 times is recorded with the amendment options, and wider work stops until the owner picks one."
artifacts = [{ path = "docs/decisions.md", section = "Gate C", sha256 = "e9603dab9d7e5abedbba0f5cdb580e03b28009a94e664f5f1255359ec63df062" },
             { path = "crates/pneuma-synth/src/timing/fate.rs", sha256 = "8618917dbfeb35475dc532dcbd93a4e193f4fb9d84609d92cb181b7a97fc6706" }]
checks = [{ command = "gh run download 49943964682 -n timings", by = "local" }]
captured = [{ run = "51788461070", job = "scale" }]

[[claim]]
id = "rule-09-01-ci-and-defaults"
says = "CI is green, and the defaults of questions 11 and 23 are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Gate C", sha256 = "e9603dab9d7e5abedbba0f5cdb580e03b28009a94e664f5f1255359ec63df062" },
             { path = "tools/toolchain.py", sha256 = "7d81a1094c988c914262b02235251ad2b308564c7f734c27ae83fabc83ba1fa6" },
             { path = ".cargo/mutants.toml", sha256 = "22a7257fa313d650b24cb3334aeaf313a2adf6966eb52cc41dd352c547c9b997" }]
checks = [{ command = "python3 -B tools/toolchain.py jobs", by = "local" },
          { command = "python3 -I tools/check_workflow.py", by = "local" },
          { command = "cargo test --workspace --locked", by = "local" }]
captured = [{ run = "51788461070", job = "rust" }, { run = "51788461070", job = "scale" }]
```
