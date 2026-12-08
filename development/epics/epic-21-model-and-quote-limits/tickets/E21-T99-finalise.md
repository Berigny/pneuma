# E21-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E21-T04](E21-T04-model-and-limits-record.md).

## Tasks

1. Check each RULE-21 condition against the Results of E21-T01 to E21-T04 and the owner's entries in `docs/decisions.md`.
2. Check that no test text is in the repository or its history since this epic started.
3. Check that `test-text-approved` and `model-choice-approved` were asserted after their entries.
4. Review CLAIM-21-01 and CLAIM-21-02 against the findings and the Results, and record each disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-21-01 to RULE-21-04. The similarity model, the inferred floor and step, and the quote limits are chosen from recorded comparisons and at least 300 labelled pairs.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-21-01. `test-text-approved` and `model-choice-approved` rest on the owner's entries in `docs/decisions.md`.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-21-model-and-quote-limits/epic-21-model-and-quote-limits.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-21-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-21-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `test-text-approved` is asserted before [E21-T01](E21-T01-model-comparison.md), and `model-choice-approved` at [E21-T04](E21-T04-model-and-limits-record.md). If `epic-21-closure-ready` does not hold, `hence query why-not epic-21-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-21.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epic 28 asserts `epic-21-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-21-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
