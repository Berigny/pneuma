# E03-T05 · F2.5 pneuma-grade crate

## Summary

**Role** engineer. **Target** `crates/pneuma-grade`: `Level`, `Counts`, `levels`, `product`, `display::score`, `Grade`, `counted_grade`, `Standing`, `final_grade` and `final_grade_without`, `tier`, `Windows`, `History`, `ticks`, `RecallState` and `recall_state`. **Depends on** [E03-T04](E03-T04-grades-contract.md) and [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md).

## Tasks

1. Write the crate in integers and exact fractions written as `n/d`, with no float.
2. Apply the standing set's `demoted` and `disputed` in `Standing`, without deciding the precedence again.
3. Read every T1-T22 vector, and add the properties: adding an item never lowers the counted grade, a standing supersession never raises the final grade, and the recall state is monotone in age.
4. Add `FinalStep::ALL` and `WindowRule::ALL` removal, and hand mutants for the decay windows.

## Acceptance criteria

- [ ] RULE-03-06. T1-T22 and the claims pass. Readings 1 to 8 recorded in docs/decisions.md.
- [ ] RULE-03-05. No floats.
- [ ] RULE-03-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-grade
cargo run --locked -p pneuma-scan -- purity
python3 -B tools/hand_mutants.py "a decay window moved by one"
cargo mutants -p pneuma-grade
```

## Notes

Step F2.5 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [grades crate contract](../../../../docs/contracts/grades.md), sections 1 to 10, gives the crate; its "Readings" hold 1 to 8.

Reading 6 is the owner's decision (`71efc6f`), in main since 2026-12-07; the merge `7af4f68` carried it into the F3 contracts ([finding 02](../findings/02-grade-readings.md)).

## Result

**Done** on 2026-12-07 and pushed.

- Commits `7786878` to `b56f6b1`.
- grades.md records cargo-mutants over `pneuma-grade`: 146 mutants, 127 caught, 19 unviable, none missed. The first run missed three, each `&&` to `||` in `intact_count`; a stronger claim test killed them and a rerun of the whole crate caught all three.
- F2.5 adds five hand mutants, a decay window moved by one, which `every_claim_holds` must fail.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F2, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
