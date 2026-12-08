# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The security and platform checks foundation 8.1 leaves outside](01-platform-checks.md) | Open: four checks not run | E22-T01 to E22-T04 each record a result on the Mac. |

## Resolution order

1. Accept E18-T99 and assert the handoff. Assert the epic-08 handoff once Epic 08 is accepted.
2. Probe the MCP library in every protocol revision. [E22-T01](../tickets/E22-T01-mcp-library-check.md)
3. The owner picks the signing identity, then check signing. [E22-T02](../tickets/E22-T02-signing-check.md)
4. Test restore from the keychain-held recovery key. [E22-T03](../tickets/E22-T03-keychain-restore.md)
5. Test hostile markdown. [E22-T04](../tickets/E22-T04-hostile-markdown.md)
6. Review the claims and hand off. [E22-T99](../tickets/E22-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Which signing identity the shipped binary uses | The owner | An entry in `docs/decisions.md`, with no key material |
| If `rmcp` 3.12.1 fails a job or a revision: which library or version instead | The owner | An entry in `docs/decisions.md` that cites E22-T01's Result |
