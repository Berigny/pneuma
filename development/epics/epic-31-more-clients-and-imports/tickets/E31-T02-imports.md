# E31-T02 · Add claude.ai, ChatGPT and audit-log imports

## Summary

**Role** engineer. **Target** imports of claude.ai and ChatGPT exports and of a third-party provider's session audit log. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-imports`).

## Tasks

1. Refine the scope with the owner: which imports come first.
2. Write synthetic exports in each format, with no real conversation.
3. Import each one, labelled by source, with alternate versions as siblings.
4. Match an imported reply to a paste of the same reply, so the paste gains its witness, and check that another paste never matches.
5. Check that an import counts as a witness only when another capture path matches it.

## Acceptance criteria

- [ ] RULE-31-03. Each import is labelled by source, matched only by another capture path, and tested on synthetic exports.
- [ ] RULE-31-01. Every fixture is synthetic, and no export of a real account is committed.
- [ ] Alternate versions in an export become siblings.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete imports development/epics/epic-31-more-clients-and-imports/epic-31-more-clients-and-imports.spl --agent engineer
```

## Notes

[Design 6, copy per client](../../../../docs/design.md#copy-per-client) says pastes are kept and what matches each one.

The paste box and hotkey are in [E26-T04](../../epic-26-capture-paths/tickets/E26-T04-paste-and-hotkey.md). The evidence set refuses a second paste by one capture path ([E05-T02](../../epic-05-rule-sets/tickets/E05-T02-evidence-set.md)).

## Result

Pending. Scope to refine before starting.
