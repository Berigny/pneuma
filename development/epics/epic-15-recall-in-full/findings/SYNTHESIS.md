# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F9 delivers recall's MVP checks with synthetic clients and the test model](01-mvp-coverage.md) | Checked against the plan | Eight MVP checks and two read sides. (a) and (r) hold in CI only in part. |
| [02 · Questions 16 and 27 are due in F9](02-open-questions.md) | Open: questions 16 and 27 not yet recorded | Two tickets record the defaults in `docs/decisions.md`, or the owner's choice. |
| [03 · Recall must stay within gate C's limit at F9.1a](03-gate-c-recheck.md) | Checked against the plan | Gate C is re-checked for recall at F9.1a, and the plan's close needs `gate-c-recorded`. |

## Resolution order

1. Accept E07-T99, E09-T99 and E14-T99 and assert the handoffs, then build the exact half in full. [E15-T01](../tickets/E15-T01-exact-half.md)
2. Re-time recall in the `scale` job and record gate C's re-check. [E15-T01](../tickets/E15-T01-exact-half.md)
3. Build the similarity half, and the views, taking question 27. [E15-T02](../tickets/E15-T02-similarity-half.md) · [E15-T04](../tickets/E15-T04-views.md)
4. Build `get`, the brief and `why`, the harness and `two-clients`, taking question 16. [E15-T03](../tickets/E15-T03-get-brief-and-two-clients.md)
5. Review the claims and hand off. [E15-T99](../tickets/E15-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of questions 16 and 27 | The owner | An entry in `docs/decisions.md` for each, at its step |
| If recall is outside gate C's limit: the amendment | Recorded within 3 times; the owner picks it beyond 3 times | The amendment and gate C's re-check in `docs/decisions.md`, before wider work goes on |
