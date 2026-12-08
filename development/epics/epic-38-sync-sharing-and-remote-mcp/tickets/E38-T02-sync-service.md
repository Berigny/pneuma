# E38-T02 · Sync a vault between machines

## Summary

**Role** engineer. **Target** sync of one vault between machines, through the account service. **Depends on** [E38-T01](E38-T01-merge-rule.md).

## Tasks

1. Sync a vault between two machines linked to one DID, through the account service only.
2. Apply the merge rule of E38-T01 on every sync.
3. Keep each record's access with its evidence keys, never with session roles.
4. Answer, with the owner, how an erasure on one machine reaches the other, and test it.

## Acceptance criteria

- [ ] RULE-38-02 and RULE-38-03. Two machines sync a vault through the account service, and records keep their own access through their evidence keys.
- [ ] RULE-38-02. Every account rule test still passes with sync in use.
- [ ] The verifier passes on both machines after a sync.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete sync-service development/epics/epic-38-sync-sharing-and-remote-mcp/epic-38-sync-sharing-and-remote-mcp.spl --agent engineer
```

## Notes

[auth.md, section 1](../../../../docs/auth.md#1-who-a-person-is): records keep their own access, and vaults link to the DID by signed challenge.

The verifier is in [E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md).

## Result

Pending. Scope to refine before starting.
