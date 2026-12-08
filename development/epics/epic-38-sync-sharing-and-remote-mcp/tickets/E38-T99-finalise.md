# E38-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E38-T03](E38-T03-sharing.md) and [E38-T04](E38-T04-remote-mcp.md).

## Tasks

1. Check each RULE-38 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that no sync in the evidence leaves two machines with different claims in force and no event saying why.
4. Review CLAIM-38-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide sync between machines with the stated merge rule, sharing and remote MCP within the scope the owner records, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-38-01 to RULE-38-04. Two machines sync a vault, claims made offline merge by the stated rule with no silent fork, and sharing and remote MCP meet the scope the owner records.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-38-sync-sharing-and-remote-mcp/epic-38-sync-sharing-and-remote-mcp.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-38-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-38-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-38-closure-ready` does not hold, `hence query why-not epic-38-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-38.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-38-handoff-accepted` in its own plan, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-38-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
