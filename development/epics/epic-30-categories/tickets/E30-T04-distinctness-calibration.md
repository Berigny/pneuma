# E30-T04 · Calibrate the distinctness bands

## Summary

**Role** engineer. **Target** the distinctness bands of design 8, as a new version of the distinctness set. **Depends on** [E30-T02](E30-T02-category-rule-sets.md).

## Tasks

1. Agree with the owner how real overlaps are read: on the owner's Mac, with only counts and the new rule version committed.
2. Confirm or change the 4/5 and 1/5 bands, and say for a pair or trio whether each parent's share counts in turn or their union's.
3. Say whether to suggest anything when a sibling lies inside the candidate.
4. Check that one passage written in two languages lands once, with a model that reads both.
5. Write the result as a new version of the distinctness set, and record design 12 item 11's answer if the owner decides it.

## Acceptance criteria

- [ ] RULE-30-02. The bands are confirmed or changed on real overlaps, one passage in two languages lands once, and the result is a new rule version.
- [ ] RULE-30-02. The new version passes the checker, removal and shuffle, and old events stay valid under their own version.
- [ ] No record text or real chat is committed.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete distinctness-calibration development/epics/epic-30-categories/epic-30-categories.spl --agent engineer
```

## Notes

[Design 12 item 4](../../../../docs/design.md#still-to-decide) and [design 8, step 2](../../../../docs/design.md#step-2-the-distinctness-test) give the bands and what to calibrate.

[Foundation 11](../../../../docs/foundation.md#11-deferred): the two-language case needs a model that reads both languages, and real records.

[AGENTS.md](../../../../AGENTS.md#data) allows only synthetic data in tests and forbids committing real conversations.

## Result

Pending. Scope to refine before starting.
