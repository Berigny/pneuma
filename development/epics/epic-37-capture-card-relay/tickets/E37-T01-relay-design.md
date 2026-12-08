# E37-T01 · Design the capture-card relay

## Summary

**Role** engineer. **Target** a design for the capture-card relay, with the hosting question put to the owner. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-relay-design`).

## Tasks

1. Refine the scope with the owner.
2. Design how a card in claude.ai or ChatGPT reaches the vault, and how its hash returns as the witness.
3. Say what the relay sees and keeps, and how the desktop app stays free of network use while it is off.
4. Put to the owner whether the relay is hosted. If it is, accounts come with it.

## Acceptance criteria

- [ ] RULE-37-01. The relay for claude.ai and ChatGPT capture cards is designed, and whether it is hosted is put to the owner.
- [ ] RULE-37-01. If the design is hosted, it names E35-T99 as a prerequisite.
- [ ] The owner's decision is recorded, so a reviewer can assert `relay-design-approved`.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete relay-design development/epics/epic-37-capture-card-relay/epic-37-capture-card-relay.spl --agent engineer
```

## Notes

[Design 6, write tools](../../../../docs/design.md#write-tools) and [design 10, later phases](../../../../docs/design.md#later-phases). [auth.md, Short answer](../../../../docs/auth.md#short-answer): a hosted relay brings accounts.

## Result

Pending. Scope to refine before starting.
