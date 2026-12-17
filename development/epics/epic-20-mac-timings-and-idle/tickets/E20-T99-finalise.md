# E20-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E20-T04](E20-T04-idle-settings.md).

## Tasks

1. Check each RULE-20 condition against the Results of E20-T01 to E20-T04 and the owner's entry in `docs/decisions.md`.
2. Re-run one measure of each kind on the Mac at the checked revision, and compare.
3. Check that no file of the four store crates or `evidence/` changed and every vault was synthetic.
4. Review CLAIM-20-01 and CLAIM-20-02 against the findings and the Results, and record each disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-20-01 to RULE-20-04. The full-flush cost, gate C's measures and the idle pass are timed on a Mac, and the idle-pass settings are the owner's recorded decision.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-20-04. `idle-settings-approved` rests on the owner's entry in `docs/decisions.md`.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-20-mac-timings-and-idle/epic-20-mac-timings-and-idle.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-20-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-20-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `idle-settings-approved` is asserted at [E20-T04](E20-T04-idle-settings.md). If `epic-20-closure-ready` does not hold, `hence query why-not epic-20-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-20.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epic 23 asserts `epic-20-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-20-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
