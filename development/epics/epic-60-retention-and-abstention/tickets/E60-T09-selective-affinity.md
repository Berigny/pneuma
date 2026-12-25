# E60-T09 · Filter related material before spending context

## Record

```record
trace = "ticket-walk/0"
subject = "task:selective-affinity"
context = "epic-60"
goal = "Owner follow-up to the class and related reader comparisons. Filter related material before spending context."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-09"
says = "Compare selective traversal with the full affinity walk and a direct scan at the same cuts and budgets. Record irrelevant promotions, context saved, lost hits, false responses and blocked sources. Check both frames and disclose the cost of screening."
artifacts = [
  { path = "spikes/assistant-eval/tests/affinity.rs" },
  { path = "spikes/assistant-eval/tests/affinity/natural.rs" },
  { path = "spikes/assistant-eval/tests/affinity/sources.rs" },
  { path = "spikes/assistant-eval/tests/affinity/walk.rs" },
  { path = "spikes/assistant-eval/tests/affinity/cases.rs" },
  { path = "spikes/assistant-eval/tests/affinity/selective.rs" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/09-selective-affinity.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity words_and_screening", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity selective::", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T06](E60-T06-class-affinity.md), [E60-T07](E60-T07-related-reader.md). See the [review](../findings/SYNTHESIS.md) and [subject walk](../../../../docs/contracts/subject-walk.md).

## Tasks

1. Keep both frames and their constraint and adaptation checks. Compare a broad walk, a selective walk and an exhaustive reference. Screen before the budget. Never remove a conflict from the check or promote a link to evidence.
2. Pair on identical histories including distractors, missing assignments, expired material and rare targets. Count irrelevant material, budget, losses, gains and unsafe disclosures. Report separately which inputs still require identification.

## Acceptance criteria

- [ ] RULE-60-09. Compare selective traversal with the full affinity walk and a direct scan at the same cuts and budgets. Record irrelevant promotions, context saved, lost hits, false responses and blocked sources. Check both frames and disclose the cost of screening.

## Verification

```sh
hence query explain ready-selective-affinity development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity selective::
```

## Result

Local [comparison](../findings/09-selective-affinity.md). Role screening saved 54,815 estimated tokens across two histories at normal budget and gained ten hits. At six places it gained none. Reopen for missing assignments, multiple legitimate answers or learned subject labels. The comparison still uses a supplied task for final checking.
