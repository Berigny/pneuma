# E02-T04 · F1.3 pneuma-rules: stages, run, trace, why, why-not and limits

## Summary

**Role** engineer. **Target** `pneuma-rules`' stages, `run`, `Trace`, `Run::why`, `Run::why_not` and `RunError`. **Depends on** [E02-T03](E02-T03-rules-loader-and-checker.md) and [E02-T01](E02-T01-reason-contract.md).

## Tasks

1. Compute stages, and give one stage its semantics: overturn, fixed blocking, team outranking with transitive completion, and undecided.
2. End a run that passes a limit, or meets a fixed conflict, with `RunError::Limit` or `FixedConflict` and no partial result.
3. Record a trace, and answer why and why-not as views of it.
4. Run X1-X22 under every permutation of rules, facts, overturn conditions and outranking pairs (all up to 8 items, else 2,000 seeded).

## Acceptance criteria

- [ ] RULE-02-03. X1-X22 hold under every permutation, or 2,000 seeded ones.
- [ ] RULE-02-06. A limit gives an error and no conclusions. Why-not exists only as a view of the trace.
- [ ] RULE-02-01. Zero unexplained mutants in the lines this step changes, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-rules --test runs
cargo test --locked --release -p pneuma-rules --test runs
```

## Notes

Step F1.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [reason crate contract](../../../../docs/contracts/reason.md), sections 3 to 5, gives stages, runs, limits, why and why-not.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `a82ef75` to `54e4b14`.
- reason.md records cargo-mutants over the lines it changes: 163 mutants, 141 caught, 22 unviable, none missed. `runs.rs` checks that X11, X21, X21-held and X21-facts fail with their limit or clash and give no run.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:stages-and-trace"
context = "epic-02"
goal = "Runs go by stages with a trace, end with an error past a limit, and give why-not only as a view of the trace."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-03-permutations"
says = "X1-X22 hold under every permutation, or 2,000 seeded ones."
artifacts = [{ path = "crates/pneuma-rules/tests/runs.rs", sha256 = "ab73ef5a5755ec15cccbb14761ede64c66460d2e73dfa601b094696407e09c6c" }, { path = "docs/contracts/reason.md", section = "3. Stages", sha256 = "ccabbb684892e47754c58760d9be328bd05668eefbc8cf72c87ec030c8b2e514" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test runs", by = "local" }, { command = "cargo test --locked --release -p pneuma-rules --test runs", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-02-06-limits-and-why-not"
says = "A limit gives an error and no conclusions. Why-not exists only as a view of the trace."
artifacts = [{ path = "crates/pneuma-rules/src/run.rs", sha256 = "bf01ee6e81c5b8123b8c3e16e390a86d2ed8b479ff5ccc4fdbfff3ca28792452" }, { path = "crates/pneuma-rules/src/why.rs", sha256 = "d4691546e64dce0e4e380ea30a4a5213a2d16b379a82fe641ce300b51c9e951d" }, { path = "docs/contracts/reason.md", section = "4.5 Limits and errors", sha256 = "a31a0633bcd23d7c98b8803483ade7cd781a27fdb5aef90eb8cc654855f2e7bf" }, { path = "docs/contracts/reason.md", section = "5.2 Why not", sha256 = "cd6ee918eff6afc74877c00eba39ca9feb17697c510efc094ffb089ff1a27d18" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test runs", by = "local" }, { command = "cargo test --locked --release -p pneuma-rules --test runs", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-01-mutants"
says = "Zero unexplained mutants in the lines this step changes, and CI is green."
artifacts = [{ path = "docs/contracts/reason.md", section = "cargo-mutants", sha256 = "25021168a82d1941c887bdb2d21f539a971672c3dc5708c3903a7ce349adacc2" }]
captured = []
```
