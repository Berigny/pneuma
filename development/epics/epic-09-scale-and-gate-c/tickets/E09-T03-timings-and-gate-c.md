# E09-T03 · F6.3 Timing binaries, scale job and gate C

## Summary

**Role** engineer. **Target** release timing binaries in `pneuma-synth`, the nightly `scale` job writing `timings.json`, and gate C's note in `docs/decisions.md`. **Depends on** [E09-T02](E09-T02-record-generator.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md).

## Tasks

1. Build a release timing binary for every measure of foundation 5.11 except the quote check: write, exact recall, full recount, capture wait during an idle batch, checkpoint, erase one, index load and rebuild, verify, brute-force similarity and memory.
2. Time the recount as a `pneuma-state` fold from scratch that writes its due events in batches, and the capture wait against a writer of 200-event batches.
3. Add the nightly and manual `scale` job, pinned like the other Rust jobs, writing `timings.json` with the median and p95 of each measure.
4. Keep the case of gate A's reading 54 in the job: many heads under one key, where the fate step's comparisons grow with their square.
5. Record gate C in `docs/decisions.md`, with the defaults of questions 11 and 23.

## Acceptance criteria

- [ ] RULE-09-05 and RULE-09-06. Gate C is recorded in docs/decisions.md.
- [ ] RULE-09-05. `timings.json` gives the median and p95 of each measure at 50,000 records, in release builds on the Linux runner.
- [ ] RULE-09-06. Every measure is within its limit, or within 3 times with the amendment recorded. Beyond 3 times, wider work stops until the owner picks the amendment.
- [ ] RULE-09-01. CI is green, and the defaults of questions 11 and 23 are recorded in `docs/decisions.md`.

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

Pending. Ticket verification not run.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:timings-and-gate-c"
context = "epic-09"
goal = "Time every measure of foundation 5.11 but the quote check in release builds on the Linux runner, in a nightly and manual scale job that writes timings.json, and record gate C with the defaults of questions 11 and 23."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-05-06-gate-c-recorded"
says = "Gate C is recorded in docs/decisions.md, from the scale run it cites."
artifacts = [{ path = "docs/decisions.md", section = "Gate C" }]
checks = [{ command = "gh run download <scale run> -n timings", by = "local" }]
captured = []

[[claim]]
id = "rule-09-05-timings"
says = "timings.json gives the median and p95 of each measure, at each size up to 50,000 records that the deadline reaches, in release builds on the Linux runner."
artifacts = [{ path = ".github/workflows/ci.yml" },
             { path = "docs/contracts/synth.md", section = "9. Timings" },
             { path = "docs/contracts/ci.md", section = "13. The scale job" },
             { path = "crates/pneuma-synth/src/timing/scale.rs" },
             { path = "crates/pneuma-synth/src/timing/measures.rs" },
             { path = "crates/pneuma-synth/tests/timing.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test timing", by = "local" },
          { command = "gh workflow run ci.yml --ref e09-t03-timings-gate-c -f scale=true", by = "local" }]
captured = []

[[claim]]
id = "rule-09-06-limits"
says = "Each measure is within its limit, or within 3 times with the amendment recorded; a measure beyond 3 times is recorded with the amendment options, and wider work stops until the owner picks one."
artifacts = [{ path = "docs/decisions.md", section = "Gate C" },
             { path = "crates/pneuma-synth/src/timing/fate.rs" }]
checks = [{ command = "gh run download <scale run> -n timings", by = "local" }]
captured = []

[[claim]]
id = "rule-09-01-ci-and-defaults"
says = "CI is green, and the defaults of questions 11 and 23 are recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Gate C" },
             { path = "tools/toolchain.py" },
             { path = ".cargo/mutants.toml" }]
checks = [{ command = "python3 -B tools/toolchain.py jobs", by = "local" },
          { command = "python3 -I tools/check_workflow.py", by = "local" },
          { command = "cargo test --workspace --locked", by = "local" }]
captured = []
```
