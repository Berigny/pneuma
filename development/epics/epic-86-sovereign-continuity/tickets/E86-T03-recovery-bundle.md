# E86-T03 · Minimum recovery bundle

## Record

```record
trace = "ticket-walk/0"
subject = "task:recovery-bundle"
context = "epic-86"
goal = "P0 of the 2026-12-31 review. Recovery is a bundle of ciphertext, key generations, an independent witness, suppression records and semantic versions, not a key alone."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-86-03"
says = "The minimum recovery bundle is matching ciphertext, key generations, an independent current witness, suppression records and semantic versions; stale copies, same-length forks and missing witnesses fail explicitly."
artifacts = [
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/restore.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "development/epics/epic-53-durable-across-years/README.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "cd spikes/local-http-api && cargo test --locked --test capture_bridge", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the corrected recovery bundle and its failure cases. **Depends on** E86-T02 and E53's sealed exchange.

## Tasks

1. Define the bundle: matching ciphertext or sealed exchange, key generations, an independent current checkpoint or anchor witness, tombstone and withdrawal records, and schema and semantic versions.
2. Restore into an empty key store: same instance and every surviving anchor, with withdrawn and erased anchors still absent.
3. Refuse stale backups, same-length forks, missing event ranges and missing witnesses explicitly; never reconstruct a current self from gaps.
4. Separate device migration, disaster recovery and rollback rejection, each with its evidence requirements.

## Acceptance criteria

- [ ] RULE-86-03. The minimum recovery bundle is matching ciphertext, key generations, an independent current witness, suppression records and semantic versions; stale copies, same-length forks and missing witnesses fail explicitly.

## Verification

```sh
HENCE_AGENT=engineer hence task complete recovery-bundle development/epics/epic-86-sovereign-continuity/epic-86-sovereign-continuity.spl --agent engineer
```

## Result

Not started. The existing `recovery_key_restores_vault_into_an_empty_key_store` test proves the vault path only; the bundle semantics and failure cases are open.

### Default bridge integration

The default bridge can save a separate current witness and start an already recovered vault under its exact checked position. The witness cannot supply missing ciphertext or keys. Independent device exchange remains unverified. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.
