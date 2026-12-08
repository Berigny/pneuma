# E24-T03 · Serve the write tools

## Summary

**Role** engineer. **Target** `/capture-mode`, `capture_answer`, `card_shown`, `place`, `record_note`, `record_decision` and `record_supersession` in the server crate, each writing through the ingester. **Depends on** [E24-T01](E24-T01-mcp-crate-setup.md).

## Tasks

1. Serve `/capture-mode` as the person's command, which logs the chat's setting and gives the chat a new session id.
2. Serve `capture_answer` and the app-only `card_shown`, and `place`, `record_note`, `record_decision` and `record_supersession`, each through the ingester.
3. Write at once, and return each result with its `why`, plus `why_not` codes when refused or not counted.
4. Return a refusal as a tool result, never a protocol error.
5. Test each tool over stdio on a synthetic vault, refusals included.

## Acceptance criteria

- [ ] RULE-24-03. Refusals come back as tool results.
- [ ] RULE-24-05. Each write goes through the ingester and the foundation's calls; the server decides nothing.
- [ ] RULE-24-03. Each result carries `why`, and `why_not` when refused or not counted.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-mcp
cargo mutants -p pneuma-mcp
```

Then `HENCE_AGENT=engineer hence task complete write-tools development/epics/epic-24-mcp-server/epic-24-mcp-server.spl --agent engineer`.

## Notes

[Write tools](../../../../docs/design.md#write-tools) in design 6. A `place` claim is labelled "placed by a model", and notes, decisions and supersessions are written as the model's, no higher than thin ([E14-T05](../../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)).

Whether capture cards ship is [E26-T03](../../epic-26-capture-paths/tickets/E26-T03-desktop-capture-cards.md)'s, after the owner's choice at [E19-T05](../../epic-19-client-tests/tickets/E19-T05-capture-paths-record.md).

## Result

Pending. Ticket verification not run.
