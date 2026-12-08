# E39-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E39-T01](E39-T01-external-checkpoint-signing.md) and [E39-T02](E39-T02-key-rotation.md).

## Tasks

1. Check each RULE-39 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that every event and checkpoint in the evidence written before a rotation still verifies after it.
4. Review CLAIM-39-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide externally signed checkpoints, signing-key rotation with every earlier event still verifying, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-39-01 to RULE-39-03. Checkpoints carry an external signature, and keys rotate with every earlier event still verifying.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-39-checkpoint-signing-and-key-rotation/epic-39-checkpoint-signing-and-key-rotation.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-39-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-39-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-39-closure-ready` does not hold, `hence query why-not epic-39-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-39.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-39-handoff-accepted` in its own plan, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-39-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
