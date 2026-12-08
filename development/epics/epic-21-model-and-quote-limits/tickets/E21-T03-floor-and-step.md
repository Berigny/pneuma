# E21-T03 · Set the inferred floor and the similarity step

## Summary

**Role** engineer. **Target** a proposed inferred floor and similarity step for the candidate put forward, as a setting with its record. **Depends on** [E21-T01](E21-T01-model-comparison.md) and [E21-T02](E21-T02-quote-labelling.md).

## Tasks

1. Score the pairs of E21-T02 with the candidate E21-T01 puts forward, in hundredths, as `pneuma-similar` rounds them.
2. Propose the inferred floor from the lists and the labels, and record how it was set.
3. Check whether the 0.01 step separates the labelled cases, and propose keeping or changing it.
4. Record both as a proposed setting, citing the lists and labels they rest on.

## Acceptance criteria

- [ ] RULE-21-04. Floor and step proposed as a setting with its record.
- [ ] RULE-21-04. The proposal cites E21-T01's lists and E21-T02's labels.
- [ ] RULE-21-01. No content is committed.

## Verification

On the owner's Mac, from the repository root:

```sh
git status --porcelain
```

Keep the proposal and its method in the Result. Then `HENCE_AGENT=engineer hence task complete floor-and-step development/epics/epic-21-model-and-quote-limits/epic-21-model-and-quote-limits.spl --agent engineer`.

## Notes

Items 3 and 8 in [design 12](../../../../docs/design.md#still-to-decide), and the similarity row of [foundation 11](../../../../docs/foundation.md#11-deferred): the floor needs labelled results.

Scores are hundredths, rounded down, and the floor and the limit of 5 for `inferred[]` are parameters ([E09-T01](../../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)).

The docs do not say how the floor is read from the labels. The method used is recorded with the proposal, so the owner can judge it.

## Result

Pending. Ticket verification not run.
