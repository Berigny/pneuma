# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.1, F3.7 and F3.2: built and checked locally, then pushed](01-local-progress.md) | In main since `7af4f68`, CI green | The three steps pass locally and in CI run 48001745889; the milestone review is pending. |
| [02 · The review's fixes for F3.1, F3.7 and F3.2 are recorded in the place and match contracts](02-review-fixes.md) | Recorded in the crate contracts | The review's fixes and the match recheck were each checked by undoing them. |
| [03 · Question 21 took its default at F3.1](03-taken-defaults.md) | Default taken | Question 21 took the plan's default at F3.1. |

## Resolution order

1. Done: F3 was pushed to main on 2026-12-08 in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. E04-T01 to E04-T03 cite that run when they close.
2. Run the F3 milestone review over place and match, and record it.
3. Finalise in [E04-T99](../tickets/E04-T99-finalise.md), then assert `epic-04-handoff-accepted` in Epics 05, 07, 09 and 13.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change question 21's default place | The owner | An entry in `docs/decisions.md` |
