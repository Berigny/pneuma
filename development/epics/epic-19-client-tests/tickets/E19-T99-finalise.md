# E19-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E19-T05](E19-T05-capture-paths-record.md).

## Tasks

1. Check each RULE-19 condition against the Results of E19-T01 to E19-T05 and the owner's entry in `docs/decisions.md`.
2. Check that no captured payload, export or attached file is in the repository.
3. Check that each chosen path has a recorded pass, and that `capture-paths-approved` was asserted after the entry.
4. Review CLAIM-19-01 and CLAIM-19-02 against the findings and the Results, and record each disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-19-01 to RULE-19-04. Each phase 0 client and capture-card test has a recorded result, and the first slice's capture paths are the owner's recorded decision.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-19-03. `capture-paths-approved` rests on the owner's entry in `docs/decisions.md`.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-19-client-tests/epic-19-client-tests.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-19-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-19-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `capture-paths-approved` is asserted at [E19-T05](E19-T05-capture-paths-record.md). If `epic-19-closure-ready` does not hold, `hence query why-not epic-19-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-19.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epic 26 asserts `epic-19-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-19-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
