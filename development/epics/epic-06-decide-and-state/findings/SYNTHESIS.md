# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F3.4 to F3.5b are committed in this worktree, and F3.6 is in progress](01-local-progress.md) | Committed locally, not pushed | F3.4 to F3.5b pass locally. F3.6 is on the local main only. CI on GitHub and the milestone review are pending. |
| [02 · Risk 2 retires only when F3.6 lands](02-replay-risk.md) | Open | Risk 2 retires only when F3.6 is on this branch, green and reviewed, with reading 40 checked. |
| [03 · The fold part of question 4 took its default at F3.5a](03-taken-defaults.md) | Default taken | Question 4's fold part took the plan's default. |

## Resolution order

1. Bring F3.6 to this branch.
2. Push F3 and see CI green on GitHub Actions; then close E06-T01 to E06-T04 with their CI run.
3. Accept E05-T99, so that `epic-05-handoff-accepted` can be asserted here.
4. Run the F3 milestone review over `pneuma-decide` and `pneuma-state`, and record it.
5. Finalise in [E06-T99](../tickets/E06-T99-finalise.md), then assert `epic-06-handoff-accepted` in Epic 07.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change question 4's fold part | The owner, by gate B | An entry in `docs/decisions.md` |
| Whether reading 40's two seqs meet "a second `due_events` is empty" | The reviewer, at E06-T99 | The disposition of CLAIM-06-01 |
| A fall named `demoted` (state.md reading 24) | The owner, at gate D | A profile change, if the verifier or the viewer must tell the falls apart |
