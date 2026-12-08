# E15-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E15-T03](E15-T03-get-brief-and-two-clients.md) and [E15-T04](E15-T04-views.md).

## Tasks

1. Check each RULE-15 condition against the recall vectors, the harness report, `two-clients` and the ticket Results.
2. Re-run `two-clients` and the harness on a fresh checkout at the checked revision, on MemLog and SqliteLog.
3. Check the recall measure in the `scale` job's `timings.json`, and gate C's re-check in `docs/decisions.md`.
4. Check the entries for questions 16 and 27 in `docs/decisions.md`.
5. Review CLAIM-15-01 to CLAIM-15-03 against the findings and the Results, and record each disposition.
6. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-15-01 to RULE-15-06. Recall in full delivers MVP (a), (d), (i), (m), (n), (o), (r) with the test model and (v), and the recall measure stays within gate C's limit.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-15-02. Gate C's recall re-check at F9.1a is recorded in docs/decisions.md.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-15-recall-in-full/epic-15-recall-in-full.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-15-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-15-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `gate-c-recorded` is asserted at [E15-T01](E15-T01-exact-half.md). If `epic-15-closure-ready` does not hold, `hence query why-not epic-15-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-15.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 16 and 17 each assert `epic-15-handoff-accepted` once this ticket is accepted.

If gate C's re-check needed an amendment, CLAIM-15-01 clears only after the amendment is recorded and the reviewer rechecks it. The original finding stays.

## Result

Pending. Ticket verification not run.
