# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Similarity proposes and the rule engine confirms](01-proposed-links.md) | Checked against the design and the plan | Similarity proposes and the links set confirms. Recalibration needs real chats the owner provides. |

## Resolution order

1. Refine the scope, and decide how chats for recalibration are collected. [E33-T02](../tickets/E33-T02-decay-recalibration.md)
2. Add similarity proposals, and recalibrate by replay, side by side. [E33-T01](../tickets/E33-T01-similarity-proposed-links.md) · [E33-T02](../tickets/E33-T02-decay-recalibration.md)
3. Review the claim and hand off. [E33-T99](../tickets/E33-T99-finalise.md)
4. If the owner selects it, test hints to models. [E33-T03](../tickets/E33-T03-model-hints.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Design 12 items 1 and 2: how chats are collected and kept for replay | The owner | The method, in `docs/decisions.md`, linked from E33-T02's Result |
| Whether to select hints to models | The owner | The selection, recorded before a reviewer asserts `stretch-model-hints-selected` |
