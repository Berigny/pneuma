# E94-T06 · Exact candidate bounds

## Record

```record
trace = "ticket-walk/0"
subject = "task:candidate-bounds"
context = "epic-94"
goal = "Test deterministic candidate filters only on a measured bottleneck and keep full search unless ordered results match and the existing adoption threshold holds."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-06"
says = "Test deterministic candidate filters only on a measured bottleneck and keep full search unless ordered results match and the existing adoption threshold holds."
artifacts = [
  { path = "crates/pneuma-similar/src/index.rs" },
  { path = "crates/pneuma-similar/src/hundredths.rs" },
  { path = "crates/pneuma-recall/src/answer.rs" },
  { path = "docs/decisions.md" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Performance and similarity. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). T01, T02.

## Tasks

First measure the share of end-to-end time on the actual route. Record a negative decision if this route is absent or below threshold. Otherwise compare full search, bounded top-k and conservative pruning on clustered, uniform, duplicate, zero and boundary inputs. Verify every floor, limit and byte-order tie with no candidate lost. Include time and memory to build, refresh and reopen.

## Acceptance criteria

- [ ] RULE-94-06. Test deterministic candidate filters only on a measured bottleneck and keep full search unless ordered results match and the existing adoption threshold holds.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

Awaiting independent evidence.
