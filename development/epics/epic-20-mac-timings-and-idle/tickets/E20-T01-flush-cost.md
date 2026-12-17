# E20-T01 · Measure the full-flush cost on a Mac

## Summary

**Role** engineer. **Target** the cost per batch of `sync_durable` on the Mac, for the store's database and pneuma's own files, recorded in the Result. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md); inside this plan it is a root task (`no-deps-flush-cost`).

## Tasks

1. Build the vault tests and the capture-batch timing in release mode on the Mac.
2. Time capture batches with `sync_durable` after each `commit` on `store/log.db-wal`, and on every file pneuma writes, using the counting seam.
3. Time the same batches with the flush stubbed out by the seam, to give the cost of the flush alone.
4. Check on the Mac that `sync_durable` issues `F_FULLFSYNC`, and record how it was checked.
5. Record the cost per batch with median and p95, and put question 25's choice to the owner if the cost is too high.

## Acceptance criteria

- [x] RULE-20-02. Flush cost per batch recorded on the Mac.
- [x] RULE-20-02. No file of the four store crates or `evidence/` changes, and `pneuma-evidence`'s `provenance` test passes.
- [x] RULE-20-01. Medians and p95 come from release builds, with the macOS version and the revision.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
git diff --exit-code "$(git merge-base origin/main HEAD)" -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence
cargo test --locked -p pneuma-evidence --test provenance
cargo test --locked --release -p pneuma-vault
cargo build --locked --release -p pneuma-synth
```

Run the write timing as the `scale` job runs it ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)), once with the flush counted and once stubbed, and keep both outputs in the Result. Then `HENCE_AGENT=engineer hence task complete flush-cost development/epics/epic-20-mac-timings-and-idle/epic-20-mac-timings-and-idle.spl --agent engineer`.

## Notes

Question 25 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), and "The cost of full flushes on a Mac" in [foundation 11](../../../../docs/foundation.md#11-deferred). The `macos` job checks the build, not the disk.

F4.2a builds `sync_durable` behind a counting seam ([E07-T02](../../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md)). This ticket reads the seam; it adds no new write path.

How to confirm `F_FULLFSYNC` on the Mac is not set in the docs. One way is to count the flush calls the seam sees and compare the timing with and without them; record the way used ([finding 01](../findings/01-mac-timings.md)).

[AGENTS.md](../../../../AGENTS.md#the-evidence-store): the evidence store is the app's own and changes only through its tickets. A full-flush option in `pneuma-store` would be such a change, keeping every byte the store writes, and is the owner's choice.

## Result

Measured on 2026-12-17 on the owner's Mac, in release builds of `bda9eee` on the branch `e20-t01-flush-cost`, cut from main at `bcbb624`. No CI run has passed on it yet; the close cites one. The plan's `flush-cost` task is not completed here.

**The machine.** MacBook Pro (MacBookPro16,1): Intel Core i9-9880H at 2.30 GHz, 16 GiB. macOS 26.5.2 (25F84). The disk is the internal APPLE SSD AP1024N, 1 TB over PCI-Express, APFS, its data volume 94% full. rustc 1.100.1, the pin. The machine is shared, so each run started only when the 1-minute load average was below 2 and no cargo, rustc or cargo-mutants process ran. The load averages at the six starts were 1.90, 1.69, 1.60, 1.80, 1.96 and 1.61. When the third stubbed run started, a `pneuma-scan` process from another checkout was using one core; that run's times match the other two.

**How (tasks 1 to 3).** `pneuma-flush-cost` ([synth.md](../../../../docs/contracts/synth.md), section 9) builds the generated vault, seed 193 and 2,000 records, on `SqliteLog` through the runner's capturer. Its durability seam counts every sync and either flushes it with `sync_durable` and times the call, or stubs the flush out. It wrote 2,002 records in 408 capture batches. Each batch synced `store/log.db-wal` once after its `commit` (408 syncs) and the other files 3,291 times in all. Each blob makes three syncs (`blobs/` when its folder is new, the file, and its folder) and the key file two ([vault.md](../../../../docs/contracts/vault.md), section 8.1). That is 9 syncs per batch at the median, and 12 at p95 and at most. The binary ran three times each way, stubbed then flushed, each run in a new folder under a temporary directory that was deleted afterwards (8.7 MB each). The pinned Rust built it with `cargo build --locked --release -p pneuma-synth`. Each run's output is the one-line JSON of section 9; the table gives its numbers in milliseconds, rounded from its whole microseconds.

| Per capture batch, ms, median / p95 | Run 1 | Run 2 | Run 3 |
|---|---|---|---|
| Write, flush stubbed out | 22.1 / 62.5 | 21.6 / 61.4 | 23.0 / 64.1 |
| Write, flush on | 216.8 / 300.7 | 199.1 / 301.4 | 216.3 / 304.4 |
| `sync_durable`, all of the batch's syncs | 173.2 / 231.9 | 169.6 / 226.9 | 172.7 / 232.0 |
| `sync_durable` on `store/log.db-wal`, one sync | 18.9 / 19.9 | 18.6 / 22.8 | 18.9 / 19.7 |
| `sync_durable` on the blobs, their folders and the key file | 154.4 / 212.9 | 151.1 / 208.6 | 153.9 / 212.9 |
| Largest write, stubbed / on | 88.1 / 351.2 | 82.3 / 419.3 | 90.0 / 517.9 |
| Whole run, stubbed / on, s | 20.8 / 98.8 | 20.0 / 96.6 | 21.0 / 98.3 |

Each sync took about 19 ms on this disk, whichever file it flushed. The flush costs about 170 ms per batch at the median and 230 ms at p95, and it makes a capture batch about ten times slower: about 0.2 s at the median and 0.3 s at p95, against 22 ms and 62 ms stubbed out. The difference of the write medians, 178 to 195 ms, agrees with the flush times within the runs' spread. `store/log.db-wal`'s one sync is about 11% of the flush. The blobs' and the key file's eight are the rest.

**`F_FULLFSYNC` (task 4).** Three checks, of which only the first runs in CI:

1. `custody::sync_durable_is_a_full_flush_on_apple_and_fsync_on_linux` in `pneuma-vault` identifies the call from the error the system returns for files no drive holds. On this Mac `sync_durable` fails on `/dev/null` with ENODEV (19) and on a pipe with EBADF (9). Python's `os.fsync` here accepts `/dev/null` and fails on a pipe with EINVAL (22), and `fcntl.fcntl(fd, F_FULLFSYNC)` gives ENODEV and EBADF, so the call is an `fcntl`, not `fsync`. The `macos` job runs the test on every push (the step "The vault's tests"), and on Linux the test expects `fsync`'s EINVAL for both.
2. The disassembly: `otool -tV -p <File::sync_all's symbol> target/release/pneuma-flush-cost` at `bda9eee`. `std::fs::File::sync_all` shares its code with `sync_data` and passes 0x33 (51, `F_FULLFSYNC` in `<sys/fcntl.h>`) as the command to `_fcntl`, retrying on EINTR. It never falls back to `fsync`. This shows that the `fcntl` is `F_FULLFSYNC` and not another flush such as `F_BARRIERFSYNC`, which the first check cannot tell apart.
3. The timing: about 19 ms per sync even for a folder or a small key file. That fits a flush of the drive's whole cache, and supports the other two checks without proving anything by itself.

Tracing the system calls with `dtruss` would need the Mac's system integrity protection turned off, so it was not used (synth reading 37).

**Question 25 (task 5): the owner's decision.** By gate C's measures the cost is too high. Gate C allows the capture wait while an idle pass writes at most 250 ms at p95 ([foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c)). With the flush, a capture batch alone takes about 300 ms at p95 on this Mac, before any wait for an idle batch; without it, about 62 ms. Question 25 is therefore put to the owner, not chosen here. What the numbers say about each way:

- **Keep the default** (`sync_durable` on `store/log.db-wal` after each `commit`). Captures stay durable at about 0.2 to 0.3 s per batch, and gate C's capture-wait limit then needs an amendment on a Mac.
- **The alternative** (a full-flush option in `pneuma-store`, through a ticket that keeps the store's bytes). It replaces only `store/log.db-wal`'s sync, about 19 ms of the 170 ms, since SQLite would issue its own full flush at each commit. It would not bring a batch under the limit. What the option costs per commit is not measured here.
- **The vault's own syncs.** The other 150 ms are the vault's syncs of each blob, its folder and the key file (foundation 3.3, "Durable on macOS"). They are outside question 25 and outside the store. Fewer full flushes per batch, for example one at the end once the earlier writes are ordered, would change `pneuma-vault`'s durability rule. That needs the owner's decision and a ticket of its own.

The owner's choice goes in `docs/decisions.md` and cites this Result. Until then question 25's default stands.

**Not changed.** `git diff --exit-code bcbb624 -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence` is empty, and `pneuma-evidence`'s `provenance` test passes (2 of 2). The meter, its binary and its tests are in `pneuma-synth`, which is tests only, and the `F_FULLFSYNC` test is in `pneuma-vault`'s custody tests. The readings are synth readings 36 and 37 and `docs/decisions.md`, 2026-12-17, "Readings of the flush cost".

| Check | Outcome |
|---|---|
| `sw_vers -productVersion` | 26.5.2 |
| `git diff --exit-code bcbb624 -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence` | empty |
| `cargo test --locked -p pneuma-evidence --test provenance` | 2 passed |
| `cargo test --locked --release -p pneuma-vault` | pass, the new custody test included |
| `cargo build --locked --release -p pneuma-synth` | pass |
| `cargo test --locked --release -p pneuma-synth --test flush`; the same in debug | 9 passed each |
| `cargo test --workspace --locked`, debug | 1,318 passed, 2 ignored, 0 failed |
| `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `pneuma-scan` leak, primes, deletes, purity and deps; commits over `origin/main..HEAD` | no findings |
| `python3 -I tools/check_workflow.py` | pass |
| `spl_lint.py --root .` and `plan_walk.py --no-hence --offline --strict` on every plan | 40 plans, 0 errors; exit 0 |
| `cargo mutants --in-diff` over the change to `pneuma-synth`, `-j 2`: `flush.rs` and the binary against `--test flush`, `runner.rs` against the whole crate | 54 mutants: 53 caught, 1 unviable; 23 mutants: 10 caught, 13 unviable; none missed or timed out |

Not run here: the release tests of the whole workspace, `msrv` and `deny`, which CI runs.

Only the local runs support the timings and the disassembly (claims `rule-20-02-cost` and `rule-20-01-release`). The `F_FULLFSYNC` test, the flush tests and `provenance` run in CI's `macos` and `rust` jobs, which the close can cite.

## Closed

**Closed on 2026-12-17.** Put on main as `a0b10da` with no pull request, as the owner asked; main's CI run 49994969191 passed 10 of 10 jobs, and the record is pinned at that commit. The full-flush test and the meter's tests are cited from the `macos` and `rust` jobs; the timings themselves rest on the run on the owner's Mac recorded in the Result, so `rule-20-01-release` stays defeasibly warranted. The owner chose for question 25 to batch the vault's syncs ([decisions](../../../../docs/decisions.md), 2026-12-17). The plan's task `flush-cost` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:flush-cost"
context = "epic-20"
goal = "The cost per capture batch of sync_durable on store/log.db-wal after each commit, and on every file pneuma writes, is measured on the Mac in release builds with the flush counted and stubbed, F_FULLFSYNC is confirmed, and question 25 is put to the owner, with the store's crates unchanged."
commit = "a0b10da7658f680dd765fc65133992b1a4dcac94"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-20-02-cost"
says = "The flush cost per capture batch is recorded on the Mac, on store/log.db-wal and on the blobs, folders and key file, with the flush counted and stubbed out through the seam, and sync_durable is shown to issue F_FULLFSYNC there."
artifacts = [{ path = "crates/pneuma-synth/src/flush.rs", sha256 = "1696329c5000aa9dc7cb915b70aff373458c5aa7ad5ebfef5f4777267796b7a8" },
             { path = "crates/pneuma-synth/src/bin/pneuma-flush-cost.rs", sha256 = "969af20f9088d087ade3d3ae23623f2a2219da9c329963adeacedbf782e451c7" },
             { path = "crates/pneuma-synth/src/runner.rs", sha256 = "e731f664aad7c0fbf3ff5f204afa4fff22eb51ced5e78f66ba50932a15d70779" },
             { path = "crates/pneuma-synth/tests/flush.rs", sha256 = "1c2fc682db9c6ad3172285d6e2518cfd1716e634a0ecffd5504e7ad1d592327c" },
             { path = "crates/pneuma-vault/tests/custody.rs", sha256 = "053dc5537cad2ac4c4d2b56bb75a74c3ca2d081333be48abf07a60c8601e8c5a" },
             { path = "docs/contracts/synth.md", section = "9. The flush cost", sha256 = "3c546409c779aed624c50c83a78c081f809422c14ee850693990c4e018b79428" },
             { path = "docs/contracts/vault.md", section = "5.3 Tests", sha256 = "4c6842d56330a491984ad026e1805d0c294028fb4f33cf964102e38c84dc8b50" },
             { path = "development/epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md", section = "Result", sha256 = "29a61a4bf070b77bc895bd902c7143c490edfbd65cc2bad17c4fb971fdd4eadc" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test flush", by = "local" },
          { command = "cargo test --locked -p pneuma-vault --test custody sync_durable", by = "local" },
          { command = "target/release/pneuma-flush-cost --root <new folder> --flush off, then --flush on, three times each", by = "local" },
          { command = "otool -tV -p <File::sync_all's symbol> target/release/pneuma-flush-cost", by = "local" }]
captured = [{ run = "49994969191", job = "macos" }, { run = "49994969191", job = "rust" }]

[[claim]]
id = "rule-20-02-store-unchanged"
says = "No file of the four store crates or evidence/ changes, and pneuma-evidence's provenance test passes."
artifacts = [{ path = "crates/pneuma-evidence/tests/provenance.rs", sha256 = "ec2cb0224fe82db9598e2a96b9f172fbbf6dd95097a8f6f90e8850922c7a1946" },
             { path = "evidence/SHA256SUMS", sha256 = "4eed0e65c76af6156205e2824c609ebb40d9d667b4bccbe2d09f427ac6f8d638" }]
checks = [{ command = "git diff --exit-code bcbb624 -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence", by = "local" },
          { command = "cargo test --locked -p pneuma-evidence --test provenance", by = "local" }]
captured = [{ run = "49994969191", job = "rust" }]

[[claim]]
id = "rule-20-01-release"
says = "The medians and p95 come from release builds at the pinned Rust, with the macOS version, the machine, the load and the revision recorded."
artifacts = [{ path = "development/epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md", section = "Result", sha256 = "29a61a4bf070b77bc895bd902c7143c490edfbd65cc2bad17c4fb971fdd4eadc" },
             { path = "rust-toolchain.toml", sha256 = "30f620bf8acb906417a0ab713ed5ff94c509ee075aef720cca10bd98f5c5b5fc" }]
checks = [{ command = "cargo build --locked --release -p pneuma-synth", by = "local" },
          { command = "sw_vers; sysctl -n machdep.cpu.brand_string hw.memsize; uptime", by = "local" }]
captured = []
```
