# E34-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E34-T02](E34-T02-shared-kind-links.md), [E34-T03](E34-T03-record-cards.md), [E34-T07](E34-T07-constraint-adaptation-meaning.md) and [E34-T10](E34-T10-status-built-ins.md).

## Tasks

1. Check each RULE-34 condition against the ticket Results and their evidence, and the disposition of each item in [finding 03](../findings/03-ontology-integration.md).
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that every shared-kind link in the evidence has an event naming its links-set version.
4. Replay the descriptive and transition cases from the exported synthetic turn. Verify the later defeat, the original warranted result and the placement result for “exactly at”.
5. Record outstanding items with owners and follow-up tickets.
6. Review the three claims and hand off the kinds, shared-kind link events, subject traces, replay evidence, inline record cards and ticket Results.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-34-01 to RULE-34-07. The kind, link, subject trace, status, pass, replay and card cases pass.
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
hence task assert '(given claim-34-02-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-34-03-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-34-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-34-closure-ready` does not hold, `hence query why-not epic-34-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-34.contract.yaml) lists the rules and the open items.

[E40-T02](../../epic-40-shared-vocabularies/tickets/E40-T02-kind-profiles.md) uses this handoff. Its reviewer links this Result and records `epic-34-handoff-accepted` in the Epic 40 plan.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-34-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
