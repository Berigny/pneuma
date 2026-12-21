# E30-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E30-T03](E30-T03-logged-open-and-loaded-sets.md), [E30-T04](E30-T04-distinctness-calibration.md), [E30-T05](E30-T05-probation.md) and [E30-T06](E30-T06-record-tree.md).

This work also requires [E46-T99](../../epic-46-category-experiments/tickets/E46-T99-finalise.md). Check `epic-46-handoff-accepted` in this plan.

## Tasks

1. Check each RULE-30 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that every category outcome in the evidence was the person's, and that the calibrated bands are a new rule version.
4. Review CLAIM-30-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide the category claims and their tools, the eligibility, distinctness suggestion and reasoned-rule sets with their cases, `Open` built from logged decisions, rule sets loaded from the vault, the calibrated bands as a new rule version, and the ticket Results at the checked revision to Epic 34.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-30-01 to RULE-30-03. Category claims, budgets and the eligibility, distinctness and reasoned-rule sets pass their cases, and calibrated distinctness bands are recorded.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-30-categories/epic-30-categories.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-30-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-30-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-30-closure-ready` does not hold, `hence query why-not epic-30-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-30.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: [Epic 34](../../epic-34-kinds/README.md) asserts `epic-30-handoff-accepted` in its own plan once this ticket is accepted, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-30-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
