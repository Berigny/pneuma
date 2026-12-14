# E09-T02 · F6.2 50,000-record generator with the stated shape and per-push determinism

## Summary

**Role** engineer. **Target** the seeded 50,000-record vault generator in `pneuma-synth`, and the 2,000-record determinism check in the `rust` job. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E09-T01](E09-T01-similar-test-model.md).

## Tasks

1. Generate the vault from seed 193 through the real write path.
2. Give it foundation 3.3's shape: about one prompt per reply; sessions mostly of 2 to 10 turns, with a few of several hundred; log-normal reply lengths with a tail to about 150,000 characters; bursty periods; a share of empty replies; tool turns with JSON payloads.
3. Add a 2,000-record version to the `rust` job: two processes build it and answer a fixed query set, and the outputs are compared byte for byte.
4. Compare the generated vault's length, session and period statistics with the stated shape.

## Acceptance criteria

- [ ] RULE-09-04. Two runs in two processes give identical outputs.
- [ ] RULE-09-04. The generated vault's length, session and period statistics match the stated shape.
- [ ] RULE-09-04. Each push runs only the 2,000-record check.
- [ ] RULE-09-01. Zero unexplained mutants, and CI is green.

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

In progress, on 2026-12-14.

Built `pneuma-generated/0`, the generated vault of [synth.md](../../../../docs/contracts/synth.md), section 7. The Python reference `tools/ref/generated.py` is the first implementation of the plan and its shape, and `tools/make_synth_vectors.py` writes its cases P1-P10 to `spikes/vectors/synth/generated.json`. In `crates/pneuma-synth`, `generate.rs` draws the plan from one xorshift64* generator in integers only: sessions, turns, prompts, log-normal reply lengths in Q32 fixed point, empty replies, tool turns with JSON inputs, and bursty periods of turn slots. It gives each session's hook events with the batch time each close is read at, and the fixed query set. `Runner::deliver` plays the events through one capturer over the runner's vault, pushing each batch's reading to both clocks and refusing any event that writes against the plan. `shape.rs` reads the length, session and period statistics from a plan or from a vault's fact log and blobs, and holds the stated shape as eleven bounds. The binary `pneuma-synth-vault` builds a plan's vault, 50,000 records from seed 193 unless told otherwise, and writes its output. `tests/generated.rs` checks every vector case, the 50,000-record plan within every bound, the 2,000-record plan as a prefix of it, small vaults on both logs whose shapes equal their plans', and the binary's exits. In a release build it also runs the 2,000-record vault in two processes, compared byte for byte, and a test over the workflows shows that no push runs the 50,000-record vault. The readings, with question 23 at its default, are in `docs/decisions.md` (2026-12-14, "Readings of the generated vault"). Measured on a loaded Mac without syncs, the release build took 108 s for 2,000 records and 385 s for 4,000. `pneuma-state`'s fold derives every graded record again at each item, so the time grows at least as the square of the records, and the 50,000-record vault is not practical until the fold is incremental: an early sign for gate C, which E09-T03 records. The per-push check, two such builds at once, took 65 s of `cargo test --release` on this Mac under a load average of 30; it adds about that to each job that runs the release tests: `rust`, `stable` and `no-network`. In a debug build one 2,000-record build took 346 s, so the check runs in release builds only.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:record-generator"
context = "epic-09"
goal = "Generate the vault from seed 193 through the real write path with foundation 3.3's shape, and check on each push that two processes building the 2,000-record version give the same outputs."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-04-two-processes"
says = "Two processes build the 2,000-record vault from seed 193 and answer the fixed query set, and their outputs are the same bytes."
artifacts = [{ path = "docs/contracts/synth.md", section = "7.6 The output and the binary" }, { path = "crates/pneuma-synth/src/generate.rs" }, { path = "crates/pneuma-synth/src/runner.rs" }, { path = "crates/pneuma-synth/src/bin/pneuma-synth-vault.rs" }, { path = "crates/pneuma-synth/tests/generated.rs" }]
checks = [{ command = "cargo test --locked --release -p pneuma-synth --test generated", by = "local" }]
captured = []

[[claim]]
id = "rule-09-04-shape"
says = "The generated vault's length, session and period statistics match the stated shape: the 50,000-record plan from seed 193 keeps every bound, and a vault has its plan's statistics."
artifacts = [{ path = "docs/contracts/synth.md", section = "7.5 The shape" }, { path = "crates/pneuma-synth/src/shape.rs" }, { path = "tools/ref/generated.py" }, { path = "spikes/vectors/synth/generated.json" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test generated", by = "local" }, { command = "python3 -B tools/make_synth_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-09-04-each-push"
says = "Each push runs only the 2,000-record check."
artifacts = [{ path = "docs/contracts/synth.md", section = "7.7 Tests" }, { path = ".github/workflows/ci.yml" }, { path = "crates/pneuma-synth/tests/generated.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test generated each_push_runs_only_the_2000_record_check", by = "local" }]
captured = []

[[claim]]
id = "rule-09-01-mutants-and-ci"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/synth.md", section = "cargo-mutants" }, { path = ".cargo/mutants.toml" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }]
captured = []
```
