# E09-T08 · Explain and bound the wait behind idle writes

## Record

```record
trace = "ticket-walk/0"
subject = "task:capture-contention"
context = "epic-09"
goal = "E09-T06 Mac measurements and audit §8.3 item 9. Explain and bound the wait behind idle writes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-11"
says = "The harness always measures 200-event contention separately and reports median, p95 and completed work. Tests preserve ordering, progress and durable receipts under interleaving. Smaller batches cannot satisfy the 200-event measure."
artifacts = [
  { path = "crates/pneuma-synth/src/timing/measures.rs" },
  { path = "crates/pneuma-synth/src/timing/mod.rs" },
  { path = "crates/pneuma-synth/src/timing/scale.rs" },
  { path = "crates/pneuma-synth/tests/timing.rs" },
  { path = "docs/contracts/synth.md" },
  { path = "development/epics/epic-09-scale-and-gate-c/findings/04-after-the-fold.md" }
]
checks = [
  { command = "hence query explain ready-capture-contention development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl", by = "local" },
  { command = "gh run download 50599938838 -n timings", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** E09-T05, E09-T06.

**Origin** E09-T06 Mac measurements and audit §8.3 item 9. Read the [contract](../epic-09.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Separate queue time, idle write, fold and capture costs in the existing timing harness. Reproduce the 16,000 case and take a 50,000 sample with the same workload.
2. Compare the required 200-event run with a separately labelled 64-event experiment. Try scheduling changes that preserve the original workload, durability barriers and fair progress. Report the tail and starvation as well as the median.
3. Keep a failing 200-event run visible. Send settings to E20-T03 and any change of the measured workload to the owner. E09-T03 owns the official result.

## Acceptance criteria

- [ ] RULE-09-11. The harness always measures 200-event contention separately and reports median, p95 and completed work. Tests preserve ordering, progress and durable receipts under interleaving. Smaller batches cannot satisfy the 200-event measure.

## Verification

```sh
hence query explain ready-capture-contention development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
cargo test --locked -p pneuma-synth
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
