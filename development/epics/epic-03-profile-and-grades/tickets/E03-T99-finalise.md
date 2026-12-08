# E03-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E03-T03](E03-T03-node-cross-check.md) and [E03-T05](E03-T05-grade-crate.md).

## Tasks

1. Check each RULE-03 condition against the profile and grades crate contracts, the CI contract and the ticket Results.
2. Check the F2 review's fixes and verify round, `fb8c6cd` to `fb6806b`, and `40f663d`, in the git log.
3. Review CLAIM-03-01 and CLAIM-03-02 against the findings and record each disposition.
4. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-03-01 to RULE-03-07. Profile ids and event times agree in Python, Rust and Node, and pneuma-grade passes T1-T22 with readings 1 to 8 recorded.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-03-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence query explain epic-03-closure-ready "$P"
```

[backfill.md](../../../backfill.md) runs these once, after completing the engineer tasks. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epics 05, 06 and 07 assert `epic-03-handoff-accepted` once this ticket is accepted.

## Result

**Done.** The F2 review is recorded only in the git log: its fixes `fb8c6cd` to `1b92b67`, the merge `68fabab` and `1728c75`, and the verify round `cc3cebf` to `fb6806b`, all on 2026-12-07 ([finding 03](../findings/03-f2-review.md)). The profile and grades crate contracts hold no review record.

- `40f663d` bumps serde_json to 1.0.157 for two advisories.
- CI on GitHub Actions: run 47816222469 at `7da99aa`, which holds all of the above, passed 10 of 10 jobs.
- Claims: CLAIM-03-01 and CLAIM-03-02 are supported by findings 01 to 03, and no overturn condition is recorded.
- Checked revisions: `fb6806b636bb1aeb1a78630da6fb69488a901fa8` for the verify round, and `7da99aa15c57859246785294f5f32b70bf6aadee` on origin/main.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
