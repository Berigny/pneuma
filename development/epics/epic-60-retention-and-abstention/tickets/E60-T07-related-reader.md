# E60-T07 · Look up related subjects without query-time inference

## Record

```record
trace = "ticket-walk/0"
subject = "task:related-reader"
context = "epic-60"
goal = "Owner follow-up to the class walk. Measure a small precomputed subject lookup and keep related material separate from answer support."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-07"
says = "A standalone synthetic reader separates a checked answer from related material and no match. Use more than 29 subjects and all eight roles. Check scope, freshness and eligibility before display, compare with exhaustive lookup and report executable size, index size and measured lookup costs."
artifacts = [
  { path = "spikes/related-reader/Cargo.toml" },
  { path = "spikes/related-reader/Cargo.lock" },
  { path = "spikes/related-reader/src/main.rs" },
  { path = "spikes/related-reader/src/index.rs" },
  { path = "spikes/related-reader/src/tests.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/07-related-reader.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/related-reader/Cargo.toml --locked", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T06](E60-T06-class-affinity.md). See the [review](../findings/SYNTHESIS.md) and [subject walk](../../../../docs/contracts/subject-walk.md).

## Tasks

1. Use a synthetic design system. Keep subject identity independent of storage slots. Exercise a sibling partition, duplicate, refinement, overlap and gap. No external taxonomy, copied implementation, real memory or new store format.
2. Build a disposable lookup for checked inputs. At read time use exact keys and bounded precomputed links. No model, network, fresh inference or text generation. Show the source and route separately. Withhold on conflicting evidence or stale scope.
3. Check a direct reference, rebuilds and blocked sources. Measure the release program with a 50,000-row fixture. Separate build, lookup and retained data. Keep E09 and E60-T04 measurements separate.

## Acceptance criteria

- [ ] RULE-60-07. A standalone synthetic reader separates a checked answer from related material and no match. Use more than 29 subjects and all eight roles. Check scope, freshness and eligibility before display, compare with exhaustive lookup and report executable size, index size and measured lookup costs.

## Verification

```sh
hence query explain ready-related-reader development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/related-reader/Cargo.toml --locked
```

## Result

The [directory experiment](../findings/07-related-reader.md) distinguishes three outcomes and compares every key on 64 subjects. A separate finite inventory checks an exact partition before and after a split. Reopen if a related source can answer, the reference disagrees or the caller can reuse a stale cut. The timings cover in-memory lookup only.
