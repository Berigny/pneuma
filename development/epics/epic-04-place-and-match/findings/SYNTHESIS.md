# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.1, F3.7 and F3.2 are committed in this worktree but not pushed](01-local-progress.md) | Committed locally, not pushed | The three steps pass locally; CI on GitHub and the milestone review are pending. |
| [02 · The review's fixes for F3.1, F3.7 and F3.2 are recorded in the place and match contracts](02-review-fixes.md) | Recorded in the crate contracts | The review's fixes and the match recheck were each checked by undoing them. |
| [03 · Question 21 took its default at F3.1](03-taken-defaults.md) | Default taken | Question 21 took the plan's default at F3.1. |

## Resolution order

1. Push F3 and see CI green on GitHub Actions; then close E04-T01 to E04-T03 with their CI run.
2. Run the F3 milestone review over place and match, and record it.
3. Finalise in [E04-T99](../tickets/E04-T99-finalise.md), then assert `epic-04-handoff-accepted` in Epics 05, 07, 09 and 13.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change question 21's default place | The owner | An entry in `docs/decisions.md` |
