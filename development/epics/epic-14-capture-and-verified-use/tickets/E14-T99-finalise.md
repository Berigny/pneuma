# E14-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E14-T05](E14-T05-model-written-records.md) and [E14-T07](E14-T07-capture-gaps.md).

## Tasks

1. Check each RULE-14 condition against the capture vectors, the four scenarios and the ticket Results.
2. Re-run `pastes-and-siblings`, `outside-read`, `quoting-turns` and `supersede-chain` on a fresh checkout at the checked revision, on MemLog and SqliteLog.
3. Check the `docs/decisions.md` entries for the readings F8 takes: the tool-name mapping, the copy-group cut and the session of model-written records.
4. Review CLAIM-14-01 to CLAIM-14-03 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-14-01 to RULE-14-06. Capture in full and verified use pass their vectors and scenarios, delivering MVP (p), (l), (q), (s) and (j) and the write sides of (b) and (w).
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-14-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-14-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-14-closure-ready` does not hold, `hence query why-not epic-14-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-14.contract.yaml) lists the rules.

Handoffs are whole-epic: Epic 15 asserts `epic-14-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-14-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
