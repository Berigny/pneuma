# E84-T01 · Provider registry with capabilities and costs

## Record

```record
trace = "ticket-walk/0"
subject = "task:provider-registry"
context = "epic-84"
goal = "Owner direction of 2026-12-30. Every inference provider is described by capabilities, costs and latency behind one uniform interface."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-01"
says = "The registry describes each provider's capabilities, costs and latency requirements behind one uniform inference interface, and core code never calls a provider SDK directly."
artifacts = [
  { path = "spikes/local-http-api/node/src/provider.js" },
  { path = "spikes/local-http-api/node/src/server.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the provider registry on the spike's uniform interface. **Depends on** none.

## Tasks

1. Extend the provider interface with declared capabilities, cost and latency metadata, per provider and per model.
2. Expose the registry to the orchestrator and to the UI's model switcher without changing the chat contract.
3. Keep core code behind the uniform `complete` call; no provider SDK types cross it.
4. Record each worker's admission ([design section 13](../../../../docs/design.md#13-the-identity-core)): the eval baseline it passed, when, and the sponsor who signed it. A provider without that record cannot be routed work.

## Acceptance criteria

- [ ] RULE-84-01. The registry describes each provider's capabilities, costs and latency requirements behind one uniform inference interface, and core code never calls a provider SDK directly.

## Verification

```sh
HENCE_AGENT=engineer hence task complete provider-registry development/epics/epic-84-model-orchestration/epic-84-model-orchestration.spl --agent engineer
```

## Result

Not started.
