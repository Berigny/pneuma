# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.4 to F3.6: built and checked locally, then pushed](01-local-progress.md) | In main since `7af4f68`, CI green | F3.4 to F3.6 pass locally and in CI run 48001745889. The recheck of the state review's fixes and the milestone review are pending. |
| [02 · Risk 2 retires only when F3.6 is reviewed](02-replay-risk.md) | Open | F3.6 is in main and green; risk 2 retires once the recheck and the milestone review are recorded, with reading 40 checked. |
| [03 · The fold part of question 4 took its default at F3.5a](03-taken-defaults.md) | Default taken | Question 4's fold part took the plan's default. |

## Resolution order

1. Done: F3 was pushed to main on 2026-12-08 in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. E06-T01 to E06-T04 cite that run when they close.
2. Recheck the fixes from the review of the state work, `024c855` to `c98010e`.
3. Accept E05-T99, so that `epic-05-handoff-accepted` can be asserted here.
4. Run the F3 milestone review over `pneuma-decide` and `pneuma-state`, and record it.
5. Finalise in [E06-T99](../tickets/E06-T99-finalise.md), then assert `epic-06-handoff-accepted` in Epic 07.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change question 4's fold part | The owner, by gate B | An entry in `docs/decisions.md` |
| Whether reading 40's three seqs meet "a second `due_events` is empty" | The reviewer, at E06-T99; the owner, for foundation 5.5's wording | The disposition of CLAIM-06-01, and a change to the plan if the wording changes |
| A fall named `demoted` (state.md reading 24) | The owner, at gate D | A profile change, if the verifier or the viewer must tell the falls apart |
| One time for two batches and place events (state.md readings 1 and 29) | The owner | An entry in `docs/decisions.md` for each |
| The fold's cost against gate C (state.md reading 52) | F6.3, at gate C | Gate C's result or its amendment, recorded at F6.3 |
