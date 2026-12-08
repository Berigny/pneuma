# E08-T01 · F5.1a Key-file rotation

## Summary

**Role** engineer. **Target** key-file rotation in `pneuma-vault`. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md).

## Tasks

1. Rotate to generation n + 1 under a new key-encryption key, with a new snapshot key.
2. Put generation n + 1 before deleting n, and write the recovery copy before the previous one is deleted.
3. Add a `FaultPoint` at each rotation step.
4. Test a crash at each rotation step, and custody during a change, on MemLog and SqliteLog.

## Acceptance criteria

- [ ] RULE-08-02. A crash at each rotation step leaves a vault that opens.
- [ ] RULE-08-02. At most two generations exist during a change, and the previous one opens its file until the change ends.
- [ ] RULE-08-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo run --locked -p pneuma-scan -- deletes
cargo mutants -p pneuma-vault
```

## Notes

Step F5.1a in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Key file" and erasure steps 2 and 3, and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Custody" and "Fault points".

Risk 4 of [foundation 7.3](../../../../docs/foundation.md#73-risk-register) lists F5.1a among the steps that retire it.

F5.1a orders the recovery copy's write. F5.5 adds `keys.recovery`'s layout vector and `restore` ([E08-T06](E08-T06-recovery-key.md)).

Deleting a key file is a removal, which `pneuma-scan deletes` allows only in the erasure module, the orphan sweep and tests, or with `DELETE-OK(<reason>)` ([scan.md](../../../../docs/contracts/scan.md#12-the-delete-guard)).

## Result

Pending. Ticket verification not run.
