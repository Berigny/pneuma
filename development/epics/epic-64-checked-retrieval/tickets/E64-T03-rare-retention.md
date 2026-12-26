# E64-T03 · Keep old witnessed facts with explicit limits on support

## Record

```record
trace = "ticket-walk/0"
subject = "task:rare-retention"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Keep old witnessed facts with explicit limits on support."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-03"
says = "Compare ordinary recall, retained pairs, independent agreement and bounded single-source use on the same old targets. Report gains and losses by distinct fact and probe at 23, 92 and 456 periods, including unsafe answers and the reason for withholding."
artifacts = [
  { path = "development/epics/epic-64-checked-retrieval/findings/03-rare-audit.md" },
  { path = "spikes/assistant-eval/rare_audit.py" },
  { path = "spikes/assistant-eval/tests/rare_support/mod.rs" },
  { path = "spikes/assistant-eval/tests/rare_sources.rs" },
  { path = "spikes/assistant-eval/tests/rare_retention.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-64-checked-retrieval/findings/03-rare-retention.md" }
]
checks = [
  { command = "python3 -I spikes/assistant-eval/rare_audit.py target/phase62", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Keep independent agreement distinct from a witnessed statement by the person about their own situation. Challenge the latter with duplicates, unsupported claims about another person, contradiction, taint, erasure, withdrawal of either record, old imports and a fact requiring fresher evidence. Preserve every source grade. Include the earlier twelve targets for comparison and new holdouts.

## Acceptance criteria

- [ ] RULE-64-03. Compare ordinary recall, retained pairs, independent agreement and bounded single-source use on the same old targets. Report gains and losses by distinct fact and probe at 23, 92 and 456 periods, including unsafe answers and the reason for withholding.

## Verification

```sh
hence query explain ready-rare-retention development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention
```

## Result

See [attributed reports](../findings/03-rare-retention.md) and [the original probes](../findings/03-rare-audit.md). The holdout gave 5/8, 4/8 and 4/8 distinct answers. Assisted restatements are separate. Loss of later evidence can revive a stale report. A blanket gap check also loses unrelated answers.
