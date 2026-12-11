# E26-T03 · Capture Desktop chat capture cards if their test passed

## Summary

**Role** engineer. **Target** Desktop chat capture cards through `/capture-mode`, `capture_answer` and `card_shown`, if their test passed. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E19-T99](../../epic-19-client-tests/tickets/E19-T99-finalise.md) and [E24-T99](../../epic-24-mcp-server/tickets/E24-T99-finalise.md); inside this plan it is a root task (`no-deps-desktop-capture-cards`).

## Tasks

1. Check E19-T05's entry for capture cards.
2. If chosen, ship the card view, which renders the text the host passed it and sends its hash through `card_shown`.
3. Check that a card starts Collapsed and reaches Thin once its witness arrives and its session id resolves.
4. Check that a card with no hash, or an unknown session id, stays Collapsed with its `why_not`.
5. If E19-T05 does not choose this path, record it in the Result as not shipped, citing the test's outcome, and complete the task with that Result.

## Acceptance criteria

- [ ] RULE-26-01. Shipped only on a recorded pass.
- [ ] RULE-26-01. A card reaches Thin once its witness arrives, and stays Collapsed without one.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-mcp
cargo test --locked -p pneuma-capture
```

Record each host checked and the outcome. Then `HENCE_AGENT=engineer hence task complete desktop-capture-cards development/epics/epic-26-capture-paths/epic-26-capture-paths.spl --agent engineer`.

## Notes

[Write tools](../../../../docs/design.md#write-tools) in design 6. The card logic is F8.1b's ([E14-T02](../../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)), the tools [E24-T03](../../epic-24-mcp-server/tickets/E24-T03-write-tools.md)'s, and the test [E19-T04](../../epic-19-client-tests/tickets/E19-T04-capture-card-tests.md)'s.

If cards are not chosen, Desktop chat falls back to paste ([E26-T04](E26-T04-paste-and-hotkey.md)).

## Result

Pending. Ticket verification not run.
