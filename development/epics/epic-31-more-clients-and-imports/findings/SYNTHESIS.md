# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Phase 2 widens capture to more clients and imports](01-later-clients.md) | Checked against the design and the plan | Each client is its own capture path. Only Codex is confirmed beyond Claude Code. |

## Resolution order

1. Refine the scope: which clients and imports come first. [E31-T01](../tickets/E31-T01-more-client-hooks.md)
2. Add the client capture paths and the imports, side by side. [E31-T01](../tickets/E31-T01-more-client-hooks.md) · [E31-T02](../tickets/E31-T02-imports.md)
3. Review the claim and hand off. [E31-T99](../tickets/E31-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Which clients and imports come first | The owner | The order, in `docs/decisions.md`, linked from E31-T01's Result |
| Whether Gemini CLI ships as a hook or as paste and import | The owner | The choice and its test, linked from E31-T01's Result |
