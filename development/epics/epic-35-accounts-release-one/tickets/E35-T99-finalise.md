# E35-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E35-T04](E35-T04-account-rule-tests.md).

## Tasks

1. Check each RULE-35 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that `account-service-approved` links the owner's recorded choice, and that each rule's test failed when its rule was broken.
4. Review CLAIM-35-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide release 1 of the account service with a test for each of auth.md section 5's rules, the desktop link and vault linking by signed challenge, and the ticket Results at the checked revision to Epics 36 and 38.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-35-01 to RULE-35-04. Release 1 of the account service passes every account rule's test, and a vault links to its DID by signed challenge.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-35-accounts-release-one/epic-35-accounts-release-one.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-35-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-35-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-35-closure-ready` does not hold, `hence query why-not epic-35-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-35.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: [Epic 36](../../epic-36-passkeys-and-outside-sign-ins/README.md) and [Epic 38](../../epic-38-sync-sharing-and-remote-mcp/README.md) each assert `epic-35-handoff-accepted` in their own plan once this ticket is accepted, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-35-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
