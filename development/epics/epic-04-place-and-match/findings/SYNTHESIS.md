# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.1, F3.7 and F3.2: built and checked locally, then pushed](01-local-progress.md) | In main since `7af4f68`, CI green | The three steps pass locally and in CI run 48001745889; the milestone review is recorded in finding 04. |
| [02 · The review's fixes for F3.1, F3.7 and F3.2 are recorded in the place and match contracts](02-review-fixes.md) | Recorded in the crate contracts | The review's fixes and the match recheck were each checked by undoing them. |
| [03 · Question 21 took its default at F3.1](03-taken-defaults.md) | Default taken | Question 21 took the plan's default at F3.1. |
| [04 · The F3 milestone review of place and match: five findings, all fixed](04-milestone-review.md) | Recorded; fixes committed, not yet pushed | Five nits, three in the contracts and two gaps in the citation cases, all fixed in `6975414` to `10b6869` with the recheck's `65e8831` and `315b2f5`. Both claims are supported. |

## Resolution order

1. Done: F3 was pushed to main on 2026-12-08 in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. E04-T01 to E04-T03 cite that run when they close.
2. Done: the F3 milestone review over place and match is recorded in [finding 04](04-milestone-review.md), and its fixes are committed on main.
3. Push the milestone review's fixes, `6975414` to `ddd7fcc`, and see CI green on GitHub at a revision that holds them.
4. On the owner's Mac, run [backfill.md](../../../backfill.md)'s block for Epics 04 to 06, which finalises [E04-T99](../tickets/E04-T99-finalise.md); then assert `epic-04-handoff-accepted` in Epics 05, 07, 09 and 13.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change question 21's default place | The owner | An entry in `docs/decisions.md` |
