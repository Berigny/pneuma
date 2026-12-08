# E34-T02 · Make the shared-kind rule live

## Summary

**Role** engineer. **Target** the dormant shared-kind rule of the links set, made live as a new version. **Depends on** [E34-T01](E34-T01-kinds-dictionaries.md).

## Tasks

1. Write a new version of the links set in which a shared-category depth of 2 or more confirms a link.
2. Let the idle pass re-run under the new version within its budgets, writing each new link as an event.
3. Check that old events stay valid under their own version, and that relinking retires links an old path confirmed.

## Acceptance criteria

- [ ] RULE-34-02. Links confirmed by a shared kind come from a new links-set version, with every change an event.
- [ ] RULE-34-02. Each such event names the set version, and the verifier replays it.
- [ ] A shared mode alone still confirms nothing.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete shared-kind-links development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Design 5](../../../../docs/design.md#5-the-grade): a shared kind is one of three facts that confirm a link. [Foundation 11](../../../../docs/foundation.md#11-deferred) ships the rule dormant.

The links set is in [E05-T05](../../epic-05-rule-sets/tickets/E05-T05-links-set.md), and relinking with a new rule version in [E16-T02](../../epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md).

CLAIM-34-01 is reviewed against this ticket's cases.

## Result

Pending. Scope to refine before starting.
