# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Gate A holds after five independent audits](01-gate-a-holds.md) | Recorded, rechecked five times | Gate A holds; no decision moves to plain code before F3.3a. |
| [02 · Foundation 5.2's outranking-pair property is stated too broadly](02-outranking-property.md) | Recorded, property narrowed | Foundation 5.2's outranking-pair property holds only as reading 17 narrows it. |
| [03 · The F1 review's fixes missed no mutant](03-f1-review.md) | Recorded in the crate contract | The F1 review's fixes and the gate A audits' fixes left no surviving mutant. |

## Resolution order

1. On the owner's Mac, run the Epic 02 part of [backfill.md](../../../backfill.md), `gate-a-recorded` included.
2. Validate the plan with `hence plan validate --strict` and check `hence query explain epic-02-closure-ready`.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Amend foundation 5.2's wording of the outranking-pair property | The owner | A change to `docs/foundation.md` citing reading 17 |
| Keep or change the defaults of questions 3, 6, 15 and 19 | The owner | An entry in `docs/decisions.md` |
