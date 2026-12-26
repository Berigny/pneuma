# E64-T01 · Find where a four-axis lookup pays for itself

## Record

```record
trace = "ticket-walk/0"
subject = "task:selective-layouts"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Find where a four-axis lookup pays for itself."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-01"
says = "Compare the original axes, a smallest-slice reader, sorted columns and a scan over identical rows. Report lookup, build, payload and amortised costs across sizes, question mixes and reuse counts. Preserve ordered parity, including unions and missing positions."
artifacts = [
  { path = "development/epics/epic-64-checked-retrieval/findings/01-checked-cost.md" },
  { path = "development/epics/epic-64-checked-retrieval/findings/01-two-keys.md" },
  { path = "spikes/lasting-facts/tests/selective_layouts/two_keys.rs" },
  { path = "spikes/lasting-facts/tests/selective_layouts.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/lasting-facts/src/axes.rs" },
  { path = "development/epics/epic-64-checked-retrieval/findings/01-selective-layouts.md" }
]
checks = [
  { command = "cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts measure_ -- --ignored --nocapture --test-threads=1", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use the E59 layouts and the same row eligibility. Include selective, skewed, empty and broad probes, repeated places, overlapping regions and dates. Time a fair, strong sorted alternative and separate verification from selection. Report when an index loses. Require a representative end-to-end win and an acceptable space trade-off before recommending adoption.

## Acceptance criteria

- [ ] RULE-64-01. Compare the original axes, a smallest-slice reader, sorted columns and a scan over identical rows. Report lookup, build, payload and amortised costs across sizes, question mixes and reuse counts. Preserve ordered parity, including unions and missing positions.

## Verification

```sh
hence query explain ready-selective-layouts development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts
```

## Result

See [lookup costs](../findings/01-selective-layouts.md), [two sorted keys](../findings/01-two-keys.md) and [the checked projection](../findings/01-checked-cost.md). Scans led every one-read layout cell. Two keys led the heavily reused selective mix. The smallest slice led when place-only lookups were frequent. Keep the current reader pending a representative advantage after verification.
