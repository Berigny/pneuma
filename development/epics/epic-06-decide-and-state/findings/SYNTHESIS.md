# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.4 to F3.6: built and checked locally, then pushed](01-local-progress.md) | In main since `7af4f68`, the review's later fixes since `64bdc67`, CI green | F3.4 to F3.6 pass locally and in CI run 48001745889, and with the state review's fixes, rechecked, in CI run 48066842546. The milestone review is recorded in finding 04. |
| [02 · Risk 2 retires only when F3.6 is reviewed](02-replay-risk.md) | Reviewed; retires when E06-T99 is accepted | F3.6 and the state review's fixes are in main and green, and reading 40 is resolved: a second `due_events` lists nothing. The F3 milestone review found replay holding, and E06-T99 records CLAIM-06-01 as supported. Risk 2 retires when E06-T99 is accepted. |
| [03 · The fold part of question 4 took its default at F3.5a](03-taken-defaults.md) | Default taken | Question 4's fold part took the plan's default. |
| [04 · The F3 milestone review of decide and state: nine findings, all fixed](04-milestone-review.md) | Recorded; fixes committed, not yet pushed | Three "should" findings and six nits, all fixed in `02e860f` to `6f8a333`, with G08 and G23 across the epics fixed in `fdad773` and `02bdead`, and the recheck's `d4b041b`. The fold now refuses a `received_at` before 1970 or past 9999, and the decide crate an evidence set whose day is not the profile's. Both claims are supported. |

## Resolution order

1. Done: F3 was pushed to main on 2026-12-08 in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there; the state review's later fixes, to `6c87ed4`, followed at `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. E06-T01 to E06-T04 cite those runs when they close.
2. Done: the fixes from the review of the state work, `024c855` to `6c87ed4`, were rechecked after each of their three rounds, and the last recheck found nothing.
3. Done: the F3 milestone review over `pneuma-decide` and `pneuma-state` is recorded in [finding 04](04-milestone-review.md), and its fixes are committed on main.
4. Push the milestone review's fixes, `6975414` to `ddd7fcc`, and see CI green on GitHub at a revision that holds them.
5. Accept E05-T99, so that `epic-05-handoff-accepted` can be asserted here.
6. On the owner's Mac, run [backfill.md](../../../backfill.md)'s block for Epics 04 to 06, which finalises [E06-T99](../tickets/E06-T99-finalise.md); then assert `epic-06-handoff-accepted` in Epic 07.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change question 4's fold part | The owner, by gate B | An entry in `docs/decisions.md` |
| A fall named `demoted` (state.md reading 24) | The owner, at gate D | A profile change, if the verifier or the viewer must tell the falls apart |
| Place events (state.md reading 29): a new kind with its replay in `pneuma-verify`, or the place outcome stays derived | The owner, at gate D | An entry in `docs/decisions.md` |
| One time for two batches (state.md reading 1), now foundation 12's question 28, "Distinct batch times (F4.2a)": the plan takes its default, the vault opening each batch past the last one's time; the alternative is a batch marker in the profile | The owner, before the profile freezes at gate D (F11.1) | An entry in `docs/decisions.md` if the owner chooses the marker, which removes the criteria added to F4.2a and F4.4 |
| The fold's cost against gate C (state.md reading 52) | F6.3, at gate C | Gate C's result or its amendment, recorded at F6.3 |

Reading 40, whether a second `due_events` is empty, is settled: since `2f31c02` a relink's recount is in the first list, a second lists nothing, and foundation 5.5 stands as written ([finding 02](02-replay-risk.md)). E06-T99's Result records CLAIM-06-01's disposition, supported. Question 28's default is listed under 2026-12-08's "Defaults taken" in `docs/decisions.md` since `fdad773`.
