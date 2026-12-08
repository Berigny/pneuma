# E07-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E07-T08](E07-T08-three-turns-spine.md).

## Tasks

1. Check each RULE-07 condition against the vault and screen crate contracts, the spine and the ticket Results.
2. Run the spine on a fresh checkout at the checked revision, on MemLog and SqliteLog.
3. Check that questions 10, 14, 18, 24 and 25 each have an entry in `docs/decisions.md`, and that question 28 still stands at its default (`docs/decisions.md`, 2026-12-08), or that the owner's choice of the batch marker is recorded and RULE-07-09 dropped.
4. Review CLAIM-07-01 to CLAIM-07-03 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-07-01 to RULE-07-09. The three-turns spine passes checks 1-12 on MemLog and SqliteLog.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-07-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-07-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-07-closure-ready` does not hold, `hence query why-not epic-07-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-07.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 08, 09, 14, 15 and 20 each assert `epic-07-handoff-accepted` once this ticket is accepted.

An overturn condition shown in review is recorded here and asserted in the plan. The reviewer records the remediation fact only after rechecking the fix, and keeps the original finding.

## Result

Pending. Ticket verification not run.
