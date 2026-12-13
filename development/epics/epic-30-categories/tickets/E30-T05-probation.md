# E30-T05 · Open distinct categories on probation and keep them by use

## Summary

**Role** engineer. **Target** a new version of the distinctness set with automatic bands, and a probation set that keeps or retires a category from its use, both with cases. **Depends on** [E30-T02](E30-T02-category-rule-sets.md) and the owner's acceptance of [proposed growth](../../../../docs/proposed-growth.md) into design 8 (`growth-proposal-approved`).

## Tasks

1. Add the automatic bands to the distinctness set, as parameters of a new version, in whole counts:
   - at most 1/9 of the smaller count shared with every sibling;
   - the candidate covering at most 3/5 of its parent;
   - at least twice step 1's record count.

   Only the mutually exclusive outcome opens automatically. Same as, refinement and partial overlap still go to the person, and so do pairs and trios that need Motion or Measurements placements.
2. Write the probation set. An automatic opening is a default rule, "this category stands", whose overturn conditions are:
   - paired use below 6:5 against parent-only records;
   - movement toward durable below the parent's;
   - too little exposure after one extension;
   - a captured semantic assessment that defeats it.
3. Count paired use in plain code. Take each recall that returned both a probationary record and a record sharing only the parent, and count which one the captured, untainted reply verifiably used, once per citing session. Require at least 20 such recalls.
4. Count agreement across sessions. Each session with a paired recall votes once: for the category when its own counts meet 6:5, against it otherwise. A forked, resumed or continued session votes with its origin.
   - Of n votes with k for, keep needs 3 × k ≥ 2 × n.
   - 3 × k ≤ n agrees against it.
   - In between, the window is too little to judge.
   - At least 4 sessions must vote.
   - The count is taken over each category's own sessions, never composed from its parent's.
5. Count movement: the share of the category's records whose lowest level rose in the window, against the parent's records outside it.
6. Add the semantic assessment as a tool on the MCP server.
   - It asks a client's model whether the definition restates a sibling's, and to pick held-out members from among sibling records.
   - The hook captures the answers with the model version, the prompt hash and the input hashes.
   - The report can only defeat; it never opens or keeps a category.
7. Apply saturation from [E30-T06](E30-T06-record-tree.md):
   - a saturated category's record count counts toward neither keeping it nor its parent's paired use;
   - a probationary category saturated at the window's end is judged as it stands, never extended.

   Opening or retiring a category moves no record's level or score.
8. Write each outcome as an event naming the counts, the rule version and the model version. A retired slot stays dormant and is never reused. The person's claim, rename, merge or retirement outranks every rule here.
9. Run the checker, removal and shuffle on both sets. Cases cover:
   - kept;
   - one busy session for it and three against, which pooled counts alone would keep;
   - a forked session that does not add a vote;
   - sessions that do not agree, so the window is extended;
   - saturated at the window's end, judged without extension;
   - retired on use;
   - retired on movement;
   - extended once, then retired;
   - defeated by the assessment;
   - overruled by the person;
   - a report that tries to keep a category and supports nothing.

## Acceptance criteria

- [ ] RULE-30-04. A candidate opens without the person only when eligible and mutually exclusive under the automatic bands, and only on probation.
- [ ] RULE-30-04. Probation ends from paired use, movement and exposure, counted from logged facts in whole numbers; the semantic report can only defeat; the person's act outranks.
- [ ] RULE-30-04. Keeping needs at least two-thirds of independent sessions to agree, counted directly on the category's own sessions. Saturated volume counts toward nothing, and opening or retiring moves no record's level.
- [ ] RULE-30-02. Both sets pass the checker, removal and shuffle with their cases, and each outcome replays from the log seq, rule version and model version.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete probation development/epics/epic-30-categories/epic-30-categories.spl --agent engineer
```

## Notes

[Proposed growth](../../../../docs/proposed-growth.md), section 1, gives the rule and its starting values. [E30-T04](E30-T04-distinctness-calibration.md) calibrates them. Until the owner accepts the proposal, design 8's step 3 and RULE-30-01 hold, and this ticket does not start.

The score stays display-only (design 5). Movement reads the counted items the score is made of, never the score.

Outside tools' reports count only when captured (design 9). A model's judgement may propose or veto a meaning, never establish one.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:probation"
context = "epic-30"
goal = "A genuinely distinct category opens without waiting for the person, on probation, and stays only if its use beats the categories already open."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-30-04-open"
says = "Only an eligible candidate that is mutually exclusive under the automatic bands opens without the person, and only on probation."
artifacts = [{ path = "docs/proposed-growth.md", section = "1.2 When a candidate opens without the person" }]
checks = []
captured = []

[[claim]]
id = "rule-30-04-keep"
says = "Probation ends from counted paired use, movement and exposure; the semantic report can only defeat; the person's act outranks."
artifacts = [{ path = "docs/proposed-growth.md", section = "1.4 Leaving probation by use" }]
checks = []
captured = []

[[claim]]
id = "rule-30-04-agree"
says = "Keeping needs two-thirds of independent sessions to agree, counted on the category's own sessions; saturated volume counts toward nothing; opening moves no level."
artifacts = [{ path = "docs/proposed-growth.md", section = "1.4 Leaving probation by use" }, { path = "docs/proposed-growth.md", section = "1.5 Saturation" }]
checks = []
captured = []

[[claim]]
id = "rule-30-02-sets"
says = "The automatic bands and the probation set pass the checker, removal and shuffle, and every outcome replays."
artifacts = [{ path = "development/epics/epic-30-categories/epic-30.contract.yaml" }]
checks = []
captured = []
```
