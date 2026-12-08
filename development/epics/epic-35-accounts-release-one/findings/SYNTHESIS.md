# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Accounts arrive with the first hosted part](01-accounts-plan.md) | Checked against the documents | The plan is detailed. The first hosted part, build or buy and the passkey order wait for the owner. |

## Resolution order

1. The owner chooses the first hosted part. [E35-T01](../tickets/E35-T01-build-or-buy.md)
2. Compare build and buy, and record the owner's choice. [E35-T01](../tickets/E35-T01-build-or-buy.md)
3. Build release 1, then link the desktop app and the vault. [E35-T02](../tickets/E35-T02-account-service.md) · [E35-T03](../tickets/E35-T03-desktop-link-and-sessions.md)
4. Test every account rule. [E35-T04](../tickets/E35-T04-account-rule-tests.md)
5. Review the claim and hand off. [E35-T99](../tickets/E35-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Which hosted part comes first, and where sharing and remote MCP go | The owner | The choice, in `docs/decisions.md`, linked from E35-T01's Result |
| auth.md 6 items 2 and 3: first sign-in, and build or buy | The owner | The choice in `docs/decisions.md`, then `account-service-approved` |
| auth.md 6 item 5: where the DID is born | The owner | Default: the account service. Linked from E35-T02's Result |
