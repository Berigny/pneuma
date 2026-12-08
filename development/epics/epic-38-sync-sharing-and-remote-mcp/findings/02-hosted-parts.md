# Finding 02 · Sharing and remote MCP have no phase in design 10

- **Kind** Fact from the decision log, the accounts plan and the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E38-T03, E38-T04, RULE-38-02 and RULE-38-04.

## What was checked

- [decisions.md, 2026-12-06](../../../../docs/decisions.md#2026-12-06): the Accounts entry.
- [auth.md, section 3](../../../../docs/auth.md#release-1-password-one-time-code-recovery-codes): the desktop link, which remote MCP reuses.
- [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): the local MCP server over stdio.
- [Design 10, later phases](../../../../docs/design.md#later-phases).

## What was found

| Part | What the documents say |
|---|---|
| Sharing | The decision log names sharing among the hosted parts that bring sign-in. Design 10 places it in no phase. |
| Remote MCP | The decision log names it too, and auth.md says remote MCP reuses the desktop link flow. Design 10 places it in no phase. |
| Local MCP | The local server runs over stdio with no login. If a local port is ever opened, it must check `Origin` and should bind 127.0.0.1, and pneuma also requires a per-launch secret. |

Neither part has a design beyond these lines, so each ticket starts by recording the owner's scope.

## Consequence

E38-T03 and E38-T04 each record the owner's scope in `docs/decisions.md` before building. [E38-T03](../tickets/E38-T03-sharing.md) · [E38-T04](../tickets/E38-T04-remote-mcp.md)
