# E26-T04 · Add the paste box and hotkey

## Summary

**Role** engineer. **Target** a paste box in the viewer and a global hotkey, each writing a paste as saved, not yet in recall. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../../epic-19-client-tests/tickets/E19-T99-finalise.md); inside this plan it is a root task (`no-deps-paste-and-hotkey`).

## Tasks

1. Add the paste box, which writes a paste at once through the ingester.
2. Add the hotkey, reading what E19-T03 recorded for each client.
3. Keep each paste as saved, not yet in recall, with what would match it for that client, until another capture path matches it.
4. Check that a second paste never matches the first.

## Acceptance criteria

- [ ] RULE-26-03. Unmatched pastes stay out of recall.
- [ ] RULE-26-03. A paste leaves "saved, not yet in recall" only when another capture path matches it.
- [ ] RULE-26-01. The hotkey reads what E19-T03 recorded.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
cargo test --locked -p pneuma-capture -p pneuma-recall
```

Then `HENCE_AGENT=engineer hence task complete paste-and-hotkey development/epics/epic-26-capture-paths/epic-26-capture-paths.spl --agent engineer`.

## Notes

"Pastes are kept" in [Copy per client](../../../../docs/design.md#copy-per-client), and [decisions.md, 2026-12-05](../../../../docs/decisions.md#2026-12-05), D4.

Paste logic is F8.1b's ([E14-T02](../../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)). What the hotkey reads is [E19-T03](../../epic-19-client-tests/tickets/E19-T03-copy-and-export-match.md)'s.

## Result

Pending. Ticket verification not run.
