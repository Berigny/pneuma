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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:grade-crate"
context = "epic-03"
goal = "pneuma-grade passes every grade case and claim with no floats."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-03-06-cases"
says = "T1-T22 and the claims pass. Readings 1 to 8 recorded in docs/decisions.md."
artifacts = [{ path = "crates/pneuma-grade/tests/vectors.rs", sha256 = "f3e9f02c909c05ed7bde972f28020d311dc7ed0630958bcda30a37c5e7ceea3a" }, { path = "crates/pneuma-grade/tests/contract.rs", sha256 = "12ade84f5d7bafd71866e8a5855d85c2da8d51fb8175b9c1d75aab199feb4fbc" }, { path = "docs/decisions.md", sha256 = "a6efc0a22361ffd7d0e0ed6467f35333f0f22f3bb8e40067fe5562469713670d" }]
checks = [{ command = "cargo test --locked -p pneuma-grade", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-03-05-no-floats"
says = "No floats."
artifacts = [{ path = "crates/pneuma-grade/Cargo.toml", sha256 = "993aab8696f44ec570c7f0ce2018ff80d49ec3f303a332cfe5d024c759f1ded4" }, { path = "crates/pneuma-grade/src/lib.rs", sha256 = "051eb746b52a0a5ea0a848590938aad67652e1cc7acf3509e6763810c28b34dc" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- purity", by = "local" }]
captured = [{ run = "47816222469", job = "purity" }]

[[claim]]
id = "rule-03-01-mutants"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/grades.md", section = "cargo-mutants", sha256 = "ae470d8d9ac10f7467c2de09f185b136fb69243eeb521d798343be026e413dae" }]
checks = [{ command = "python3 -B tools/hand_mutants.py \"a decay window moved by one\"", by = "local" }, { command = "cargo mutants -p pneuma-grade", by = "local" }]
captured = []
```
