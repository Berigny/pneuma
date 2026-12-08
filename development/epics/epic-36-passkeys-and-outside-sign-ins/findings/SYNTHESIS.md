# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Outside sign-ins follow passkeys, and Claude sign-in is not possible](01-outside-sign-ins.md) | Checked against the documents | The order and the checks are stated. ChatGPT depends on conditions outside the code. |

## Resolution order

1. Add passkeys. [E36-T01](../tickets/E36-T01-passkeys.md)
2. Confirm the order of outside sign-ins, then add Google and Microsoft. [E36-T02](../tickets/E36-T02-google-sign-in.md) · [E36-T03](../tickets/E36-T03-microsoft-sign-in.md)
3. Review the claim and hand off. [E36-T99](../tickets/E36-T99-finalise.md)
4. If the owner selects it and its conditions hold, add ChatGPT sign-in. [E36-T04](../tickets/E36-T04-chatgpt-sign-in.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| auth.md 6 item 4: the order of outside sign-ins | The owner | The order, in `docs/decisions.md`, linked from E36-T02's Result |
| Whether ChatGPT sign-in is possible and selected | The owner | Whether pneuma is open source or admitted to the trial, recorded before `stretch-chatgpt-sign-in-selected` |
| Which OIDC client crate to use | The owner | The choice, linked from E36-T02's Result |
