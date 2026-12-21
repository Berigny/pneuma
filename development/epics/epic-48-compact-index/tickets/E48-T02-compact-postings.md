# E48-T02 · Pack postings into one sorted layout if memory is still over

## Record

```record
trace = "ticket-walk/0"
subject = "task:compact-postings"
context = "epic-48"
goal = "Second audit section 2.2, items 2 and 3. Pack postings into one sorted layout if memory is still over."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-02"
says = "If memory after E48-T01 is above 300 MB, postings are packed into one contiguous sorted layout with delta-encoded handles, and terms held by many records as bit sets, in safe Rust, with recall byte-equal. If it is not needed, the ticket records the figure that made it unnecessary."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "crates/pneuma-recall/tests/handles.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E48-T01](E48-T01-record-handles.md).

**Origin** Second audit section 2.2, items 2 and 3. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Read E48-T01's figure. If it is within the limit, record that and stop.
2. Otherwise pack the term list and postings into contiguous sorted arrays searched by binary search, with no allocation per term.
3. Repeat E48-T01's comparisons and memory measure.

## Acceptance criteria

- [ ] RULE-48-02. If memory after E48-T01 is above 300 MB, postings are packed into one contiguous sorted layout with delta-encoded handles, and terms held by many records as bit sets, in safe Rust, with recall byte-equal. If it is not needed, the ticket records the figure that made it unnecessary.

## Verification

```sh
hence query explain ready-compact-postings development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-recall --test handles
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
