# E01-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E01-T02](E01-T02-vector-layout.md), [E01-T04](E01-T04-scan-guards.md), [E01-T05](E01-T05-no-network-and-mutants.md) and [E01-T06](E01-T06-toolchain-pin.md).

## Tasks

1. Check each RULE-01 condition against the CI contract, the scan crate contract, the spike note's section 9 and the ticket Results.
2. Check that CI ran its ten jobs green at the pin: run 47652809240 at `09fab93` and run 47816222469 at `7da99aa`.
3. Check the F0 review's fixes, `5ab41ff` to `09fab93`, as ci.md and scan.md record them.
4. Review CLAIM-01-01 to CLAIM-01-04 against the findings and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-01-01 to RULE-01-08. Every F0 guard fails its planted fixture while the repository passes, and CI runs its ten jobs green at the pinned toolchain.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03 04; do hence task assert "(given claim-01-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-01-closure-ready "$P"
```

[backfill.md](../../../backfill.md) runs these once, after completing the engineer tasks. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-01.contract.yaml) lists the rules.

Handoffs are whole-epic: Epics 02, 03, 04 and 07 each assert `epic-01-handoff-accepted` once this ticket is accepted.

## Result

**Done.** The F0 review's fixes, `5ab41ff` to `09fab93`, were checked and recorded on 2026-12-06 in the crate contracts ci.md ("For the F0 review's fixes") and scan.md (its cargo-mutants runs).

- CI on GitHub Actions: run 47652809240 at `09fab93` passed all ten jobs; run 47653169088 showed that a failing `stable` job leaves the run passing; run 47816222469 at `7da99aa`, on origin/main, passed 10 of 10.
- Claims: CLAIM-01-01 to CLAIM-01-04 are supported by findings 02 to 04, and no overturn condition is recorded.
- Checked revisions: `09fab93e12e4b15717346e1f998b75ff4717f042` for F0, and `7da99aa15c57859246785294f5f32b70bf6aadee` on origin/main for run 47816222469.
- Beside F0: the licence, decided on 2026-12-07 in `493f83c`, has been in main since that day, with CI green at `7da99aa` (run 47816222469). The merge `7af4f68` brought it into the F3 work, and CI run 48001745889 there passed 10 of 10 jobs ([finding 05](../findings/05-defaults-and-licence.md)).

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
