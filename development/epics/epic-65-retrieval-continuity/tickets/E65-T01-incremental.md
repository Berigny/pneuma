# E65-T01 · Refresh lookup indexes as evidence changes

## Record

```record
trace = "ticket-walk/0"
subject = "task:incremental"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Refresh lookup indexes as evidence changes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-01"
says = "Compare a scan, full rebuild and incremental selection across real log changes. Require identical ordered evidence after fresh source checks. Report invalidation, rebuilds, extra space and timed costs under the measured reuse distribution."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/findings/01-parsing.md" },
  { path = "spikes/lasting-facts/tests/selective_layouts/reuse.rs" },
  { path = "spikes/lasting-facts/tests/selective_layouts.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/lasting-facts/tests/selective_layouts/incremental.rs" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/01-incremental.md" }
]
checks = [
  { command = "cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts incremental::reuse:: -- --include-ignored --nocapture --test-threads=1", by = "local" },
  { command = "cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts measure_incremental_cuts -- --ignored --nocapture --test-threads=1", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use append, repeated use, place and support changes, correction, erasure, withdrawal, taint and replay. Distinguish a duplicate receipt from a new head. Revalidate eligibility and scope at the current cut. Include broad, selective and overlapping queries, fresh and repeated histories, and any losses. Charge maintenance to the reader.

## Acceptance criteria

- [ ] RULE-65-01. Compare a scan, full rebuild and incremental selection across real log changes. Require identical ordered evidence after fresh source checks. Report invalidation, rebuilds, extra space and timed costs under the measured reuse distribution.

## Verification

```sh
hence query explain ready-incremental development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts
```

## Result

The [posting trial](../findings/01-incremental.md) maintained ordered parity over 18 cuts. Discovery and maintenance outweighed the faster lookup. The [separate parsing trial](../findings/01-parsing.md) found a larger saving from avoiding repeated work on the same verified source. Test immutable reads and cache disposal separately before considering adoption.
