# E63-T02 · Measure survival of independently supported rare facts

## Record

```record
trace = "ticket-walk/0"
subject = "task:rare-sources"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Measure survival of independently supported rare facts."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-02"
says = "Compare rare single mentions with and without independent support at 23, 92 and 456 periods. Count distinct facts and repeated questions separately. Measure gains, losses and withheld answers. Neither half of a withdrawn or erased pair can support a fact."
artifacts = [
  { path = "spikes/assistant-eval/tests/rare_sources.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/02-rare-sources.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-63.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Preserve source grades. Include Thin and Established controls, corrections, later imports and disagreement. Repetition, similarity and a second copy of one claim are insufficient as independent confirmation.

## Acceptance criteria

- [ ] RULE-63-02. Compare rare single mentions with and without independent support at 23, 92 and 456 periods. Count distinct facts and repeated questions separately. Measure gains, losses and withheld answers. Neither half of a withdrawn or erased pair can support a fact.

## Verification

```sh
hence query explain ready-rare-sources development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources
```

## Result

The [independent reader](../findings/02-rare-sources.md) recovered 4, 5 and 6 of 12 distinct facts across the three ages. The retained-pair reader recovered 11. Availability of scripted observations bounds this comparison.
