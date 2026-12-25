# E60-T08 · Identify the subject from the question alone

## Record

```record
trace = "ticket-walk/0"
subject = "task:subject-from-words"
context = "epic-60"
goal = "Owner follow-up to the class and related reader comparisons. Identify the subject from the question alone."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-08"
says = "Compare routing from question words alone with the supplied assignment on matched histories. Count correct, unresolved and wrong identifications and answers. Check ambiguous names, missing scope and held-out wording across both subject frames without key access."
artifacts = [
  { path = "spikes/assistant-eval/tests/affinity.rs" },
  { path = "spikes/assistant-eval/tests/affinity/selective.rs" },
  { path = "spikes/assistant-eval/tests/affinity/sources.rs" },
  { path = "spikes/assistant-eval/tests/affinity/walk.rs" },
  { path = "spikes/assistant-eval/tests/affinity/cases.rs" },
  { path = "spikes/assistant-eval/tests/affinity/natural.rs" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/08-subject-from-words.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity words_and_screening", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity natural::", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T06](E60-T06-class-affinity.md), [E60-T07](E60-T07-related-reader.md). See the [review](../findings/SYNTHESIS.md) and [subject walk](../../../../docs/contracts/subject-walk.md).

## Tasks

1. Supply only question words to the identifier. Use a scoped inventory visible before the question. Exercise both frames, alternate wording and incomplete or ambiguous requests. No key, task hint, hidden role, answer value or future material.
2. Pair with the supplied assignment. Report identification separately from retrieval, lost answers and responses where silence was required. Keep related material separate from proof.

## Acceptance criteria

- [ ] RULE-60-08. Compare routing from question words alone with the supplied assignment on matched histories. Count correct, unresolved and wrong identifications and answers. Check ambiguous names, missing scope and held-out wording across both subject frames without key access.

## Verification

```sh
hence query explain ready-subject-from-words development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity natural::
```

## Result

Local [comparison](../findings/08-subject-from-words.md). The strict reader identified five of 24 people per history from the original questions. Eight pairs of intentions had identical wording. A time qualifier resolved the separate eight-request panel on the large histories. Reopen with unscripted wording or without supplied directory attributes.
