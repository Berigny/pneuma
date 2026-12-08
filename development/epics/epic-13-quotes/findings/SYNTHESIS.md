# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Question 9 decides whose scope the quote check counts](01-quote-scope.md) | Open: question 9 not yet recorded | E13-T01 records question 9's default before it times the quote check in gate C. |
| [02 · The harness is built here, and the labelling needs a person](02-labelling-needs-a-person.md) | Checked against the plan | E13-T02 builds and proves the harness; Epic 21 does the labelling. |

## Resolution order

1. Accept E04-T99 and E09-T99, and assert both handoffs.
2. Build quotes, record question 9, time the quote check in the `scale` job and record gate C's re-check. [E13-T01](../tickets/E13-T01-quote-check.md)
3. Build the harness and run it on the fixtures. [E13-T02](../tickets/E13-T02-labelling-harness.md)
4. Review the claims and hand off. [E13-T99](../tickets/E13-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the default of question 9 | The owner | An entry in `docs/decisions.md` before the timing |
| If the quote check is beyond 3 times its limit: which amendment | The owner | Gate C's re-check in `docs/decisions.md`; wider work stops until then |
