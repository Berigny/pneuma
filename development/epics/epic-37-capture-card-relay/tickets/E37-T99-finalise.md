# E37-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E37-T02](E37-T02-relay-build.md).

## Tasks

1. Check each RULE-37 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that `relay-design-approved` links the owner's recorded decision and, if the relay is hosted, the accepted E35-T99.
4. Review CLAIM-37-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide the capture-card relay for claude.ai and ChatGPT, with relayed cards counted only once their witness arrives, the owner's hosting decision, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-37-01 to RULE-37-03. Capture cards in claude.ai and ChatGPT reach the vault through the relay with their witness, and accounts arrive with it if it is hosted.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-37-capture-card-relay/epic-37-capture-card-relay.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-37-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-37-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-37-closure-ready` does not hold, `hence query why-not epic-37-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-37.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-37-handoff-accepted` in its own plan, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-37-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
