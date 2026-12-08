# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · CER has no erasure yet, so gate B tests replay after erasure](01-erasure-risk.md) | Checked against the plan | Gate B and the canary together test risk 3 and the erasure half of risk 7. |
| [02 · Questions 4, 7, 20 and 26 are due in F5](02-open-questions.md) | Open: question 4 in part, the rest not yet recorded | Three tickets record the defaults in `docs/decisions.md`, or the owner's choice. |

## Resolution order

1. Accept E07-T99 and assert the handoff, then build rotation and checkpoints. [E08-T01](../tickets/E08-T01-key-file-rotation.md) · [E08-T04](../tickets/E08-T04-checkpoint-and-export.md)
2. Build the erasure steps, taking questions 20 and 26. [E08-T02](../tickets/E08-T02-erasure-steps.md)
3. Run the canary and the remains check. [E08-T03](../tickets/E08-T03-erasure-canary.md)
4. Build recovery, taking question 7. [E08-T06](../tickets/E08-T06-recovery-key.md)
5. Run erase-one with seeded erasures and record gate B, taking question 4's verifier part. [E08-T05](../tickets/E08-T05-erase-one-and-gate-b.md)
6. Review the claims and hand off. [E08-T99](../tickets/E08-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of questions 7, 20 and 26, and question 4's verifier part | The owner | An entry in `docs/decisions.md` for each, at its step |
| If gate B fails: the amendment to design 5 and 6 on which counted items survive erasure | The owner | The amendment in `docs/design.md`, and gate B's record in `docs/decisions.md`, before F6 |
