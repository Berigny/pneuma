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
