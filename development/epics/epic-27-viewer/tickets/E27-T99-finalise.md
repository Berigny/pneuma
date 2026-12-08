# E27-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E27-T02](E27-T02-map-and-places.md), [E27-T03](E27-T03-retract-erase-export.md) and [E27-T04](E27-T04-run-report.md).

## Tasks

1. Check each RULE-27 condition against the Results of E27-T01 to E27-T04.
2. Re-run the viewer tests and E22-T04's hostile cases on the Mac at the checked revision.
3. Check the list of viewer actions against design 10.
4. Review CLAIM-27-01 against the finding and the Results, and record its disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-27-01 to RULE-27-04. The viewer shows the timeline, each record's why and what would overturn it, siblings and the map, and makes only place claims, retractions, erasure and export.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-27-viewer/epic-27-viewer.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01; do hence task assert "(given claim-27-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-27-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-27-closure-ready` does not hold, `hence query why-not epic-27-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-27.contract.yaml) lists the rules.

Handoffs are whole-epic: Epic 29 asserts `epic-27-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-27-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
