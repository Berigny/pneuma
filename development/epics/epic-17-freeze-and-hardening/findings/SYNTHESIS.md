# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · pneuma/0 is hashed into every record id, so gate D freezes it](01-gate-d.md) | Checked against the plan and the design | Gate D freezes what every record id hashes, so the owner's review and the open shape questions come first. |
| [02 · Four MVP checks need the real app](02-mvp-suite-scope.md) | Checked against the plan | Four MVP checks have halves that need the real app. Epic 29 runs them. |
| [03 · Risk 7 retires only with the content canary](03-content-canary.md) | Checked against the plan | Risk 7 has no amendment, so the content canary must find zero hits. |

## Resolution order

1. Accept E08-T99, E09-T99, E15-T99 and E16-T99 and assert the handoffs. [E17-T01](../tickets/E17-T01-contract-freeze-gate-d.md)
2. Settle the open shape questions, put the owner's review on record, and freeze the profile at gate D. [E17-T01](../tickets/E17-T01-contract-freeze-gate-d.md)
3. Run the content canary, the workspace mutants and the MVP suite. [E17-T02](../tickets/E17-T02-content-canary.md) · [E17-T03](../tickets/E17-T03-workspace-mutants.md) · [E17-T04](../tickets/E17-T04-mvp-suite.md)
4. Review the claims and hand off. [E17-T99](../tickets/E17-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Review of the kinds and field names (question 2) and the grade readings (question 5) | The owner | An entry in `docs/decisions.md` before gate D, outside F11.1's acceptance |
| Any shape change the review or the open shape questions ask for | The owner | A profile change before gate D, or a new profile version after it |
