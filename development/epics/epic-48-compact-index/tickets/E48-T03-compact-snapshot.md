# E48-T03 · Load the compact index's snapshot within Gate C's limits

## Record

```record
trace = "ticket-walk/0"
subject = "task:compact-snapshot"
context = "epic-48"
goal = "E09-T09's Result and second audit section 2.3. Load the compact index's snapshot within Gate C's limits."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-03"
says = "The sealed snapshot of the compact index loads within 2 s and rebuilds within 60 s at 50,000 records, with peak memory during load reported and within the limit, and the open-time checks of E09-T09 unchanged."
artifacts = [
  { path = "crates/pneuma-recall/src/index/snapshot.rs" },
  { path = "crates/pneuma-synth/src/timing/measures.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E48-T01](E48-T01-record-handles.md).

**Origin** E09-T09's Result and second audit section 2.3. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Measure load time and peak memory during load in the `scale` job.
2. Only if the peak is over, read the snapshot in fixed chunks so ciphertext, plaintext and the built index are not all held at once.
3. Keep E09-T09's binding of the checked checkpoint, head, rule hashes and key inventory.

## Acceptance criteria

- [ ] RULE-48-03. The sealed snapshot of the compact index loads within 2 s and rebuilds within 60 s at 50,000 records, with peak memory during load reported and within the limit, and the open-time checks of E09-T09 unchanged.

## Verification

```sh
hence query explain ready-compact-snapshot development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-vault an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
