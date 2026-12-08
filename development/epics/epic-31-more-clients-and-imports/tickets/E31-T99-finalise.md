# E31-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E31-T01](E31-T01-more-client-hooks.md) and [E31-T02](E31-T02-imports.md).

## Tasks

1. Check each RULE-31 condition against the ticket Results and their evidence.
2. Independently exercise the exit check on a fresh checkout at the checked revision.
3. Check that each client and import has its own passing tests on synthetic fixtures.
4. Review CLAIM-31-01 against the findings and the Results, and record its disposition.
5. Record outstanding items with owners and follow-up tickets.
6. Provide the Codex CLI, Cursor and Gemini CLI capture paths and the claude.ai, ChatGPT and audit-log imports, each with its own tests and synthetic fixtures, and the ticket Results at the checked revision.
7. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-31-01 to RULE-31-03. Codex, Cursor and Gemini CLI capture, and claude.ai, ChatGPT and audit-log imports load, each with its own tests.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-31-more-clients-and-imports/epic-31-more-clients-and-imports.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-31-01-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-31-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-31-closure-ready` does not hold, `hence query why-not epic-31-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-31.contract.yaml) lists the rules and the open items.

No later epic names this handoff yet. If one does, its reviewer asserts `epic-31-handoff-accepted` in its own plan, with a link to this Result.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-31-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Scope to refine before starting.
