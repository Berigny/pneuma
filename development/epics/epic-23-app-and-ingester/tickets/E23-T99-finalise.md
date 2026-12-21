# E23-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E23-T02](E23-T02-hook-spool.md), [E23-T03](E23-T03-idle-scheduling.md) and [E23-T04](E23-T04-licence-notices.md).

This work also requires [E45-T99](../../epic-45-rigour-review/tickets/E45-T99-finalise.md). Check `epic-45-handoff-accepted` in this plan.

## Tasks

1. Check each RULE-23 condition against the Results of E23-T01 to E23-T04.
2. Re-run the app tests and the network check on the Mac at the checked revision.
3. Check that the binary ships every notice and holds no account.
4. Review CLAIM-23-01 and CLAIM-23-02 against the finding and the Results, and record each disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-23-01 to RULE-23-05. One macOS binary runs the ingester as the vault's only writer, spools hook deliveries, schedules the idle pass and ships every licence notice, with no network connection.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-23-app-and-ingester/epic-23-app-and-ingester.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-23-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-23-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-23-closure-ready` does not hold, `hence query why-not epic-23-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-23.contract.yaml) lists the rules.

Handoffs are whole-epic: Epics 24 to 29 each assert `epic-23-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-23-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
