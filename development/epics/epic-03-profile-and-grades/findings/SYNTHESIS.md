# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Ids and event times agree in Python, Rust and Node at the CER pin](01-node-cross-check.md) | Recorded in the crate contracts | Ids and event times agree in Python, Rust and Node at the CER pin. |
| [02 · Readings 1 to 8 are recorded and reading 6 is the owner's decision](02-grade-readings.md) | Recorded; reading 6 decided, in main since 2026-12-07 | Readings 1 to 8 are recorded. Reading 6 has been the owner's decision in main since 2026-12-07 (`71efc6f`), and the merge `7af4f68` carried it into the F3 contracts. |
| [03 · The F2 review's fixes and verify round are in the history](03-f2-review.md) | In the git log only | The F2 review's fixes and verify round are commits, with CI green at `7da99aa`. |

## Resolution order

1. Done: the merge `7af4f68` brought reading 6 and the licence into the F3 work, and was pushed to main on 2026-12-08 with CI run 48001745889 green.
2. On the owner's Mac, run the Epic 03 part of [backfill.md](../../../backfill.md).
3. Validate the plan with `hence plan validate --strict` and check `hence query explain epic-03-closure-ready`.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of question 2 and of question 5's readings other than 6 | The owner | An entry in `docs/decisions.md`; the kinds freeze at gate D |
