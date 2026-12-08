# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Kinds nest in an open category's own dictionary](01-kinds.md) | Checked against the design and the plan | Kinds and shared-kind links are well specified. Record cards are named only. |

## Resolution order

1. Refine the scope, and decide whether to select node judgement. [E34-T01](../tickets/E34-T01-kinds-dictionaries.md)
2. Open kinds in their parents' dictionaries. [E34-T01](../tickets/E34-T01-kinds-dictionaries.md)
3. Make the shared-kind rule live, and add record cards, side by side. [E34-T02](../tickets/E34-T02-shared-kind-links.md) · [E34-T03](../tickets/E34-T03-record-cards.md)
4. Review the claim and hand off. [E34-T99](../tickets/E34-T99-finalise.md)
5. If the owner selects it, add the model's own node judgement. [E34-T04](../tickets/E34-T04-node-judgement.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| What an inline record card shows | The owner | The reading, linked from E34-T03's Result |
| Whether to select the model's own node judgement | The owner | The selection, recorded before a reviewer asserts `stretch-node-judgement-selected` |
