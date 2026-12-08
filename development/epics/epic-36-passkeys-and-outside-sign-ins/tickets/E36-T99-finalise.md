# E36-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E36-T03](E36-T03-microsoft-sign-in.md).

## Tasks

1. Check each RULE-36 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that each kept OIDC check has a test that failed when the check was removed.
4. Review CLAIM-36-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide passkeys, Google sign-in and Microsoft sign-in, each with the account rules' tests and the kept OIDC checks, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-36-01 to RULE-36-03. Passkeys and the Google and Microsoft sign-ins pass the account rules' tests and the kept OIDC checks.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-36-passkeys-and-outside-sign-ins/epic-36-passkeys-and-outside-sign-ins.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-36-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-36-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-36-closure-ready` does not hold, `hence query why-not epic-36-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-36.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-36-handoff-accepted` in its own plan, with a link to this Result.

E36-T04 is a stretch task and is not part of the closure.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-36-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
