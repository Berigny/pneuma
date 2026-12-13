# E34-T01 · Open kinds in their parent's dictionary

## Summary

**Role** engineer. **Target** kinds of open categories, each in its parent's own dictionary. **Depends on** [E30-T99](../../epic-30-categories/tickets/E30-T99-finalise.md); inside this plan it is a root task (`no-deps-kinds-dictionaries`).

## Tasks

1. Confirm the kind opening cases and provide an open-kind fixture for the subject walk.
2. Give each open category its kinds dictionary: 26 slots, slot s using primes P[10s+i], read only under the parent's profile id.
3. Open a kind only through the category tools, at a free slot: by the person's refinement outcome, or, once the owner accepts [proposed growth](../../../../docs/proposed-growth.md), on probation as [E30-T05](../../epic-30-categories/tickets/E30-T05-probation.md) opens a category, kept or retired by the same paired use against the parent's other records and the same agreement across sessions. Kinds carry the saturation mark of [E30-T06](../../epic-30-categories/tickets/E30-T06-record-tree.md), and a full parent or a third-level kind grows no deeper. A retired kind's slot stays dormant.
4. Hold the depth limit: kinds nest at most two levels below their category.
5. Add the routes from a category to its kinds, to open kinds only.

## Acceptance criteria

- [ ] RULE-34-01. Kinds open in their parent's own dictionary, `pneuma-kinds-<parent>/0`, with 26 slots per open category to depth 3.
- [ ] RULE-34-01. A dictionary id is the SHA-256 of its canonical form, and a profile id names the parent by position, never by display name.
- [ ] A case refuses a fourth level and a slot beyond 26.
- [ ] If the proposal is accepted, a case opens a kind on probation, keeps one by use and retires one, whose slot is never reused.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete kinds-dictionaries development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Design 3, kinds](../../../../docs/design.md#kinds) gives the slots, the depth and the profile ids. [Design 8](../../../../docs/design.md#step-1-eligibility) gives a kind's eligibility.

Kinds reuse the tools and sets of [E30-T01](../../epic-30-categories/tickets/E30-T01-category-claims.md) and [E30-T02](../../epic-30-categories/tickets/E30-T02-category-rule-sets.md), and placement from [E04-T01](../../epic-04-place-and-match/tickets/E04-T01-place-crate.md).

## Result

Pending. Scope to refine before starting.
