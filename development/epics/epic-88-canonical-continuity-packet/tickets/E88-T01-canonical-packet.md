# E88-T01 · Canonical continuity packet and adapter rendering

## Record

```record
trace = "ticket-walk/0"
subject = "task:canonical-packet"
context = "epic-88"
goal = "Phase B. One versioned canonical packet carries instance, read position, identity version, sourced claims, session prefix, next turn, task, capabilities and context budget, rendered deterministically by adapters."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-88-01"
says = "The canonical continuity packet carries instance and read position, identity version, sourced claims, session prefix and next turn, task, capabilities and context budget; adapters render it deterministically and record their versions."
artifacts = [
  { path = "spikes/local-http-api/node/src/promptFormatter.js" },
  { path = "spikes/local-http-api/node/src/provider.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the canonical continuity packet and deterministic adapter rendering. **Depends on** E86-T02 and the Phase A exit handoff.

## Tasks

1. Define the versioned packet: instance, read position, identity version, sourced claims, session prefix and next turn, task, permitted capabilities and context budget.
2. Render it deterministically into each provider's message, tool and modality formats; record adapter, renderer, deployment and inference settings in attribution.
3. Mark providers that cannot represent required state or controls ineligible for that task instead of silently degrading.
4. Prove equivalent canonical state across two adapters with different wire formats.

## Acceptance criteria

- [ ] RULE-88-01. The canonical continuity packet carries instance and read position, identity version, sourced claims, session prefix and next turn, task, capabilities and context budget; adapters render it deterministically and record their versions.

## Verification

```sh
HENCE_AGENT=engineer hence task complete canonical-packet development/epics/epic-88-canonical-continuity-packet/epic-88-canonical-continuity-packet.spl --agent engineer
```

## Result

Not started. The plain-heading prompt formatter is the first adapter to migrate to the packet.
