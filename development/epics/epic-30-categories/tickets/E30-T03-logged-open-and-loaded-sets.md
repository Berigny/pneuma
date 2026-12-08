# E30-T03 · Build Open from logged decisions and load sets from the vault

## Summary

**Role** engineer. **Target** the place API's `Open` input and the rule-set loader. **Depends on** [E30-T02](E30-T02-category-rule-sets.md).

## Tasks

1. Build `Open` from the logged category decisions as of the run's seq, in place of `Open::none()`.
2. Load each rule set from its record in the vault, and check its hash before use.
3. Write a person-tuned set as a new version, so old events stay valid under their own version.
4. Check that opening a category later moves no record, since the default place is stored with the capture.

## Acceptance criteria

- [ ] RULE-30-02. `Open` is built from logged category decisions, and rule sets load from their records in the vault, with person-tuned sets as new versions.
- [ ] RULE-30-02. A loaded set whose hash does not match is refused, and a case shows it.
- [ ] A replay at an earlier seq gives the `Open` of that seq.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete logged-open-and-loaded-sets development/epics/epic-30-categories/epic-30-categories.spl --agent engineer
```

## Notes

[Foundation 11](../../../../docs/foundation.md#11-deferred) defers both items to phase 2. It leaves `Open` as a place input ([E04-T01](../../epic-04-place-and-match/tickets/E04-T01-place-crate.md)) and rule-set records written to the vault ([E07-T02](../../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md)).

[Design 9](../../../../docs/design.md#how-a-decision-is-recorded-and-replayed): rule sets are data, and a new rule version is its own event.

## Result

Pending. Scope to refine before starting.
