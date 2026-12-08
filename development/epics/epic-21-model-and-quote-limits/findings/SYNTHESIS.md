# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Two candidate models, compared first on synthetic text](01-model-candidates.md) | Open: the choice waits for the Mac and the text | E21-T01 compares the candidates on the approved text, and E21-T04 records the owner's choice. |
| [02 · AGENTS.md allows only synthetic data in tests](02-test-text.md) | Open: the owner decides the test text | The owner approves the test text before E21-T01 and E21-T02 start. |

## Resolution order

1. Accept E18-T99 and assert the handoff. Assert the epic-09 and epic-13 handoffs as those epics are accepted.
2. The owner decides which text the tests use, and the reviewer asserts `test-text-approved`.
3. Compare the candidates on the Mac. [E21-T01](../tickets/E21-T01-model-comparison.md)
4. Label at least 300 pairs. [E21-T02](../tickets/E21-T02-quote-labelling.md)
5. Propose the floor and the step. [E21-T03](../tickets/E21-T03-floor-and-step.md)
6. Record the owner's choice. [E21-T04](../tickets/E21-T04-model-and-limits-record.md)
7. Review the claims and hand off. [E21-T99](../tickets/E21-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Which text the comparison and the labelling use | The owner | An entry in `docs/decisions.md` before E21-T01 and E21-T02 |
| Design 12 item 3: the model, the inferred floor and whether an 8-bit form will do | The owner | An entry citing E21-T01 and E21-T03 |
| Design 12 item 8: the 12-word limit, the three-record skip and the 0.01 step | The owner | A new evidence-set version or setting in `docs/decisions.md`, citing E21-T02 and E21-T03 |
