# E25-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E25-T02](E25-T02-device-lock.md), [E25-T03](E25-T03-recovery-screens.md) and [E25-T04](E25-T04-signed-binary.md).

## Tasks

1. Check each RULE-25 condition against the Results of E25-T01 to E25-T04 and the owner's passphrase entry.
2. Re-run the key tests and a restore on the Mac at the checked revision.
3. Check that no key, certificate or recovery key is in the repository, a log or any Result.
4. Review CLAIM-25-01 against the finding and the Results, and record its disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-25-01 to RULE-25-03. The vault key lives in the keychain behind the signer, the optional lock works, the recovery key is shown once and restores the vault, and the binary is signed.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-25-keys-and-signing/epic-25-keys-and-signing.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01; do hence task assert "(given claim-25-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-25-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-25-closure-ready` does not hold, `hence query why-not epic-25-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-25.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epic 29 asserts `epic-25-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-25-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
