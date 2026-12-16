# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · CER has no erasure yet, so gate B tests replay after erasure](01-erasure-risk.md) | Checked against the plan | Gate B and the canary together test risk 3 and the erasure half of risk 7. |
| [02 · Questions 4, 7, 20 and 26 are due in F5](02-open-questions.md) | Checked in E08-T99: each default is in `docs/decisions.md` | Questions 20 and 26 on 2026-12-15 under "Readings of the erasure steps", question 7 on 2026-12-16 under "Readings of the recovery key", and question 4's verifier part on 2026-12-16 under "Defaults taken: question 4's verifier part". Gate B is recorded on 2026-12-16, "Gate B: erasure replay holds". |
| [03 · The F5 milestone review](03-milestone-review.md) | Recorded at `979e0da`; fixes and the owner's decisions on the E08-T99 branch (PR #37) | 16 findings, no "must", 5 "should" and 11 nits. The owner decided the five "should", L01 to L05, on 2026-12-16 ("Take all five"), and each is fixed and rechecked in its own commit with a test that fails before it: L04 in `4b9f6de` and `f95dd12` (the `erasure-reapplied` event names a tombstone of its batch, and the one a restore writes passes), L03 in `c3f9e26` and `44bed6a` (a resumed capturer forgets erased records and keeps live ones), L05 in `0dfd06a` (a withdrawal lists its matching copies), L02 in `d07d289` (the key file `pneuma-keys/1` seals the store key's seed) and L01 in `3f5552f` (the anchor file `pneuma-anchor/2` carries the person's withdrawals and restores across a restore). Five nits are fixed and rechecked, `72fbc91` to `0bb5839` and the ticket's text; L06, L11 and L12 are for the owner, and the rest are recorded with their reasons. No claim's overturn condition is shown. |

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
| If gate B fails: the amendment to design 5 and 6 on which counted items survive erasure | The owner | Not needed: gate B holds (`docs/decisions.md`, 2026-12-16) |
| The "should" findings L01 to L05 of the milestone review | The owner | Decided on 2026-12-16 ("Take all five", `docs/decisions.md`); each fixed with a test that fails before it, `4b9f6de` to `f95dd12` (finding 03) |
| The nits L06, L11 and L12 of the milestone review: a withdraw delivered again after a restart, a listed tombstone the log can never hold, and `with` on a withdrawal | The owner | Each choice in `docs/decisions.md` |
| State reading 56 (the fold takes a prompt's erasure) and vault reading 71 (a matched paste stays Collapsed, so recall skips it once its capture is erased) | The owner | Each choice in `docs/decisions.md` |
