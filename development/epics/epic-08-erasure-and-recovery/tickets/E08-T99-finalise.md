# E08-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E08-T05](E08-T05-erase-one-and-gate-b.md), [E08-T06](E08-T06-recovery-key.md), [E08-T07](E08-T07-erasure-survives-restore.md) and [E08-T08](E08-T08-withdrawal.md).

## Tasks

1. Check each RULE-08 condition against the vault crate contract, the canary, the scenario and the ticket Results.
2. Re-run the canary, `erase-one` and the restore on a fresh checkout at the checked revision.
3. Check gate B's entry in `docs/decisions.md`, and the entries for questions 4, 7, 20 and 26.
4. Review CLAIM-08-01 to CLAIM-08-03 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-08-01 to RULE-08-07. Erasure leaves only listed traces, exports verify offline, a restore works from the recovery secret alone, and gate B is recorded in docs/decisions.md.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-08-07. Gate B's result, holds or amended, is recorded.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-08-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-08-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `gate-b-recorded` is asserted at [E08-T05](E08-T05-erase-one-and-gate-b.md). If `epic-08-closure-ready` does not hold, `hence query why-not epic-08-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-08.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 09, 16, 17 and 22 each assert `epic-08-handoff-accepted` once this ticket is accepted.

If gate B was amended rather than held, CLAIM-08-01 clears only after the owner's amendment is recorded and the reviewer rechecks it. The original finding stays.

## Result

Pending. Ticket verification not run.
