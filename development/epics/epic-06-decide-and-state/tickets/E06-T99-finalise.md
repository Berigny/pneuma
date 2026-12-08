# E06-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E06-T04](E06-T04-state-replay.md).

## Tasks

1. Check that F3 is pushed and CI is green on GitHub Actions at a revision that holds `943d46c` to `665f331`, F3.6 (`42a5e35` to `cce1f56`) and the state review's fixes (`024c855` to `c98010e`).
2. Check each RULE-06 condition against the decide and state crate contracts and the ticket Results.
3. Check the F3 milestone review of `pneuma-decide` and `pneuma-state`, and that its findings are fixed or recorded.
4. Review CLAIM-06-01 and CLAIM-06-02 against the findings, reading 40 included, and record their dispositions.
5. On the owner's Mac, run this epic's part of [backfill.md](../../../backfill.md) once, then validate the plan.

## Acceptance criteria

- [ ] RULE-06-01 to RULE-06-03. pneuma-decide loads only shipped sets whose hashes equal CER's canon::digest, and the state fold replays: incremental equals scratch at every seq and a re-run writes nothing new.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root, once the recheck of the state review's fixes is recorded and E05-T99 is accepted:

```sh
P=development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl
hence --version
hence query why-not epic-06-closure-ready "$P"
hence plan validate "$P" --strict
hence query explain epic-06-closure-ready "$P"
```

Run `why-not` before [backfill.md](../../../backfill.md) and the rest after it. Its block for Epics 04 to 06 runs this epic's commands once: it completes the four engineer tasks, asserts `contract-rules-hold`, `review-evidence-recorded`, `claim-06-01-reviewed` and `claim-06-02-reviewed`, and completes `finalise`. Do not run them again here. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epic 07 asserts `epic-06-handoff-accepted` once this ticket is accepted.

## Result

Pending. Ticket verification not run.

F3.4 to F3.6 were pushed to main in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. The recheck of the state review's fixes (`024c855` to `c98010e`) and the F3 milestone review are pending.
