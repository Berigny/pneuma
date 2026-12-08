# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Client tests stay outside the foundation](01-client-tests.md) | Open: no real client tested | E19-T01 to E19-T03 run each client test on scripted synthetic chats. |
| [02 · Capture cards may fail the restatement eval](02-capture-card-risk.md) | Open: a risk of design 11 | E19-T04 records the single-write rate against 95%, and E19-T05 records the paths the owner picks. |

## Resolution order

1. Accept E18-T99 and assert the handoff.
2. Run the Claude Code, Desktop and copy-button tests. [E19-T01](../tickets/E19-T01-claude-code-hooks.md), [E19-T02](../tickets/E19-T02-desktop-sessions-and-files.md), [E19-T03](../tickets/E19-T03-copy-and-export-match.md)
3. Write down the restatement eval, then run the capture-card tests. [E19-T04](../tickets/E19-T04-capture-card-tests.md)
4. Put the results to the owner, and record the paths and any normalisation change. [E19-T05](../tickets/E19-T05-capture-paths-record.md)
5. Review the claims and hand off. [E19-T99](../tickets/E19-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Which capture paths the first slice ships | The owner | An entry in `docs/decisions.md` that cites the Results of E19-T01 to E19-T04 |
| Question 8: whether to change quote or witness normalisation | The owner | A new evidence-set version in `docs/decisions.md`, or no change |
| The restatement eval's procedure | The owner | The procedure written in E19-T04, accepted at E19-T05 |
