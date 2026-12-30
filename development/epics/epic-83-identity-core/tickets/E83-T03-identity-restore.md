# E83-T03 · Identity restore and portability

## Record

```record
trace = "ticket-walk/0"
subject = "task:identity-restore"
context = "epic-83"
goal = "Owner direction of 2026-12-30. A restore or a sealed device exchange reopens the same instance UUID and every surviving anchor."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-03"
says = "A restore from the recovery key alone, and a sealed exchange to a second device, reopen the same instance UUID and every surviving anchor."
artifacts = [
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "development/epics/epic-53-durable-across-years/README.md" }
]
checks = [{ command = "cd spikes/local-http-api && cargo test --locked --test capture_bridge", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** identity restore and cross-device portability. **Depends on** E83-T01 and E53's sealed exchange.

## Tasks

1. Extend the recovery drill: after a restore from the recovery key alone into an empty key store, the instance UUID and every surviving anchor open.
2. Carry the identity core through E53's sealed folder exchange to a second device with the same UUID.
3. Prove withdrawn and erased anchors stay gone after both paths.
4. Record the continuity scenario in Epic 76-T04.

## Acceptance criteria

- [ ] RULE-83-03. A restore from the recovery key alone, and a sealed exchange to a second device, reopen the same instance UUID and every surviving anchor.

## Verification

```sh
HENCE_AGENT=engineer hence task complete identity-restore development/epics/epic-83-identity-core/epic-83-identity-core.spl --agent engineer
```

## Result

Not started. The existing `recovery_key_restores_vault_into_an_empty_key_store` test proves the vault path; the identity-core form waits for E83-T01.
