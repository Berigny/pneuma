# E65-T02 · Resolve naturally phrased questions across domains

## Record

```record
trace = "ticket-walk/0"
subject = "task:natural"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Resolve naturally phrased questions across domains."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-02"
says = "Measure words alone and at most one neutral clarification across both frames and new domains. Report wrong identities, lost and recovered answers, unresolved cases, disclosures and context costs on a separate held-out panel."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/findings/02-independent.md" },
  { path = "spikes/assistant-eval/tests/same_name/independent.rs" },
  { path = "spikes/assistant-eval/tests/same_name.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/assistant-eval/tests/same_name/natural.rs" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/02-natural.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Include natural variants, distractors and identical names in several domains. Test unknown, partial and misleading cues, roles changing with time, ambiguity after one exchange and loss of a source. Preserve lineage. The requested answer, fixture key and hidden role cannot choose a subject.

## Acceptance criteria

- [ ] RULE-65-02. Measure words alone and at most one neutral clarification across both frames and new domains. Report wrong identities, lost and recovered answers, unresolved cases, disclosures and context costs on a separate held-out panel.

## Verification

```sh
hence query explain ready-natural development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name
```

## Result

See [controlled and holdout panels](../findings/02-natural.md) and [the additional author](../findings/02-independent.md). One exchange gave 9/11 on the first holdout. On the independent panel the extension raised 4/16 to 7/16 after clarification. No control identified a person or gave an answer. More open wording remains unresolved.
