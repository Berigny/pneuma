# E71-T03 · Measure selected body opens in the experimental bridge

## Record

```record
trace = "ticket-walk/0"
subject = "task:bridge"
context = "epic-71"
goal = "Owner request of 2026-12-28. Measure selected body opens in the experimental bridge."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-03"
says = "Check the complete ordered capture cut and select prompt bodies before opening them. Measure actual opens, reject mismatches and keep ordinary recall and storage unchanged."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/03-bridge.md" },
  { path = "spikes/blind-recall/early-selection.md" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/local-http-api/Cargo.toml" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/tests/trial_read.rs" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/03-bridge.md).

## Acceptance criteria

- [ ] RULE-71-03. Check the complete ordered capture cut and select prompt bodies before opening them. Measure actual opens, reject mismatches and keep ordinary recall and storage unchanged.

## Verification

~~~sh
hence query explain ready-bridge development/epics/epic-71-early-selection/epic-71-early-selection.spl
cargo test --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --test trial_read
~~~

## Result

No measurements recorded yet.
