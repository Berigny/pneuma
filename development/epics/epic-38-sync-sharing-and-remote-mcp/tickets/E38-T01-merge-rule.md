# E38-T01 · State and test the merge rule

## Summary

**Role** engineer. **Target** a merge rule for claims made on different machines, written as a rule set. **Depends on** [E35-T99](../../epic-35-accounts-release-one/tickets/E35-T99-finalise.md); inside this plan it is a root task (`no-deps-merge-rule`).

## Tasks

1. Refine the scope with the owner, and state the merge rule.
2. Write it as a rule set over the claims each machine logged, so that the result never depends on which machine syncs first.
3. Write a merge event naming the set and why, for every claim whose standing changes.
4. Run the checker, removal and shuffle on the set with hand-written cases, including conflicting place claims made offline.

## Acceptance criteria

- [ ] RULE-38-01. A merge rule for claims made on different machines is written as a rule set with removal and shuffle cases, and no fork is silent.
- [ ] RULE-38-01. After a merge both machines hold the same claims in force, and a case shows each change has its event.
- [ ] The person's claim still outranks a model's and the default.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete merge-rule development/epics/epic-38-sync-sharing-and-remote-mcp/epic-38-sync-sharing-and-remote-mcp.spl --agent engineer
```

## Notes

[Design 10, later phases](../../../../docs/design.md#later-phases) asks for the rule, and [design 11](../../../../docs/design.md#11-risks) names the fork.

The place set is in [E05-T01](../../epic-05-rule-sets/tickets/E05-T01-decide-reference-and-place-set.md). CLAIM-38-01 is reviewed against this ticket's cases.

## Result

Pending. Scope to refine before starting.
