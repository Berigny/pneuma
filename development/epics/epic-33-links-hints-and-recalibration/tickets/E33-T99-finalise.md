# E33-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E33-T01](E33-T01-similarity-proposed-links.md) and [E33-T02](E33-T02-decay-recalibration.md).

## Tasks

1. Check each RULE-33 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that no link in the evidence stands on similarity alone, and that the recalibration is a new rule version.
4. Review CLAIM-33-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide similarity-proposed links confirmed only by the links set, the decay windows and counting checks recalibrated by replay as a new rule version, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-33-01 to RULE-33-03. Similarity-proposed links are confirmed only by the rule engine, and decay and counting are recalibrated by replay as a new rule version.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-33-links-hints-and-recalibration/epic-33-links-hints-and-recalibration.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-33-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-33-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-33-closure-ready` does not hold, `hence query why-not epic-33-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-33.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-33-handoff-accepted` in its own plan, with a link to this Result.

E33-T03 is a stretch task and is not part of the closure.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-33-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
