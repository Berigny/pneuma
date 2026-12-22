# E30-T06 · Propose candidates from a record tree in the idle pass

## Summary

**Role** engineer. **Target** a deterministic record tree under each open category, built by the idle pass, whose branches are proposed as candidates. **Depends on** [E30-T02](E30-T02-category-rule-sets.md) and `growth-proposal-approved`, asserted on 2026-12-13 when the owner accepted [proposed growth](../../../../docs/proposed-growth.md) into design 8.

## Tasks

1. Write the tree's contract and Python reference:
   - an ultrametric clustering of a category's eligible records over their term ids;
   - linear in the record count, with no seed and no floats, such as Baire-metric clustering;
   - ties broken by record id;
   - the order of terms [E46-T03](../../epic-46-category-experiments/tickets/E46-T03-branch-study.md) recommends, once accepted, named in the rule version with its ties, its cost limit and what happens past the limit;
   - one order, taken at a named seq, held throughout a measuring window, with a rule for terms first seen inside it and for a record erased inside it.
2. Build it in the idle pass, within the pass's budgets. A re-run at the same seq, rule version and term key gives the same tree and writes nothing new.
3. Raise each branch that passes step 1's eligibility as a candidate defined by its record set, never by its words, through the same path as a model's proposal. The pass raises candidates and never opens one.
4. Keep the tree derived: it is rebuilt from the log, never sealed as evidence, and erasure removes a record from it with its other derived indexes.
5. Mark saturation for each category and period ([proposed growth](../../../../docs/proposed-growth.md), section 1.5). A record gained in the window adds something when a captured reply verifiably used it, its lowest level rose, or it began a new branch of the tree.
   - Of g records gained, at or above the floor, with a adding nothing: saturated when 3 × a ≥ 2 × g, open when 3 × a ≤ g, unchanged in between.
   - A parent with all six kind slots open or dormant is marked full.
   - Each change of mark is an event naming the counts and the rule version. The mark sets no grade, order or score.
6. Let the mark steer the pass:
   - under a saturated category, raise its tree's eligible branches as candidate kinds first;
   - if it has none, raise nothing there until the mark clears;
   - under a full parent or at the third level, raise nothing deeper.
7. Write vectors that agree in Python and Rust, plus tests for:
   - a planted three-branch set;
   - two orders of the same records;
   - an erased record, before and inside a measuring window;
   - records added inside a window, which move no branch that already exists;
   - a category past the order's cost limit;
   - a run with its budget cut short, which resumes;
   - a category whose gains stop adding anything, marked saturated, with its branches raised first;
   - an exhausted category with no eligible branch, which raises nothing;
   - gains at the boundary, where the mark holds and does not flap.

## Acceptance criteria

- [ ] RULE-30-05. The tree is deterministic, replays from the log, uses no seed and no floats, and agrees in Python and Rust.
- [ ] RULE-30-05. Each candidate it raises is a record set, never a word, and passes only to eligibility; the pass opens nothing.
- [ ] RULE-30-05. The order of terms is named and versioned, one order holds throughout a measuring window, and its cost stays within the stated limit.
- [ ] Erasure removes a record from the tree, and a re-run writes nothing new.
- [ ] RULE-30-05. Saturation is marked per category from logged facts at two-thirds and one-third in whole counts, holds in between, and steers the pass to grow below and never deeper than the caps.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete record-tree development/epics/epic-30-categories/epic-30-categories.spl --agent engineer
```

## Notes

[Proposed growth](../../../../docs/proposed-growth.md), section 1.1. Design 8's map already lets the idle pass "raise a candidate, never open one". Words are never primes (design 3): the tree reads term ids, and a candidate carries record ids.

Learned tree models (v-PuNNs, padic-ml) fit a given tree with seeded float optimisers. They can encode a stable tree later but may not decide (proposal, section 1.1).

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:record-tree"
context = "epic-30"
goal = "The idle pass proposes candidate categories from a deterministic record tree, as record sets, and opens nothing."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-30-05-tree"
says = "The record tree is deterministic, seedless and integer, replays from the log, and agrees in Python and Rust."
artifacts = [{ path = "docs/design.md", section = "Candidates from the record tree" }]
checks = []
captured = []

[[claim]]
id = "rule-30-05-order"
says = "The order of terms is named and versioned, one order holds throughout a measuring window, and its cost stays within the stated limit."
artifacts = [{ path = "docs/design.md", section = "Candidates from the record tree" }]
checks = []
captured = []

[[claim]]
id = "rule-30-05-saturation"
says = "Saturation is marked per category from logged facts at two-thirds and one-third in whole counts, holds in between, and steers the pass below and never past the caps."
artifacts = [{ path = "docs/design.md", section = "Saturation" }]
checks = []
captured = []

[[claim]]
id = "rule-30-05-propose"
says = "Each candidate is a record set that passes only to eligibility; the pass opens nothing, and erasure removes a record from the tree."
artifacts = [{ path = "development/epics/epic-30-categories/epic-30.contract.yaml" }]
checks = []
captured = []
```
