# E22-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E22-T01](E22-T01-mcp-library-check.md), [E22-T02](E22-T02-signing-check.md), [E22-T03](E22-T03-keychain-restore.md), [E22-T04](E22-T04-hostile-markdown.md) and [E22-T05](E22-T05-keychain-failed-run.md).

## Tasks

1. Check each RULE-22 condition against the Results of E22-T01 to E22-T04 and the owner's entry for the signing identity.
2. Re-run the probe tests on the Mac at the checked revision.
3. Check that no key, certificate or recovery key is in the repository or any Result.
4. Review CLAIM-22-01 to CLAIM-22-03 against the finding and the Results, and record each disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-22-01 to RULE-22-04. The MCP library, signing, keychain restore and hostile markdown checks each have a recorded result on the Mac.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-22-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-22-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-22-closure-ready` does not hold, `hence query why-not epic-22-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-22.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 24, 25 and 27 each assert `epic-22-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-22-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
