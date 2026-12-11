# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F8 delivers MVP (p), (l), (q), (s) and (j)](01-mvp-coverage.md) | Checked against the plan | Five MVP checks and two write sides, each named by a ticket's acceptance. |
| [02 · Inferred adaptation and injected content are design risks F8 narrows](02-adaptation-and-taint-risks.md) | Checked against the design | F8 narrows four design 11 risks. An unmarked automated prompt stays a risk until client tests. |
| [03 · The decide and state crate contracts hand open questions to F8](03-handed-on-questions.md) | Open: readings to record | Three tickets take the readings the decide and state crate contracts hand on, and record them in `docs/decisions.md`. |

## Resolution order

1. Accept E07-T99 and assert the handoff, then build turn close, cutting copy groups past 128. [E14-T01](../tickets/E14-T01-turn-close.md)
2. Build adaptation events, and taint sources with the tool-name mapping. [E14-T02](../tickets/E14-T02-adaptation-events.md) · [E14-T03](../tickets/E14-T03-taint-sources.md)
3. Accept E13-T99 and assert the handoff, then build verified use. [E14-T04](../tickets/E14-T04-verified-use.md)
4. Build model-written records, place claims, moves and retractions, settling where a model's record carries its session. [E14-T05](../tickets/E14-T05-model-written-records.md)
5. Review the claims and hand off. [E14-T99](../tickets/E14-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| The hook tool-name mapping, the copy-group cut and the session of model-written records | The reviewer of each step, and the owner for any profile change | An entry in `docs/decisions.md` for each, at its step |
