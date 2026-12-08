# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · A relay may bring the first hosted part](01-relay.md) | Checked against the documents | A relayed card counts as a local card does. Whether the relay is hosted decides whether accounts come first. |

## Resolution order

1. Design the relay and decide whether it is hosted. [E37-T01](../tickets/E37-T01-relay-design.md)
2. If it is hosted, accept E35-T99 first. Then assert `relay-design-approved`.
3. Build the relay. [E37-T02](../tickets/E37-T02-relay-build.md)
4. Review the claim and hand off. [E37-T99](../tickets/E37-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Whether the relay is hosted | The owner | The decision, in `docs/decisions.md`, linked from E37-T01's Result |
