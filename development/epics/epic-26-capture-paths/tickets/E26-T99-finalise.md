# E26-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E26-T01](E26-T01-claude-code-plugin.md), [E26-T02](E26-T02-desktop-sessions.md), [E26-T03](E26-T03-desktop-capture-cards.md) and [E26-T04](E26-T04-paste-and-hotkey.md).

## Tasks

1. Check each RULE-26 condition against the Results of E26-T01 to E26-T04 and E19-T05's entry.
2. Check that every shipped path has a recorded pass, and every other path a not-shipped Result.
3. Re-run the scripted session on the Mac at the checked revision.
4. Review CLAIM-26-01 against the finding and the Results, and record its disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-26-01 to RULE-26-04. Each capture path the client tests passed writes captures through the ingester, and pastes stay saved, not yet in recall, until another path matches them.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-26-capture-paths/epic-26-capture-paths.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01; do hence task assert "(given claim-26-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-26-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-26-closure-ready` does not hold, `hence query why-not epic-26-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-26.contract.yaml) lists the rules.

Handoffs are whole-epic: Epic 29 asserts `epic-26-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-26-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
