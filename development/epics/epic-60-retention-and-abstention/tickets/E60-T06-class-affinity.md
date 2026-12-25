# E60-T06 · Compare class walks and cross-domain affinities

## Record

```record
trace = "ticket-walk/0"
subject = "task:class-affinity"
context = "epic-60"
goal = "Owner request. Test whether structural classes and revisable affinities improve retrieval without widening the grounds for answering."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-06"
says = "Compare the recent window, ordinary recall, four fact axes, a class walk, their combination and two cross-domain expansions on identical synthetic histories. Exercise both frames and every centre pass. Measure rare retrieval, silence, false associations, changed links and cost. No class or affinity can establish an answer."
artifacts = [
  { path = "spikes/assistant-eval/tests/affinity.rs" },
  { path = "spikes/assistant-eval/tests/affinity/walk.rs" },
  { path = "spikes/assistant-eval/tests/affinity/sources.rs" },
  { path = "spikes/assistant-eval/tests/affinity/cases.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/06-class-affinity.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity -- --nocapture", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T03](E60-T03-corroboration.md), [E60-T05](E60-T05-walk-axis.md). Use E59-T04's checked axes and [the subject walk](../../../../docs/contracts/subject-walk.md). See the [trial decision](../../../../docs/decisions.md#class-affinities-in-the-synthetic-reader).

## Tasks

1. Use synthetic classes across domains and separate the foundational and conditional transformative frames. Test narrowing, widening, ties, weak analogies, changing and unavailable support. Explain each constraint and adaptation pass. Check selective search against complete inspection.
2. Keep answers and future data out of routing. Separate checked facts from navigation and use a common final evidence check. Distinguish finding an item, displaying it under budget and answering. Compare both directions of change with the window.
3. Compare prior mappings with links inferred from earlier observations. Measure old single mentions, wrong associations, false responses, blocked disclosures and scaling. Report what is scripted and which work costs include preparation. Leave the full longitudinal run with E60-T04.

## Acceptance criteria

- [ ] RULE-60-06. Compare the recent window, ordinary recall, four fact axes, a class walk, their combination and two cross-domain expansions on identical synthetic histories. Exercise both frames and every centre pass. Measure rare retrieval, silence, false associations, changed links and cost. No class or affinity can establish an answer.

## Verification

```sh
hence query explain ready-class-affinity development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity
```

## Result

The [synthetic comparison](../findings/06-class-affinity.md) measures ordered retrieval at two budgets, each with a common answer check. On the 243-statement scripts the inferred links gave 19 of 24 answers at 1,024 tokens against seven for the window. This depends on scripted roles and checked task context. Reopen on a changed denominator, a lost source, stale support, a hidden cost or an answer justified by a route alone. The comparison changes no product policy.
