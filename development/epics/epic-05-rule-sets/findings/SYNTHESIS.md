# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.3a to F3.3f: built and checked locally, then pushed](01-local-progress.md) | In main since `7af4f68`, CI green | The six sets pass their named cases locally and in CI run 48001745889; the milestone review is pending. |
| [02 · The review of F3.3a to F3.3f is recorded in the decide contract](02-review-fixes.md) | Recorded in the crate contract | The review of F3.3a to F3.3f and its recheck were each checked by undoing the fix. |
| [03 · Questions 15 and 17 took their defaults in F3.3](03-taken-defaults.md) | Defaults taken | Questions 15 and 17 took the plan's defaults. |

## Resolution order

1. Done: F3 was pushed to main on 2026-12-08 in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. E05-T01 to E05-T06 cite that run when they close.
2. Accept E04-T99, so that `epic-04-handoff-accepted` can be asserted here.
3. Run the F3 milestone review over the rule sets, and record it.
4. Finalise in [E05-T99](../tickets/E05-T99-finalise.md), then assert `epic-05-handoff-accepted` in Epic 06.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of questions 15 and 17 | The owner | An entry in `docs/decisions.md` |
| Where a model's place claim records its session (decide.md, open questions; state.md reading 6 reads it from the agent's id) | The owner, at F8.3 | A profile change, or F8.3's capture writing the agent's id as state.md reading 6 reads it |
