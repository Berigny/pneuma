# E02-T05 · F1.4 pneuma-rules: random cross-check, properties and mutants

## Summary

**Role** engineer. **Target** `crates/pneuma-rules/tests/random.rs` and `props.rs`, the hand-mutant entries for the vector sets, and the crate's cargo-mutants record. **Depends on** [E02-T04](E02-T04-stages-and-trace.md) and [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md).

## Tasks

1. Cross-check all 2,000 cases of `random.json` against the Python answers.
2. Write the three properties: conflicting defaults never both held, adding an outranking pair never turns a held atom undecided, and every held atom has a why.
3. Add hand mutants: a default made fixed, a reversed outranking, a widened conflict key and a parameter moved by one.
4. Run cargo-mutants over the crate and record the result.

## Acceptance criteria

- [ ] RULE-02-03. All 2,000 random cases agree with Python byte for byte.
- [ ] RULE-02-03. The three properties hold.
- [ ] RULE-02-01. Zero unexplained mutants. Every hand mutant fails its named case.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked --release -p pneuma-rules --test random --test props
python3 -B tools/hand_mutants.py --check
python3 -B tools/hand_mutants.py
cargo mutants -p pneuma-rules
```

## Notes

Step F1.4 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [reason crate contract](../../../../docs/contracts/reason.md), section 4.8 and "Mutants", records the properties and runs.

The second property is narrower than foundation 5.2 states it: see [finding 02](../findings/02-outranking-property.md) and [decisions](../../../../docs/decisions.md#a-property-the-plan-states-too-broadly).

## Result

**Done** on 2026-12-06 and pushed.

- Commits `f3bfab1` to `2d2fa8d`.
- reason.md records cargo-mutants over the whole crate: 753 mutants, none missed and none timed out. `props.rs` checks the properties on every set of `random.json`: 1,851 runs that conclude and 34,981 runs with a pair added.
- ci.md records `hand_mutants.py` on F1.4's list: the sample and the rule engine's four entries killed, each by its own case.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:random-cross-check"
context = "epic-02"
goal = "The Rust engine agrees with the Python reference on every random case, and the order properties hold."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-03-random-agree"
says = "All 2,000 random cases agree with Python byte for byte."
artifacts = [{ path = "crates/pneuma-rules/tests/random.rs", sha256 = "d171ee887297c0398fbbbc6169ec4720807e60edebb2dd86785310bac5f93646" }]
checks = [{ command = "cargo test --locked --release -p pneuma-rules --test random --test props", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-02-03-properties"
says = "The three properties hold."
artifacts = [{ path = "crates/pneuma-rules/tests/props.rs", sha256 = "b5937591ad6baabcdeedd35b543604270cc5ac9ca7f7957de1fec2c3a4e1c9ad" }, { path = "docs/contracts/reason.md", section = "4.8 Properties", sha256 = "763b0709ff59a3d88997fc68c4aeccf43fd2b2b53ccff7578d428a0d65688035" }]
checks = [{ command = "cargo test --locked --release -p pneuma-rules --test random --test props", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-02-01-mutants"
says = "Zero unexplained mutants. Every hand mutant fails its named case."
artifacts = [{ path = "tools/hand_mutants.toml", sha256 = "64a74c548edea5476b6862483f74d3f37b754ffbbf58d8749717d94329cc2744" }, { path = "docs/contracts/reason.md", section = "cargo-mutants", sha256 = "25021168a82d1941c887bdb2d21f539a971672c3dc5708c3903a7ce349adacc2" }]
checks = [{ command = "python3 -B tools/hand_mutants.py --check", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }, { command = "cargo mutants -p pneuma-rules", by = "local" }]
captured = []
```
