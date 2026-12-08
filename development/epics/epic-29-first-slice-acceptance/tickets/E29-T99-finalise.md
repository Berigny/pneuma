# E29-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E29-T05](E29-T05-mvp-record.md).

## Tasks

1. Check each RULE-29 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that every MVP check (a) to (y) has a result in [E29-T05](E29-T05-mvp-record.md), and that each one that does not pass has the owner's recorded reason.
4. Review CLAIM-29-01 and CLAIM-29-02 against the findings and the Results, and record each disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide the results of MVP checks (a) to (y) on the real app, with each check's evidence, the owner's recorded reason for any check that does not pass, and the ticket Results at the checked revision to Epics 30, 31, 32, 33, 35, 37 and 39.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-29-01 to RULE-29-04. Every MVP check (a) to (y) passes on the real app, or the owner has recorded why one does not.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-29-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-29-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-29-closure-ready` does not hold, `hence query why-not epic-29-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-29.contract.yaml) lists the rules.

Handoffs are whole-epic: [Epic 30](../../epic-30-categories/README.md), [Epic 31](../../epic-31-more-clients-and-imports/README.md), [Epic 32](../../epic-32-windows-linux-and-mirror/README.md), [Epic 33](../../epic-33-links-hints-and-recalibration/README.md), [Epic 35](../../epic-35-accounts-release-one/README.md), [Epic 37](../../epic-37-capture-card-relay/README.md) and [Epic 39](../../epic-39-checkpoint-signing-and-key-rotation/README.md) each assert `epic-29-handoff-accepted` in their own plan once this ticket is accepted, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-29-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
