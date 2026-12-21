# E48-T01 · Store each record id once and point postings at it

## Record

```record
trace = "ticket-walk/0"
subject = "task:record-handles"
context = "epic-48"
goal = "E09 finding 04 and second audit section 2.2. Store each record id once and point postings at it."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-01"
says = "Postings refer to records by a dense handle, so each record id is held once. Recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the 50,000-record scale job reports the new memory figure."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "crates/pneuma-recall/tests/handles.rs" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** E09 finding 04 and second audit section 2.2. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Give each live record a dense handle in record-id order, so sorting by handle sorts by id, and hold postings as sorted handles in `crates/pneuma-recall/src/index.rs`.
2. Keep the snapshot's canonical bytes, or give the new bytes a snapshot version through E44-T01's registry so an older snapshot is rebuilt, never misread.
3. Compare the old and new index on the 2,000-record vault in the `rust` job and on the 50,000-record vault in the `scale` job, and record the memory figure.

## Acceptance criteria

- [ ] RULE-48-01. Postings refer to records by a dense handle, so each record id is held once. Recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the 50,000-record scale job reports the new memory figure.

## Verification

```sh
hence query explain ready-record-handles development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-recall --test handles
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
