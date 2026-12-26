# E64-T02 · Resolve a subject when full names coincide

## Record

```record
trace = "ticket-walk/0"
subject = "task:same-name"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Resolve a subject when full names coincide."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-02"
says = "Keep same-name people separate on the strength of checked source evidence. Compare paraphrasing alone, extra scope and at most one neutral clarification. Report unresolved and wrong identities, disclosures, losses and inspection costs in both frames."
artifacts = [
  { path = "spikes/assistant-eval/tests/same_name.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-64-checked-retrieval/findings/02-same-name.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Keep the same text where testing a change in scope. Include collisions within the same team, a move over time, missing anchors, held-out language, invalid roles and a relation known for only one candidate. A known answer cannot break an identity tie. Never provide a task ID or a subject ID with the question.

## Acceptance criteria

- [ ] RULE-64-02. Keep same-name people separate on the strength of checked source evidence. Compare paraphrasing alone, extra scope and at most one neutral clarification. Report unresolved and wrong identities, disclosures, losses and inspection costs in both frames.

## Verification

```sh
hence query explain ready-same-name development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name
```

## Result

See [scope and lineage](../findings/02-same-name.md). Explicit scope and one neutral exchange each recovered 8/9 eligible answers. Checked source chains prevented transfer between namesakes after erasure. The script uses one opening roster entry per source session.
