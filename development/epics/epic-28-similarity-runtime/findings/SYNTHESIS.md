# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The similarity model adds about 470 MB](01-model-size.md) | Open: the real model has not run | E28-T01 adds it, and E28-T03 checks MVP (r) and (o) with it. |

## Resolution order

1. Accept E23-T99 and E21-T99, and assert both handoffs.
2. Add the model runtime and the chosen model. [E28-T01](../tickets/E28-T01-model-runtime.md)
3. Apply the floor and step, and rebuild the index. [E28-T02](../tickets/E28-T02-floor-step-and-index.md)
4. Check inferred lists with the real model. [E28-T03](../tickets/E28-T03-inferred-list-check.md)
5. Review the claim and hand off. [E28-T99](../tickets/E28-T99-finalise.md)

## Decisions outstanding

None. The model, form, floor and step were chosen at E21-T04.
