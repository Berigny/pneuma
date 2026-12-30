# E75-T02 · Deterministic routing policies per task

## Record

```record
trace = "ticket-walk/0"
subject = "task:routing-policies"
context = "epic-75"
goal = "Owner direction of 2026-12-30. Routing per task is deterministic configuration checked by the rule engine, never a model judging itself."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-75-02"
says = "Routing is deterministic configuration checked by the rule engine; no model judges its own suitability, and similarity never admits a route."
artifacts = [
  { path = "development/epics/epic-75-model-orchestration/epic-75.contract.yaml" },
  { path = "docs/decisions.md" }
]
checks = [{ command = "Not run: waits for E75-T01 and the owner's routing rules", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the per-task routing policy layer. **Depends on** E75-T01 and the owner's declared routing rules.

## Tasks

1. Put the routing policy's declared rules to the owner: task classes, their latency and cost requirements, and which providers may serve each class.
2. Implement routing as deterministic configuration checked by the rule engine, with the selection recorded per turn.
3. Prove a route cannot be admitted by similarity or by a model's own nomination.

## Acceptance criteria

- [ ] RULE-75-02. Routing is deterministic configuration checked by the rule engine; no model judges its own suitability, and similarity never admits a route.

## Verification

```sh
HENCE_AGENT=engineer hence task complete routing-policies development/epics/epic-75-model-orchestration/epic-75-model-orchestration.spl --agent engineer
```

## Result

Not started.
