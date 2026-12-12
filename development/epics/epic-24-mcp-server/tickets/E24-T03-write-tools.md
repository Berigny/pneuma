# E24-T03 · Serve the write tools

## Summary

**Role** engineer. **Target** `/capture-mode`, `capture_answer`, `card_shown`, `place`, `record_note`, `record_decision`, `record_supersession` and `flag_turn` in the server crate, each writing through the ingester. **Depends on** [E24-T01](E24-T01-mcp-crate-setup.md).

## Tasks

1. Serve `/capture-mode` as the person's command, which logs the chat's setting and gives the chat a new session id.
2. Serve `capture_answer` and the app-only `card_shown`, and `place`, `record_note`, `record_decision` and `record_supersession`, each through the ingester.
3. Write at once, and return each result with its `why`, plus `why_not` codes when refused or not counted.
4. Return a refusal as a tool result, never a protocol error.
5. Test each tool over stdio on a synthetic vault, refusals included.
6. Serve `flag_turn {record, reason}` through the ingester. A flag on another session's turn comes back as a refusal with `why_not: not-own-session`, as a tool result.

## Acceptance criteria

- [ ] RULE-24-03. Refusals come back as tool results.
- [ ] RULE-24-05. Each write goes through the ingester and the foundation's calls; the server decides nothing.
- [ ] RULE-24-03. Each result carries `why`, and `why_not` when refused or not counted.
- [ ] RULE-24-03 and RULE-24-05. `flag_turn` taints only the calling session, through the ingester, and its refusal is a tool result.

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

`flag_turn` is in design 6, "Write tools" ([decisions](../../../../docs/decisions.md), 2026-12-12). What it writes is [E14-T03](../../epic-14-capture-and-verified-use/tickets/E14-T03-taint-sources.md)'s.

## Result

Pending. Ticket verification not run.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:write-tools"
context = "epic-24"
goal = "Every write tool writes through the ingester at once, with why and why-not, and refusals as tool results."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-24-03"
says = "Refusals come back as tool results, each with why and why-not."
artifacts = [{ path = "docs/design.md", section = "Write tools" }]
checks = [{ command = "cargo test --locked -p pneuma-mcp", by = "local" }]
captured = []

[[claim]]
id = "rule-24-05"
says = "Each write goes through the ingester and the server decides nothing."
artifacts = [{ path = "docs/design.md", section = "Write tools" }]
checks = []
captured = []

[[claim]]
id = "flag-turn"
says = "flag_turn taints only the calling session."
artifacts = [{ path = "docs/design.md", section = "Write tools" }]
checks = []
captured = []
```
