# E05-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E05-T06](E05-T06-decay-and-six-sets.md).

## Tasks

1. Check that F3 is pushed and CI is green on GitHub Actions at a revision that holds `73b4978` to `6efd922`.
2. Check each RULE-05 condition against the decide crate contract and the ticket Results.
3. Check the F3 milestone review of the rule sets, and that its findings are fixed or recorded.
4. Review CLAIM-05-01 against the findings and record its disposition.
5. On the owner's Mac, run this epic's part of [backfill.md](../../../backfill.md) once, then validate the plan.

## Acceptance criteria

- [ ] RULE-05-01 to RULE-05-03. The six final rule sets decide every named case (P1-P9, V1-V9, W1-W8, L1-L8, N1-N7) the same in Python and Rust, removal and shuffle pass on each set, and every part of every set changes some case.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root, once E04-T99 is accepted:

```sh
P=development/epics/epic-05-rule-sets/epic-05-rule-sets.spl
hence --version
hence query why-not epic-05-closure-ready "$P"
hence plan validate "$P" --strict
hence query explain epic-05-closure-ready "$P"
```

Run `why-not` before [backfill.md](../../../backfill.md) and the rest after it. Its block for Epics 04 to 06 runs this epic's commands once: it completes the six engineer tasks, asserts `contract-rules-hold`, `review-evidence-recorded` and `claim-05-01-reviewed`, and completes `finalise`. Do not run them again here. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epic 06 asserts `epic-05-handoff-accepted` once this ticket is accepted.

## Result

Pending. Ticket verification not run.

The review of F3.3a to F3.3f is recorded in decide.md (`a1369a6` to `6efd922`, with `f8e8d4c`). F3 was pushed to main in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is pending.
