# E60-T05 · Compare the scoped walk with direct inspection

## Record

```record
trace = "ticket-walk/0"
subject = "task:walk-axis"
context = "epic-60"
goal = "Owner request of 2026-12-25. Test the native four-node walk as another retrieval axis."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-05"
says = "A model-independent reader indexes scoped visits to nodes 0 through 3 of lawful record walks, distinguishes the constraint and adaptation passes and compares lookup with a direct scan. Missing support, wrong scope and repeated visits cannot create evidence. The reader preserves ordinary results and changes no grade."
artifacts = [
  { path = "spikes/subject-walk.toml" },
  { path = "spikes/lasting-facts/src/valid_time.rs" },
  { path = "spikes/lasting-facts/rules/valid-time.toml" },
  { path = "spikes/lasting-facts/Cargo.toml" },
  { path = "spikes/lasting-facts/Cargo.lock" },
  { path = "spikes/assistant-eval/Cargo.lock" },
  { path = "spikes/term-fingerprint/Cargo.lock" },
  { path = "spikes/lasting-facts/src/walk_axis.rs" },
  { path = "spikes/lasting-facts/tests/walk_axis.rs" },
  { path = "spikes/lasting-facts/src/lib.rs" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/05-walk-axis.md" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test walk_axis", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Owner request of 2026-12-25. Test the native four-node walk as another retrieval axis. Use the [subject walk](../../../../docs/contracts/subject-walk.md), record movement rules and [grade bands](../../../../docs/contracts/grades.md). The experiment is separate from the time, subject, place and predicate axes.

## Tasks

1. Distinguish the four node roles, the two centre passes, and the three independent grade bands. State which scope belongs to each occurrence.
2. Exercise actual movement rules on synthetic candidates. Include missing halves, repeated citations, disjoint scopes and ineligible evidence.
3. Compare a direct walk scan with a scoped lookup on the same eligible set. State what the comparison proves about the recent window and what still needs a longitudinal experiment.

4. Compare a complete inspection with a walk that skips groups. Require a checked exclusion covering every candidate before skipping. A negative on one member cannot exclude its neighbours. Check fresh and changed source standing. Report skipped groups and actual remaining checks separately from build and lookup costs.

## Acceptance criteria

- [ ] RULE-60-05. A model-independent reader indexes scoped visits to nodes 0 through 3 of lawful record walks, distinguishes the constraint and adaptation passes and compares lookup with a direct scan. Missing support, wrong scope and repeated visits cannot create evidence. The reader preserves ordinary results and changes no grade.

## Verification

```sh
hence query explain ready-walk-axis development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test walk_axis
```

## Result

On 2026-12-25, [the comparison](../findings/05-walk-axis.md) matched a direct scan on 324 visits to a pool of 20 checked synthetic hits. Only seven keys had results. In a separate comparison two of five groups were fully overturned. Repeat inspection took 17 verifier calls against 30 with complete inspection, after 58 calls in preparation. No improvement in recall, time or standing follows from the operation counts. Reopen for differences in scope, eligible hits, replay, centre passes or grade bands.
