# E48-T02 · Pack postings into one sorted layout if memory is still over

## Record

```record
trace = "ticket-walk/0"
subject = "task:compact-postings"
context = "epic-48"
goal = "Second audit section 2.2, items 2 and 3. Pack postings into one sorted layout if memory is still over."
commit = "ed47ad14095c57b1f99e9ad0a200196391c3ca0d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-02"
says = "If memory after E48-T01 is above 300 MB, postings are packed into one contiguous sorted layout with delta-encoded handles, and terms held by many records as bit sets, in safe Rust, with recall byte-equal. If it is not needed, the ticket records the figure that made it unnecessary."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs", sha256 = "68af3f469b574a63a4ea4293f929903a21eef925fba7b5221333540197a5e5e3" },
  { path = "crates/pneuma-recall/tests/handles.rs", sha256 = "c62180efff5994abd5a02275db9c9415540b07e18d427e1187c7ebe666e540ac" },
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "03983bffaa93dbf11d0d40c4687182abd0d79254fe9095dae296c354769d3e80" }
]
captured = [
  { run = "51460743861", job = "scale" },
  { run = "51460743861", job = "rust", test = "pneuma-recall::handles::postings_by_handle_give_what_postings_by_id_gave", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" }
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

- [x] RULE-48-02. If memory after E48-T01 is above 300 MB, postings are packed into one contiguous sorted layout with delta-encoded handles, and terms held by many records as bit sets, in safe Rust, with recall byte-equal. If it is not needed, the ticket records the figure that made it unnecessary.

## Verification

```sh
hence query explain ready-compact-postings development/epics/epic-48-compact-index/epic-48-compact-index.spl
cargo test --locked -p pneuma-recall --test handles
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

E48-T01 measured 97.9 MB at 50,000 records, below the 300 MB index-memory limit. The follow-up Linux scale job passed at `ed47ad1` and measured 80,912,384 bytes at 50,000 records. The same run's Rust report records passing handle and id posting comparisons in debug and release. The additional posting layout was unnecessary. A 50,000-record result above the limit or a change to the compared postings calls for a new review. [E48-T01](E48-T01-record-handles.md#result) · [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [Rust report](https://github.com/Berigny/pneuma/actions/runs/51460743861/artifacts/17719015438)

The macOS job was cancelled before running. The evidence here comes from the passing Linux scale and Rust jobs. Hence 0.7.0 was used through WSL.
