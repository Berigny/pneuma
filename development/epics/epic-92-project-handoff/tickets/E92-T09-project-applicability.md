# E92-T09 · Decision applicability

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-applicability"
context = "epic-92"
goal = "Decision applicability for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-09"
says = "The rule engine distinguishes unchanged inputs, review, blockage and insufficient evidence without rewriting historical statements or reviving withdrawn items."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/06-current-checks-and-cost.md" },
  { path = "development/tools/project_check.py" },
  { path = "development/tools/attest_project_check.mjs" },
  { path = "development/tools/test_project_check.py" },
  { path = "spikes/local-http-api/node/src/projectChecks.js" },
  { path = "spikes/local-http-api/node/test/projectChecks.test.js" },
  { path = "spikes/local-http-api/src/applicability.rs" },
  { path = "spikes/local-http-api/src/applicability.toml" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "crates/pneuma-rules/tests/applicability_trial.rs" },
  { path = "tools/hand_mutants.toml" },
  { path = "development/epics/epic-92-project-handoff/findings/05-repository-aware-restart.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_project_check.py", by = "local" },
  { command = "cargo test --offline --locked --release -p pneuma-rules --test applicability_trial", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Independent fixture against the handoff contract. Origin in the [owner decision](../../../../docs/decisions.md#repository-aware-handoff).

## Tasks

The rule engine distinguishes unchanged inputs, review, blockage and insufficient evidence without rewriting historical statements or reviving withdrawn items. Verify the boundary with both positive and negative cases. Preserve the original statement, source revision and custody rules.

## Acceptance criteria

- [ ] RULE-92-09. The rule engine distinguishes unchanged inputs, review, blockage and insufficient evidence without rewriting historical statements or reviving withdrawn items.

## Verification

Run the named synthetic cases and recheck the combined demonstration before review. Keep manual checks separate from CI.

## Result

See the [local comparison](../findings/05-repository-aware-restart.md). Independent review and exact revision CI are pending.

[Follow-up observations and remaining checks](../findings/06-current-checks-and-cost.md) are local only.
