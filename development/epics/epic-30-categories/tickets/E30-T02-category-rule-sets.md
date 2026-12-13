# E30-T02 · Write the eligibility, distinctness and reasoned-rule sets

## Summary

**Role** engineer. **Target** three new rule sets under `rules/`, with their cases. **Depends on** [E30-T01](E30-T01-category-claims.md).

## Tasks

1. Write the eligibility set from design 8 step 1, with the thresholds as parameters and every refusal reason as an overturn condition.
2. Write the distinctness suggestion set over the overlap bands, so that same as the parent outranks the others and conflicting bands suggest nothing.
3. Write the reasoned-rule set: each of the person's decisions as a default rule with its overturn condition, which only raises a notice.
4. Check that no rule whose facts are all inferred concludes eligibility, a band or an opening.
5. Run the checker, removal and shuffle on each set with hand-written cases.

## Acceptance criteria

- [ ] RULE-30-02. The eligibility, distinctness suggestion and reasoned-rule sets pass the checker, removal and shuffle with their cases.
- [ ] RULE-30-01. No rule opens or retires a category, and a case shows the checker refuses one that would.
- [ ] RULE-30-02. Each set is written to the vault as a rule-set record with its hash.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete category-rule-sets development/epics/epic-30-categories/epic-30-categories.spl --agent engineer
```

## Notes

[Design 9, what it decides](../../../../docs/design.md#what-it-decides) lists the three phase-2 decisions. [Inference proposes, determinism confirms](../../../../docs/design.md#inference-proposes-determinism-confirms) limits what inferred facts can conclude.

The first six sets and their cases are in [Epic 05](../../epic-05-rule-sets/README.md), checked by the loader and checker of [E02-T03](../../epic-02-rule-engine/tickets/E02-T03-rules-loader-and-checker.md). The bands are facts from [E04-T02](../../epic-04-place-and-match/tickets/E04-T02-overlap-bands.md).

CLAIM-30-01 is reviewed against this ticket's cases.

Since the owner accepted [proposed growth](../../../../docs/proposed-growth.md) into design 8 on 2026-12-13, [E30-T05](E30-T05-probation.md) adds the one automatic opening as a new version of the distinctness set and a probation set. This ticket's sets still open nothing.

## Result

Pending. Scope to refine before starting.
