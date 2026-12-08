# E38-T03 · Share records through the account service

## Summary

**Role** engineer. **Target** sharing records through the account service, within the owner's recorded scope. **Depends on** [E38-T02](E38-T02-sync-service.md).

## Tasks

1. Record the owner's scope for sharing in `docs/decisions.md`.
2. Share only through the account service, with every account rule held.
3. Keep each shared record's access with its evidence keys.

## Acceptance criteria

- [ ] RULE-38-02 and RULE-38-03. The owner's scope for sharing is recorded in docs/decisions.md, and sharing runs only through the account service under AGENTS.md's account rules.
- [ ] No role comes from a record that the person or an open service can write.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete sharing development/epics/epic-38-sync-sharing-and-remote-mcp/epic-38-sync-sharing-and-remote-mcp.spl --agent engineer
```

## Notes

[decisions.md, 2026-12-06](../../../../docs/decisions.md#2026-12-06) names sharing among the hosted parts. [AGENTS.md](../../../../AGENTS.md#accounts-when-they-arrive) lists the account rules.

## Result

Pending. Scope to refine before starting.
