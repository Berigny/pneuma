# E88-T02 · Worker registry and admission lifecycle

## Record

```record
trace = "ticket-walk/0"
subject = "task:worker-registry"
context = "epic-88"
goal = "Phase B. The worker registry records capabilities, deployment revisions, context limits, tariffs, availability, independent task evidence, admission expiry and revocation."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-88-02"
says = "The worker registry records capabilities, deployment revisions where available, context limits, tariffs, availability, independent task evidence, admission expiry and revocation."
artifacts = [
  { path = "spikes/local-http-api/node/src/customProviders.js" },
  { path = "spikes/local-http-api/node/src/providerRegistry.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the complete worker registry and admission lifecycle. **Depends on** E88-T01 and E84-T01.

## Tasks

1. Extend registry entries with deployment revisions where available, context limits, tariffs and availability.
2. Record independent task evidence with its baseline, expiry and revocation, separate from the release grant.
3. Refuse selection on unknown cost, stale evidence or revoked admission; expired evidence never admits a worker.
4. Keep sponsor-signed admission records, with key rotation and revocation while the instance id stays stable.

## Acceptance criteria

- [ ] RULE-88-02. The worker registry records capabilities, deployment revisions where available, context limits, tariffs, availability, independent task evidence, admission expiry and revocation.

## Verification

```sh
HENCE_AGENT=engineer hence task complete worker-registry development/epics/epic-88-canonical-continuity-packet/epic-88-canonical-continuity-packet.spl --agent engineer
```

## Result

Not started.
