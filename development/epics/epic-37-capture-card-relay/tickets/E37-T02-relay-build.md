# E37-T02 · Build the capture-card relay

## Summary

**Role** engineer. **Target** the capture-card relay, as designed and approved. **Depends on** [E37-T01](E37-T01-relay-design.md), and it waits for `relay-design-approved`.

## Tasks

1. Build the relay as approved.
2. Write each relayed card as the session's next turn, collapsed at write.
3. Count the card only once its hash arrives through `card_shown` and matches, and its session id resolves.
4. Check that the desktop app makes no network connection while the relay is off.

## Acceptance criteria

- [ ] RULE-37-02 and RULE-37-03. Cards relayed from claude.ai and ChatGPT reach the vault and count once their witness arrives.
- [ ] RULE-37-02. A case shows a relayed card with no witness stays collapsed.
- [ ] RULE-37-03. With the relay off, the no-network check of [E29-T03](../../epic-29-first-slice-acceptance/tickets/E29-T03-app-no-network.md) passes.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete relay-build development/epics/epic-37-capture-card-relay/epic-37-capture-card-relay.spl --agent engineer
```

## Notes

A reviewer asserts `relay-design-approved` once the owner's hosting decision is recorded and, if the relay is hosted, E35-T99 is accepted. Local capture cards are in [E26-T03](../../epic-26-capture-paths/tickets/E26-T03-desktop-capture-cards.md), and their host tests in [E19-T04](../../epic-19-client-tests/tickets/E19-T04-capture-card-tests.md).

CLAIM-37-01 is reviewed against this ticket's cases.

## Result

Pending. Scope to refine before starting.
