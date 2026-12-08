# E08-T02 · F5.1b Erasure steps and matching copies

## Summary

**Role** engineer. **Target** the erasure module of `pneuma-vault`, which owns every delete, and the `Erasure` result. **Depends on** [E08-T01](E08-T01-key-file-rotation.md).

## Tasks

1. Build erasure steps 1 to 7 of foundation 3.3: delete the data key; rotate; remove the blob, index rows, idempotency rows and similarity entries through the `Derived` trait; reseal both indexes and the map; drop and reopen CER's writer with readers closed; append the tombstone `pneuma/erasure@1` with its remains and removed lists.
2. Keep a key built from a client event id as an erased row (question 26).
3. List matching copies (siblings, witnesses and same-hash copies by keyed witness hash) in `Erasure`, and name each that stays in the tombstone.
4. Add `ErasureStep::ALL`, a `FaultPoint` at each step, and a hand mutant that drops a step in `tools/hand_mutants.toml`.
5. Record the defaults of questions 20 and 26.

## Acceptance criteria

- [ ] RULE-08-02 and RULE-08-04. A crash at every step leaves a vault that verifies, and the result lists matching copies.
- [ ] RULE-08-02. Removing any `ErasureStep` fails a test, and the hand mutant that drops a step fails.
- [ ] RULE-08-04. A re-delivery after erasure behaves as question 26's default says.
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and the defaults of questions 20 and 26 are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
python3 -B tools/hand_mutants.py
cargo run --locked -p pneuma-scan -- deletes
cargo mutants -p pneuma-vault
```

## Notes

Step F5.1b in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Erasure" and "Matching copies", and design 6, ["Writing"](../../../../docs/design.md#writing).

The erasure module owns every delete. `pneuma-scan deletes` allows removals there, in the orphan sweep and in tests ([scan.md](../../../../docs/contracts/scan.md#12-the-delete-guard)).

Questions 20 and 26 are in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). Question 20 keeps CER unchanged: the writer is dropped and reopened through CER's own `SqliteLog::open` ([finding 02](../findings/02-open-questions.md)).

## Result

Pending. Ticket verification not run.
