# E24-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E24-T04](E24-T04-stdout-and-protocol-checks.md).

## Tasks

1. Check each RULE-24 condition against the Results of E24-T01 to E24-T04 and the CI runs.
2. Re-run the server tests and the canary on the Mac at the checked revision.
3. Check that no tool holds decision logic of its own.
4. Review CLAIM-24-01 against the finding and the Results, and record its disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-24-01 to RULE-24-05. The MCP server serves every read and write tool over stdio, with stdout for the protocol only, refusals as tool results and codes as strings in every protocol revision.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-24-mcp-server/epic-24-mcp-server.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01; do hence task assert "(given claim-24-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-24-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-24-closure-ready` does not hold, `hence query why-not epic-24-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-24.contract.yaml) lists the rules.

Handoffs are whole-epic: Epics 26 and 29 each assert `epic-24-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-24-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
