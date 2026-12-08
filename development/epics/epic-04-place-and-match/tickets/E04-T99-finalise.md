# E04-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E04-T02](E04-T02-overlap-bands.md) and [E04-T03](E04-T03-match-part-one.md).

## Tasks

1. Check that F3 is pushed and CI is green on GitHub Actions at a revision that holds `596bbad` to `8069dc8`.
2. Check each RULE-04 condition against the place and match crate contracts and the ticket Results.
3. Check the F3 milestone review of place and match, and that its findings are fixed or recorded.
4. Review CLAIM-04-01 and CLAIM-04-02 against the findings and record each disposition.
5. On the owner's Mac, run this epic's part of [backfill.md](../../../backfill.md) once, then validate the plan.

## Acceptance criteria

- [ ] RULE-04-01 to RULE-04-03. pneuma-place gives every type a default place and its overlap bands pass in Python and Rust whatever the sibling order, and pneuma-match part 1 passes every WordBreakTest case at the pinned Unicode version.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root, once the F3 milestone review of place and match is recorded:

```sh
P=development/epics/epic-04-place-and-match/epic-04-place-and-match.spl
hence --version
hence query why-not epic-04-closure-ready "$P"
hence plan validate "$P" --strict
hence query explain epic-04-closure-ready "$P"
```

Run `why-not` before [backfill.md](../../../backfill.md) and the rest after it. Its block for Epics 04 to 06 runs this epic's commands once: it completes the three engineer tasks, asserts `contract-rules-hold`, `review-evidence-recorded`, `claim-04-01-reviewed` and `claim-04-02-reviewed`, and completes `finalise`. Do not run them again here. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epics 05, 07, 09 and 13 assert `epic-04-handoff-accepted` once this ticket is accepted, though some of their steps need only F3.1 or F3.2.

## Result

Pending. Ticket verification not run.

The review's fixes for F3.1, F3.7 and F3.2 are recorded in place.md and match.md (`69f6201` to `8069dc8`). F3 was pushed to main in the merge `7af4f68`, and CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is pending.
