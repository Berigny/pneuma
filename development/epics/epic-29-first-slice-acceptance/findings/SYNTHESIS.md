# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Each MVP check maps to foundation steps and the app](01-mvp-map.md) | Checked against the design and the plan | Four checks have halves only the app can run. The other checks run again on its build. |

## Resolution order

1. Accept E23-T99 to E28-T99 and assert the six handoffs. [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md)
2. Run the MVP suite on the app's build, and the three app checks. [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md) · [E29-T02](../tickets/E29-T02-cross-client-checks.md) · [E29-T03](../tickets/E29-T03-app-no-network.md) · [E29-T04](../tickets/E29-T04-real-model-check.md)
3. Record every check's result, with the owner's reason for any that does not pass. [E29-T05](../tickets/E29-T05-mvp-record.md)
4. Review the claims and hand off. [E29-T99](../tickets/E29-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Whether the slice ships with a check that does not pass | The owner | The reason, in `docs/decisions.md`, linked from E29-T05's Result |
