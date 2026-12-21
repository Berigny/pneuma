# E17-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E17-T02](E17-T02-content-canary.md), [E17-T03](E17-T03-workspace-mutants.md) and [E17-T04](E17-T04-mvp-suite.md).

This work also requires [E44-T99](../../epic-44-replay-and-admission/tickets/E44-T99-finalise.md). Check `epic-44-handoff-accepted` in this plan.

## Tasks

1. Check each RULE-17 condition against the checklist run, the canary, the mutants run, the MVP suite and the ticket Results.
2. Re-run the MVP suite and the checklist on a fresh checkout at the checked revision.
3. Check gate D's entry and the owner's review of questions 2 and 5 in `docs/decisions.md`.
4. Review CLAIM-17-01 to CLAIM-17-03 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-17-01 to RULE-17-07. Gate D holds as a checklist CI runs, the content canary finds nothing, no mutant is unexplained, and every CI-runnable MVP check passes on both log kinds.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-17-02. Gate D's result is recorded in docs/decisions.md.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-17-freeze-and-hardening/epic-17-freeze-and-hardening.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-17-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-17-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `gate-d-recorded` is asserted at [E17-T01](E17-T01-contract-freeze-gate-d.md). If `epic-17-closure-ready` does not hold, `hence query why-not epic-17-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-17.contract.yaml) lists the rules and the open item.

Handoffs are whole-epic: Epic 23 asserts `epic-17-handoff-accepted` once this ticket is accepted. This ends the foundation.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-17-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
