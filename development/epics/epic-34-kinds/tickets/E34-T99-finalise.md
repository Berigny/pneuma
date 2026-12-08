# E34-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E34-T02](E34-T02-shared-kind-links.md) and [E34-T03](E34-T03-record-cards.md).

## Tasks

1. Check each RULE-34 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that every shared-kind link in the evidence has an event naming its links-set version.
4. Review CLAIM-34-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide kinds in their parents' own dictionaries, the shared-kind rule live as a new links-set version, inline record cards, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-34-01 to RULE-34-03. Kinds open in their parent's dictionary, and the shared-kind rule confirms links as a new links-set version.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-34-kinds/epic-34-kinds.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-34-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-34-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-34-closure-ready` does not hold, `hence query why-not epic-34-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-34.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-34-handoff-accepted` in its own plan, with a link to this Result.

E34-T04 is a stretch task and is not part of the closure.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-34-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
