# E38-T04 · Serve MCP to remote clients

## Summary

**Role** engineer. **Target** an MCP server for remote clients, within the owner's recorded scope. **Depends on** [E35-T99](../../epic-35-accounts-release-one/tickets/E35-T99-finalise.md); inside this plan it is a root task (`no-deps-remote-mcp`).

## Tasks

1. Record the owner's scope for remote MCP in `docs/decisions.md`.
2. Sign remote clients in through the desktop link's flow: OAuth with PKCE and a loopback redirect.
3. Keep no client secret in the app, and take no identity from a cookie, header, form field or query.

## Acceptance criteria

- [ ] RULE-38-04. The owner's scope for remote MCP is recorded in docs/decisions.md, and remote MCP signs in through the desktop link's flow with no client secret in the app.
- [ ] Every account rule test runs against each remote MCP tool.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete remote-mcp development/epics/epic-38-sync-sharing-and-remote-mcp/epic-38-sync-sharing-and-remote-mcp.spl --agent engineer
```

## Notes

[auth.md, release 1](../../../../docs/auth.md#release-1-password-one-time-code-recovery-codes): remote MCP reuses the desktop link flow. [Section 2](../../../../docs/auth.md#2-the-first-build-no-account): the local server runs over stdio with no login.

The local MCP server is in [E24-T01](../../epic-24-mcp-server/tickets/E24-T01-mcp-crate-setup.md).

## Result

Pending. Scope to refine before starting.
