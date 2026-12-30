# E82-T06 · Updates and record-preserving migration

## Record

```record
trace = "ticket-walk/0"
subject = "task:updates-migration"
context = "epic-82"
goal = "Owner request of 2026-12-29. An update or reinstall preserves the vault and onboarding state, and a migration check proves records open after the update."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-82-06"
says = "An update or reinstall preserves the vault and its onboarding state, and a migration check proves records open after the update."
artifacts = [
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "development/epics/epic-82-onboarding-setup/findings/SYNTHESIS.md" }
]
checks = [{ command = "cd spikes/local-http-api && cargo test --locked", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** record-preserving update behaviour and its migration check. **Depends on** E82-T02's vault and onboarding state.

## Tasks

1. Reuse `spikes/mcp-thin/setup.py`'s rule that reinstalling updates the build and keeps records, and `install.ps1`'s `active.sha256` selection so a running process keeps its old build until restart.
2. Add a migration check: write turns and onboarding progress, reopen the vault with a new build, and prove the records, identity and progress all open unchanged.
3. Prove the recovery key stays hidden after acknowledgment across the update.
4. Record what a downgrade or an incompatible format would do, and refuse rather than silently rewriting state.

## Acceptance criteria

- [ ] RULE-82-06. An update or reinstall preserves the vault and its onboarding state, and a migration check proves records open after the update.

## Verification

```sh
HENCE_AGENT=engineer hence task complete updates-migration development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl --agent engineer
```

## Result

In the spike, unclosed. `reopen_preserves_records_identity_and_onboarding_state` writes a turn, identity and wizard progress, reopens the same directories as an update would, and finds every record, the identity and the progress unchanged, with the acknowledged recovery key still hidden and new writes working. `unreadable_onboarding_state_is_refused_not_rewritten` proves malformed `onboarding.json` is refused with the file left untouched rather than silently reset. `recovery_key_restores_vault_into_an_empty_key_store` restores generation 1 from `recovery.key` alone into an empty key store and opens the surviving record. The macOS acceptance script re-runs the whole suite as its final drill. No CI captures are claimed.
