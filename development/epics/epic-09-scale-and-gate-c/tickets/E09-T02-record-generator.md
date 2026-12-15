# E09-T02 · F6.2 50,000-record generator with the stated shape and per-push determinism

## Summary

**Role** engineer. **Target** the seeded 50,000-record vault generator in `pneuma-synth`, and the 2,000-record determinism check in the `rust` job. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E09-T01](E09-T01-similar-test-model.md).

## Tasks

1. Generate the vault from seed 193 through the real write path.
2. Give it foundation 3.3's shape: about one prompt per reply; sessions mostly of 2 to 10 turns, with a few of several hundred; log-normal reply lengths with a tail to about 150,000 characters; bursty periods; a share of empty replies; tool turns with JSON payloads.
3. Add a 2,000-record version to the `rust` job: two processes build it and answer a fixed query set, and the outputs are compared byte for byte.
4. Compare the generated vault's length, session and period statistics with the stated shape.

## Acceptance criteria

- [x] RULE-09-04. Two runs in two processes give identical outputs.
- [x] RULE-09-04. The generated vault's length, session and period statistics match the stated shape.
- [x] RULE-09-04. Each push runs only the 2,000-record check.
- [x] RULE-09-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo test --workspace --locked --release
cargo mutants -p pneuma-synth
```

The `rust` job runs the 2,000-record determinism scenario on every push ([foundation 4.5](../../../../docs/foundation.md#45-ci)). It never times.

## Notes

Step F6.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). "Synthetic vault shape" in [foundation 3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward), and the paragraph after the table in [5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c).

The shape follows aggregate counts, never text, and every word is a seeded pseudo-word. Test data is synthetic only ([AGENTS.md](../../../../AGENTS.md)).

Epic 07's handoff is taken from [E07-T99's Result](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md#result): the plan asserts `epic-07-handoff-accepted` on 2026-12-14, so this ticket builds on the scenario format, the pseudo-word generator and the runner of [E07-T08](../../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md) as merged in `e86bbd6`.

## Result

Done on 2026-12-15.

Built `pneuma-generated/0`, the generated vault of [synth.md](../../../../docs/contracts/synth.md), section 7. The Python reference `tools/ref/generated.py` is the first implementation of the plan and its shape, and `tools/make_synth_vectors.py` writes its cases P1-P10 to `spikes/vectors/synth/generated.json`. In `crates/pneuma-synth`, `generate.rs` draws the plan from one xorshift64* generator in integers only: sessions, turns, prompts, log-normal reply lengths in Q32 fixed point, empty replies, tool turns with JSON inputs, and bursty periods of turn slots. It gives each session's hook events with the batch time each close is read at, and the fixed query set. `Runner::deliver` plays the events through one capturer over the runner's vault, pushing each batch's reading to both clocks and refusing any event that writes against the plan. `shape.rs` reads the length, session and period statistics from a plan or from a vault's fact log and blobs, and holds the stated shape as eleven bounds. The binary `pneuma-synth-vault` builds a plan's vault, 50,000 records from seed 193 unless told otherwise, and writes its output. `tests/generated.rs` checks every vector case, the 50,000-record plan within every bound, the 2,000-record plan as a prefix of it, small vaults on both logs whose shapes equal their plans', and the binary's exits. In a release build it also runs the 2,000-record vault in two processes, compared byte for byte, and a test over the workflows shows that no push runs the 50,000-record vault. The readings, with question 23 at its default, are in `docs/decisions.md` (2026-12-14, "Readings of the generated vault"). Measured on a loaded Mac without syncs, the release build took 108 s for 2,000 records and 385 s for 4,000. `pneuma-state`'s fold derives every graded record again at each item, so the time grows at least as the square of the records, and the 50,000-record vault is not practical until the fold is incremental: an early sign for gate C, which E09-T03 records. The per-push check, two such builds at once, took 65 s of `cargo test --release` on this Mac under a load average of 30; it adds about that to each job that runs the release tests: `rust`, `stable` and `no-network`. In a debug build one 2,000-record build took 346 s, so the check runs in release builds only.

**Closed on 2026-12-15.** Merged in `af8fe89` from [pull request #19](https://github.com/Berigny/pneuma/pull/19), after main was merged into it in `7fe8a73` and `093e3f5`. CI run 49497417820 at `af8fe89` passed 10 of 10 jobs, and the pull request's mutants run 49491831382 passed. The record is pinned at that commit. The three RULE-09-04 claims cite the generated-vault tests from the `rust` job's report, which runs them in release too, with the report's sha256 pinned, and the shape claim also the `vectors` job; RULE-09-01 cites the `rust`, `vectors` and `scan` jobs whole. The 50,000-record vault was not built: the fold's cost grows at least with the square of the records, which E09-T03 takes up.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:record-generator"
context = "epic-09"
goal = "Generate the vault from seed 193 through the real write path with foundation 3.3's shape, and check on each push that two processes building the 2,000-record version give the same outputs."
commit = "af8fe896bf949186fcbcc47133e857c59ec9995a"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-04-two-processes"
says = "Two processes build the 2,000-record vault from seed 193 and answer the fixed query set, and their outputs are the same bytes."
artifacts = [{ path = "docs/contracts/synth.md", section = "7.6 The output and the binary", sha256 = "6374a333ce97a3dca4ad72e7599ed5db3923b2c1bf918ec622c89d3b371bfae5" }, { path = "crates/pneuma-synth/src/generate.rs", sha256 = "11e3ec14f1509e41a81d25341e7501fe1c5bca02808995f19d0b8dbc84876b7c" }, { path = "crates/pneuma-synth/src/runner.rs", sha256 = "b8121364784832e5255d3bf05ebeaf580c7917e88a0dceaf84db7a6fd6b01090" }, { path = "crates/pneuma-synth/src/bin/pneuma-synth-vault.rs", sha256 = "a7e4ed1e0dbab5820d13226c400c2eb271875331a0d7a9618924561962371b42" }, { path = "crates/pneuma-synth/tests/generated.rs", sha256 = "ab1db21c69016942fb91433cb03e7ec3c790b19563ff74a4c3f8542064289c58" }]
checks = [{ command = "cargo test --locked --release -p pneuma-synth --test generated", by = "local" }]
captured = [{ run = "49497417820", job = "rust", test = "pneuma-synth::generated::two_processes_build_the_2000_record_vault_byte_for_byte", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "rust", test = "pneuma-synth::generated::the_same_small_vault_on_both_logs_gives_the_same_output", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }]

[[claim]]
id = "rule-09-04-shape"
says = "The generated vault's length, session and period statistics match the stated shape: the 50,000-record plan from seed 193 keeps every bound, and a vault has its plan's statistics."
artifacts = [{ path = "docs/contracts/synth.md", section = "7.5 The shape", sha256 = "36f0b544965677180e672f0d1d01e4fcbe88217a729909b885631421b66a4711" }, { path = "crates/pneuma-synth/src/shape.rs", sha256 = "b1910cc403f0d1625cea997ab50f59ad23a77e4a8316e96d2e27bd2f2b55628d" }, { path = "tools/ref/generated.py", sha256 = "4f2775479ad8733e11adf9882829ba6b4ad7d0e52df805f50af650c3a2a03685" }, { path = "spikes/vectors/synth/generated.json", sha256 = "ea0f86ea6bc8d582ed8c7740f3d7cf3c23cacca4d7630059ff4c335a2059239a" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test generated", by = "local" }, { command = "python3 -B tools/make_synth_vectors.py --check", by = "local" }]
captured = [{ run = "49497417820", job = "rust", test = "pneuma-synth::generated::p7_the_50000_record_plan_keeps_the_stated_shape", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "rust", test = "pneuma-synth::generated::p6_the_2000_record_plan_turn_for_turn", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "rust", test = "pneuma-synth::generated::a_small_vault_on_mem_log_has_its_plan_s_shape", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "rust", test = "pneuma-synth::generated::a_small_vault_on_sqlite_log_has_its_plan_s_shape", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "rust", test = "pneuma-synth::generated::each_bound_fails_outside_its_range", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "rust", test = "pneuma-synth::generated::the_2000_record_plan_is_a_prefix_of_the_50000_record_plan", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }, { run = "49497417820", job = "vectors" }]

[[claim]]
id = "rule-09-04-each-push"
says = "Each push runs only the 2,000-record check."
artifacts = [{ path = "docs/contracts/synth.md", section = "7.7 Tests", sha256 = "7400e777acf118ddfd464ed3c29e6f0bcca20d506a67fb25fe5d9821540d1ccb" }, { path = ".github/workflows/ci.yml", sha256 = "048963d4c3e2a2bba12b16695379c5372cbe71a5f6e3f8a352b3b17b0a389497" }, { path = "crates/pneuma-synth/tests/generated.rs", sha256 = "ab1db21c69016942fb91433cb03e7ec3c790b19563ff74a4c3f8542064289c58" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test generated each_push_runs_only_the_2000_record_check", by = "local" }]
captured = [{ run = "49497417820", job = "rust", test = "pneuma-synth::generated::each_push_runs_only_the_2000_record_check", report = "d5d71b5308c8efc9ef0657ae4ad02bb1a478c0a438fe2c0d87daf898f483b27c" }]

[[claim]]
id = "rule-09-01-mutants-and-ci"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/synth.md", section = "cargo-mutants", sha256 = "b8d20efcc7eda97bbb28b5428dfab00603289f3690520b01aaf2a4cf58b09fd9" }, { path = ".cargo/mutants.toml", sha256 = "8443e4ee0706bf74ee4a35d958c0483dfae949b5de2d9d30af1302bec1410f41" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }]
captured = [{ run = "49497417820", job = "rust" }, { run = "49497417820", job = "vectors" }, { run = "49497417820", job = "scan" }]
```
