# E44-T02 · Prove recovery across each write boundary

## Record

```record
trace = "ticket-walk/0"
subject = "task:recovery-cuts"
context = "epic-44"
goal = "Audit §1.3 and vault contract §§6 and 8. Prove recovery across each write boundary."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-02"
says = "Every cut recovers idempotently to the contract state or refuses with its specified reason. No acknowledged blob is lost, erased data never reappears and no older key silently takes precedence."
artifacts = [
  { path = "crates/pneuma-vault/tests/rotation.rs" },
  { path = "crates/pneuma-vault/tests/recovery.rs" },
  { path = "crates/pneuma-vault/tests/writes.rs" },
  { path = "docs/contracts/vault.md" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** Audit §1.3 and vault contract §§6 and 8. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Start with custody.rs, rotation, recovery and the existing sweep. Inventory fault tests before adding missing cuts around writing keys.next, registration, deletion, rename, directory sync and log commit.
2. Open twice after each cut. Exercise missing or invalid new generations, orphan blobs, withdrawal and erasure. Compare authorised readable ids, findings, anchor and log with the specified recovery state. Include wrong generation refusal.
3. Separate simulated faults from hardware tests. Record assumptions for internal and external storage and pass platform gaps to E45-T02 and E32-T01.

## Acceptance criteria

- [ ] RULE-44-02. Every cut recovers idempotently to the contract state or refuses with its specified reason. No acknowledged blob is lost, erased data never reappears and no older key silently takes precedence.

## Verification

```sh
hence query explain ready-recovery-cuts development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-vault --test rotation --test recovery --test writes --test erasure --test restore
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
