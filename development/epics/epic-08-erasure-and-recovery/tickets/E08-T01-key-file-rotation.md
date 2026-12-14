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

In progress, on 2026-12-14.

Started on the epic-07 handoff, which [E07-T99's Result](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md#result) records and this plan asserts. Built part 3's first section of [the vault contract](../../../../docs/contracts/vault.md#13-rotation) and `Vault::rotate` in `pneuma-vault`. A change from generation n to n + 1 now has six steps, each followed by a `FaultPoint`: `keys.next` written under a new key-encryption key with a new snapshot key; the recovery copy of that key written as `keys.recovery.next` through a new `RecoverySeal` seam; the key put in the key store; key n deleted; then `keys.recovery.next` and `keys.next` renamed over `keys.recovery` and `keys`. So generation n + 1 and its recovery copy are in place before n is deleted, and `resume` at start-up finishes a change whose key was put without sealing anything. The copy's layout, generation 1's copy and `restore` stay with [E08-T06](E08-T06-recovery-key.md); the tests seal with a stand-in. `tests/rotation.rs` stops a change at each step on `MemLog` and `SqliteLog`, with the store and folder watched after every step, then opens the vault again: it opens at n before the key is put and at n + 1 from then on, every blob live and every hit verified, `verify_log` and `verify_store` clean, and the vault writes and rotates on. The custody tests run on both key stores. Never more than two generations, key files or recovery copies exist, and key n opens `keys` with every data key until it is deleted. Three new hand mutants change the order of the steps or how `resume` finishes, and the crash test kills each. The readings are in `docs/decisions.md` (2026-12-14, "Readings of key-file rotation") and the contract's readings 32 to 36. Reading 33 moves part 1's recovery copy from after the key's put to before it, as foundation 3.3's erasure step 2 orders. No rotation step removes a file itself, so `pneuma-scan deletes` allows nothing new. Run locally, so supporting nothing by itself: `cargo mutants --in-diff -j 1` over the change tested 6 mutants in `pneuma-vault`, 5 caught and 1 unviable, none missed; the two changed files run whole gave 16, 12 caught and 4 unviable, none missed and no timeouts; no exclusion was added. CI has not run on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:key-file-rotation"
context = "epic-08"
goal = "Rotate the vault's key file to generation n + 1 under a new key-encryption key and a new snapshot key, writing n + 1 and its recovery copy before n is deleted, with a fault point at each step, so that a crash at any step leaves a vault that opens."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-02-crash-at-each-step"
says = "A crash at each rotation step leaves a vault that opens, on MemLog and SqliteLog: at generation n before the new key is put and at n + 1 from then on, every blob live, every hit verified, and the log and store verified."
artifacts = [{ path = "docs/contracts/vault.md", section = "13.2 A crash" }, { path = "crates/pneuma-vault/src/custody.rs" }, { path = "crates/pneuma-vault/src/rotation.rs" }, { path = "crates/pneuma-vault/tests/rotation.rs" }, { path = "crates/pneuma-vault/tests/custody.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test rotation --test custody", by = "local" }, { command = "python3 -I tools/hand_mutants.py 'vault rotation'", by = "local" }]
captured = []

[[claim]]
id = "rule-08-02-custody"
says = "At most two generations, two key files and two recovery copies exist during a change, the new key's recovery copy is written before the previous key is deleted, and the previous key opens its file until the change ends."
artifacts = [{ path = "docs/contracts/vault.md", section = "6.1 Files and steps" }, { path = "docs/contracts/vault.md", section = "13.1 The change" }, { path = "crates/pneuma-vault/src/custody.rs" }, { path = "crates/pneuma-vault/tests/rotation.rs" }, { path = "crates/pneuma-vault/tests/custody.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-vault --test rotation at_most_two_generations", by = "local" }, { command = "cargo test --locked -p pneuma-vault --test custody", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01-mutants-and-ci"
says = "Zero unexplained mutants in pneuma-vault, every hand mutant of rotation killed, the readings recorded in docs/decisions.md, and CI green."
artifacts = [{ path = "docs/contracts/vault.md", section = "Mutants" }, { path = "tools/hand_mutants.toml" }, { path = "docs/decisions.md", section = "Readings of key-file rotation" }]
checks = [{ command = "cargo mutants --in-diff -p pneuma-vault", by = "local" }, { command = "python3 -I tools/hand_mutants.py --check", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- deletes", by = "local" }]
captured = []
```
