# E34-T04 · Add subject transitions and rules

## Summary

**Role** engineer. **Target** the versioned subject walk and its typed rule set. **Depends on** [E34-T01](E34-T01-kinds-dictionaries.md).

## Tasks

1. Run the [synthetic spike](../../../../docs/spikes/subject-walk.md) and use its two paths as implementation cases.
2. Check kind addresses, path order and O/X passes in plain code. Permit S1 to end at node 3 and enter S2 when the recorded goal and applicability permit.
3. Build the subject rule set through `pneuma-decide` using `pneuma-rules`. Map the rule trace to assertion statuses and preserve prior default support through later fixed rules.

## Acceptance criteria

- [ ] RULE-34-03. S1 and S2 follow the contract. A missing premise leaves the claim open without blocking the next question.
- [ ] A checked overturn condition defeats a recommendation without deriving its opposite. Separately check explicit refutation, an unresolved conflict, an inapplicable claim and a fixed-rule conflict.
- [ ] A fixed rule over a default premise preserves the default support. An unsupported model proposal establishes no claim about the world.
- [ ] A subject walk through node 3 leaves the placement result for “exactly at” correct.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete subject-rules development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Subject walk contract §§1–3](../../../../docs/contracts/subject-walk.md) defines scope, transitions and status.

## Result

Planned. Implementation verification has not run.
