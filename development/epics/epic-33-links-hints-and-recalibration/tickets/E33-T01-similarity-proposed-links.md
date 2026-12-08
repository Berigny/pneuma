# E33-T01 · Propose links from similarity in the idle pass

## Summary

**Role** engineer. **Target** similarity neighbours as a proposal source of the idle pass, confirmed only by the links set. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-similarity-proposed-links`).

## Tasks

1. Add similarity neighbours to the pairs the idle pass proposes, read from the index at the run's seq.
2. List each proposed pair and the model version in the run report, and have a re-run read them from the log.
3. Confirm a proposed pair only through the links set, on a shared kind, a verified quote or citation, or the person's joint use.
4. Check that a pair proposed by similarity alone changes no grade and adds no link item.

## Acceptance criteria

- [ ] RULE-33-01. The idle pass proposes links from similarity, and only the links set confirms them, each as an event.
- [ ] RULE-33-01. A case shows that a link never stands on similarity alone, and that no similarity score reaches a rule.
- [ ] A re-run on the same log seq, rule version, model version and period writes nothing new.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete similarity-proposed-links development/epics/epic-33-links-hints-and-recalibration/epic-33-links-hints-and-recalibration.spl --agent engineer
```

## Notes

[Design 5](../../../../docs/design.md#5-the-grade) lists what the idle pass proposes and what confirms a link. [Design 7](../../../../docs/design.md#the-similarity-half): similarity is never evidence.

The idle pass and links are in [E16-T01](../../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) and [E16-T02](../../epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md), the links set in [E05-T05](../../epic-05-rule-sets/tickets/E05-T05-links-set.md), and the index in [E28-T02](../../epic-28-similarity-runtime/tickets/E28-T02-floor-step-and-index.md).

CLAIM-33-01 is reviewed against this ticket's cases.

## Result

Pending. Scope to refine before starting.
