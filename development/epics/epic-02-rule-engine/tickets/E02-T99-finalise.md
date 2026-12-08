# E02-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register, gate A and the evidence at the checked revision. **Depends on** [E02-T06](E02-T06-draft-rule-sets-and-gate-a.md).

## Tasks

1. Check each RULE-02 condition against the reason crate contract, the ticket Results and CI.
2. Check the F1 review's fixes, `53f424a` to `f29dd14`, as reason.md records them.
3. Check gate A and its five rechecks in `docs/decisions.md`, and record its result.
4. Review CLAIM-02-01 to CLAIM-02-03 against the findings and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-02-01 to RULE-02-07. The rule engine passes X1-X22, the 2,000 random cases and its properties in Rust and Python, and gate A is recorded in docs/decisions.md.
- [ ] RULE-02-08. Gate A holds, recorded 2026-12-06 and rechecked through `2eb0ba7` on 2026-12-07. Gate A's result is recorded in docs/decisions.md.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-02-rule-engine/epic-02-rule-engine.spl
hence --version
hence task assert '(given gate-a-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-02-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence query explain epic-02-closure-ready "$P"
```

[backfill.md](../../../backfill.md) runs these once, after completing the engineer tasks. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence; [finding 01](../findings/01-gate-a-holds.md) holds gate A.

Handoffs are whole-epic: Epic 05 asserts `epic-02-handoff-accepted` once this ticket is accepted.

## Result

**Done.** The F1 review's fixes, `53f424a` to `f29dd14`, are recorded in the reason crate contract: cargo-mutants over the lines they change tested 54 mutants and missed none.

- Gate A holds: recorded on 2026-12-06 in `0b5ac5d` and rechecked after five independent audits, the last in `2eb0ba7` on 2026-12-07. Design 9 needs no amendment.
- Claims: CLAIM-02-01 to CLAIM-02-03 are supported by findings 01 to 03, and no overturn condition is recorded.
- One property of foundation 5.2 is narrowed by reading 17 ([finding 02](../findings/02-outranking-property.md)).
- Checked revisions: `2eb0ba7e8be4366bcaa0d8edce484b7d6e23a4ed` for gate A, and `7da99aa15c57859246785294f5f32b70bf6aadee` on origin/main, whose run 47816222469 passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
