# E83-T03 · Identity restore and portability

## Record

```record
trace = "ticket-walk/0"
subject = "task:identity-restore"
context = "epic-83"
goal = "Owner direction of 2026-12-30. A restore or a sealed device exchange reopens the same instance UUID and every surviving anchor."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-83-03"
says = "The minimum recovery bundle — matching ciphertext, key generations, an independent current witness, suppression records and semantic versions — and a sealed exchange to a second device reopen the same instance UUID and every surviving anchor; stale copies, same-length forks and missing witnesses fail explicitly."
artifacts = [
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "development/epics/epic-83-identity-core/epic-83.contract.yaml" },
  { path = "development/epics/epic-83-identity-core/epic-83-identity-core.spl" },
  { path = "development/tools/test_runtime_handoffs.py" },
  { path = "development/epics/epic-53-durable-across-years/README.md" }
]
checks = [
  { command = "cd spikes/local-http-api && cargo test --locked --test capture_bridge", by = "local" },
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_runtime_handoffs.py -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** identity restore and cross-device portability. **Depends on** E83-T01 and E53's sealed exchange.

## Tasks

1. Extend the recovery drill to the minimum bundle: matching ciphertext, key generations, an independent current checkpoint or anchor witness, tombstone and withdrawal records, and schema and semantic versions. A recovery key alone is not a backup.
2. Restore into an empty key store: the instance UUID and every surviving anchor open; withdrawn and erased anchors stay gone.
3. Carry the identity core through E53's sealed folder exchange to a second device with the same UUID.
4. Refuse stale backups, same-length forks, missing event ranges and missing witnesses explicitly, and separate device migration, disaster recovery and rollback rejection.
5. Record the continuity scenario in Epic 85-T04.

## Acceptance criteria

- [ ] RULE-83-03. The minimum recovery bundle — matching ciphertext, key generations, an independent current witness, suppression records and semantic versions — and a sealed exchange to a second device reopen the same instance UUID and every surviving anchor; stale copies, same-length forks and missing witnesses fail explicitly.

## Verification

```sh
HENCE_AGENT=engineer hence task complete identity-restore development/epics/epic-83-identity-core/epic-83-identity-core.spl --agent engineer
```

## Result

Not started. The existing `recovery_key_restores_vault_into_an_empty_key_store` test proves the vault path only; the minimum bundle and its failure cases are open. Acceptance no longer reads "from the recovery key alone" (P0 of the 2026-12-31 review).
