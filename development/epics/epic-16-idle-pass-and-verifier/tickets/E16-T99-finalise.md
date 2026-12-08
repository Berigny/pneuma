# E16-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E16-T03](E16-T03-full-verifier.md).

## Tasks

1. Check each RULE-16 condition against the idle and verify vectors, `idle-rerun` and the ticket Results.
2. Re-run `idle-rerun` twice and the verifier with every planted edit on a fresh checkout at the checked revision, on MemLog and SqliteLog.
3. Check the `docs/decisions.md` entries for the readings F10 takes: which acts are a joint use, and the name of a fall.
4. Review CLAIM-16-01 and CLAIM-16-02 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-16-01 to RULE-16-05. An idle-pass re-run writes nothing new, every regrade and relink is an event, and the full verifier finds every planted edit, delivering MVP (t), (b), (u), (g) and (x).
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-16-idle-pass-and-verifier/epic-16-idle-pass-and-verifier.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-16-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-16-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-16-closure-ready` does not hold, `hence query why-not epic-16-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-16.contract.yaml) lists the rules.

Handoffs are whole-epic: Epics 17 and 20 each assert `epic-16-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-16-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.
