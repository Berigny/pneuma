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
