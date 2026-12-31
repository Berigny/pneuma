# E85-T02 · Overflow re-injection

## Record

```record
trace = "ticket-walk/0"
subject = "task:overflow-reinjection"
context = "epic-85"
goal = "Owner direction of 2026-12-30. After a context overflow, identity and current facts are re-injected from the vault, never sourced only from the surviving context."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-85-02"
says = "After a context-window overflow, the identity core and current facts are re-injected from the vault, and no identity claim is sourced only from the surviving context."
artifacts = [
  { path = "spikes/local-http-api/node/test/continuity.test.js" },
  { path = "spikes/local-http-api/node/src/server.js" }
]
checks = [{ command = "Not run: waits for E84-T03's vault rehydration", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the overflow scenario. **Depends on** E84-T03's vault rehydration.

## Tasks

1. Build a synthetic history long enough to overflow a small context budget.
2. After the overflow, assert the identity core and current facts are re-injected from the vault, and that older facts are recalled only by relevance.
3. Plant a stale identity statement in the old context and prove it cannot outrank the vault's current identity.

## Acceptance criteria

- [ ] RULE-85-02. After a context-window overflow, the identity core and current facts are re-injected from the vault, and no identity claim is sourced only from the surviving context.

## Verification

```sh
HENCE_AGENT=engineer hence task complete overflow-reinjection development/epics/epic-85-continuity-validation/epic-85-continuity-validation.spl --agent engineer
```

## Result

Not started.
