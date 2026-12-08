# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F10 delivers MVP (t), (b), (u), (g) and (x)](01-mvp-coverage.md) | Checked against the plan | Five MVP checks, with (b) complete only after the recount of F10.2. |
| [02 · Regrading can feed itself unless only verified use counts](02-regrading-risk.md) | Checked against the design | The pass counts only what design 5 lets it count, and budgets never change what it writes. |
| [03 · The decide and state crate contracts hand four questions to F10](03-handed-on-questions.md) | Open: readings to record | Two tickets take the joint-use reading, the name of a fall and reading 45's unwritten due event, and record them in `docs/decisions.md`. |

## Resolution order

1. Accept E08-T99 and E15-T99 and assert the handoffs, then build the idle pass. [E16-T01](../tickets/E16-T01-idle-pass.md)
2. Wire the links set through the pass, settle which acts are a joint use, and run `idle-rerun`. [E16-T02](../tickets/E16-T02-links-and-relinking.md)
3. Build the full verifier, decide whether a fall needs its own event name before gate D, and whether the verifier reports a due event the log lacks. [E16-T03](../tickets/E16-T03-full-verifier.md)
4. Review the claims and hand off. [E16-T99](../tickets/E16-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Which acts count as a joint use | The owner | An entry in `docs/decisions.md` at F10.2 |
| Whether a move retires a link that a quote or joint use confirmed | The owner | A new version of the links set if chosen; otherwise question 19's default stands |
| A new event name for a fall with no standing change | The owner, before gate D | A profile change recorded in `docs/decisions.md` |
| Whether the verifier reports a due event the log lacks (reading 45) | The owner, at F10.3 | An entry in `docs/decisions.md`, and the code if one is added |
