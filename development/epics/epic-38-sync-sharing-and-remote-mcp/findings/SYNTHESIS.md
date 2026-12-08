# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Sync can fork claims made offline](01-sync-fork-risk.md) | Checked against the documents | The merge rule is asked for but not stated. It comes first. |
| [02 · Sharing and remote MCP have no phase in design 10](02-hosted-parts.md) | Checked against the documents | Sharing and remote MCP have no phase. Their scope is the owner's. |

## Resolution order

1. State the merge rule, and record the scope of remote MCP. [E38-T01](../tickets/E38-T01-merge-rule.md) · [E38-T04](../tickets/E38-T04-remote-mcp.md)
2. Sync through the account service. [E38-T02](../tickets/E38-T02-sync-service.md)
3. Record the scope of sharing, then build it. [E38-T03](../tickets/E38-T03-sharing.md)
4. Review the claim and hand off. [E38-T99](../tickets/E38-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| The merge rule for claims made on different machines | The owner | The rule, in `docs/decisions.md`, linked from E38-T01's Result |
| How an erasure on one machine reaches the other | The owner | The answer, linked from E38-T02's Result |
| The scope of sharing and of remote MCP | The owner | Each scope, in `docs/decisions.md`, linked from E38-T03's and E38-T04's Results |
