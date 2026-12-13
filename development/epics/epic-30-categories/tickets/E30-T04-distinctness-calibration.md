# E30-T04 · Calibrate the distinctness bands

## Summary

**Role** engineer. **Target** the distinctness bands of design 8, as a new version of the distinctness set. **Depends on** [E30-T02](E30-T02-category-rule-sets.md) and [E30-T05](E30-T05-probation.md).

## Tasks

1. Agree with the owner how real overlaps are read: on the owner's Mac, with only counts and the new rule version committed.
2. Confirm or change the 4/5 and 1/5 bands, and say for a pair or trio whether each parent's share counts in turn or their union's.
3. Say whether to suggest anything when a sibling lies inside the candidate.
4. Check that one passage written in two languages lands once, with a model that reads both.
5. Calibrate the automatic bands (1/9, 3/5, twice the count), the 6:5 use margin, the 20-recall and 4-session floor, the 7-period probation window, and the saturation window with its floor on records gained, on the same overlaps ([proposed growth](../../../../docs/proposed-growth.md), section 1.6). The two-thirds and one-third thresholds of agreement and saturation are fixed and are not calibrated.
6. Write the result as new versions of the distinctness and probation sets, and record design 12 item 11's answer if the owner decides it.

## Acceptance criteria

- [ ] RULE-30-02. The bands are confirmed or changed on real overlaps, one passage in two languages lands once, and the result is a new rule version.
- [ ] RULE-30-04. The automatic bands, the use margin, the exposure floor and the probation window are confirmed or changed on real overlaps, as new rule versions.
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
