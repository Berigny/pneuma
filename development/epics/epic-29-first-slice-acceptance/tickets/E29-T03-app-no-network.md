# E29-T03 · Check the app makes no network connection

## Summary

**Role** engineer. **Target** the running app, its ingester and the MCP server on the owner's Mac. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../../epic-28-similarity-runtime/tickets/E28-T99-finalise.md); inside this plan it is a root task (`no-deps-app-no-network`).

## Tasks

1. Start the app's build, its ingester and the MCP server on the Mac.
2. Drive a scripted synthetic session through capture, recall, an idle-pass run, an erasure and an export.
3. Check each process for network sockets throughout the session, and record what is seen.

## Acceptance criteria

- [ ] RULE-29-01. MVP (f), the app's half: the app, its ingester and the MCP server make no network connection, and the result is recorded.
- [ ] RULE-29-02. The session is scripted and synthetic.

## Verification

On the owner's Mac, while the session runs, for each process id:

```sh
lsof -nP -i -a -p "$PID"
```

Each call prints nothing when the process holds no network socket. Record the process ids, when each was checked and the output in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete app-no-network development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent engineer`.

## Notes

MVP (f) in [design 10](../../../../docs/design.md#mvp-checks). [Design 1](../../../../docs/design.md#1-what-this-is) and [auth.md, Short answer](../../../../docs/auth.md#short-answer): the first build has no account and makes no network calls.

[Foundation 8.2](../../../../docs/foundation.md#82-mvp-checks) shows the CI half with the `no-network` job and leaves the app binary's half to the app. [E23-T01](../../epic-23-app-and-ingester/tickets/E23-T01-app-binary.md) builds the binary with no network connection (CLAIM-23-01).

## Result

Pending. Ticket verification not run.
