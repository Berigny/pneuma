# E08-T05 · F5.4 erase-one scenario, seeded erasures and gate B

## Summary

**Role** engineer. **Target** `crates/pneuma-synth/scenarios/erase-one.json`, seeded erasures in every scripted session through SqliteLog, and gate B's note in `docs/decisions.md`. **Depends on** [E08-T03](E08-T03-erasure-canary.md) and [E08-T04](E08-T04-checkpoint-and-export.md).

## Tasks

1. Write the `erase-one` scenario: erasure of a cited record with a paste copy, the canary, the listed traces, the copy named in the result and the verifier's `erased`.
2. Interleave seeded erasures at random points in every scripted session, through SqliteLog.
3. Replay from logged check facts, compare with the written grades, and run the byte re-checks.
4. Take question 4's verifier part: list a cited erased record as erased, and the tombstone's events with ids only.
5. Record gate B in `docs/decisions.md`, or write the amendment to design 5 and 6 for the owner.

## Acceptance criteria

- [ ] RULE-08-07. Gate B is recorded in docs/decisions.md.
- [ ] RULE-08-07. Replay gives the written grades, with `erased` the only report.
- [ ] RULE-08-07. If gate B does not hold, the amendment to design 5 and 6 (question 4) is written for the owner before F6.
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and question 4's verifier part is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo test --locked -p pneuma-state
cargo test --locked -p pneuma-verify
```

Once gate B's result is in `docs/decisions.md`, the reviewer records it on the owner's Mac with `hence task assert '(given gate-b-recorded)' "$P" --agent reviewer --task erase-one-and-gate-b`, where `P=development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl`. If gate B does not hold, the reviewer asserts `erasure-replay-unproven` instead, and CLAIM-08-01 waits for the owner's amendment.

## Notes

Step F5.4 in [foundation-steps.json](../../../../docs/foundation-steps.json). Gate B is in [foundation 7.2](../../../../docs/foundation.md#72-gates), and the scenario in [6.2](../../../../docs/foundation.md#62-later-scenarios).

Question 4's fold part was taken at F3.5a ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07, and [state.md](../../../../docs/contracts/state.md#readings), reading 30). This step takes the verifier's part.

Gate B's result is recorded before Epic 09's F6.3 starts ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)).

## Result

Pending. Ticket verification not run.
