# E28-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E28-T03](E28-T03-inferred-list-check.md).

## Tasks

1. Check each RULE-28 condition against the Results of E28-T01 to E28-T03.
2. Re-run the inferred-list check on the Mac at the checked revision.
3. Check the model version in the run stamps and the model's notice in the shipped notices.
4. Review CLAIM-28-01 against the finding and the Results, and record its disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-28-01 to RULE-28-03. The chosen similarity model runs on the Mac with its floor and step, and returns the same inferred list for the same query, index and model.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-28-similarity-runtime/epic-28-similarity-runtime.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01; do hence task assert "(given claim-28-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-28-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-28-closure-ready` does not hold, `hence query why-not epic-28-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-28.contract.yaml) lists the rules.

Handoffs are whole-epic: Epic 29 asserts `epic-28-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-28-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
