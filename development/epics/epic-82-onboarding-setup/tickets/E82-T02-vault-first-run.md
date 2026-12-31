# E82-T02 · First-run vault creation and the recovery-key ceremony

## Record

```record
trace = "ticket-walk/0"
subject = "task:vault-first-run"
context = "epic-82"
goal = "Owner request of 2026-12-29. The first run creates the vault, shows its location, offers a device-lock preference, and holds the recovery key ceremony once."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-82-02"
says = "The first run creates the vault, shows its location, offers an optional device lock, and presents the recovery key once with a confirmation step; after acknowledgment the key is never served again."
artifacts = [
  { path = "spikes/local-http-api/tests/onboarding_recovery.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "spikes/local-http-api/node/src/onboardingClient.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/onboarding.js" },
  { path = "spikes/local-http-api/public/onboarding.css" },
  { path = "spikes/local-http-api/node/test/onboarding.test.js" }
]
checks = [
  { command = "cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --test onboarding_recovery", by = "local" },
  { command = "cd spikes/local-http-api && cargo test --locked --test capture_bridge", by = "local" },
  { command = "cd spikes/local-http-api/node && npm test", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the first-run vault and recovery-key ceremony in the isolated spike. **Depends on** none. The prototype landed first as an owner-requested experiment on 2026-12-29; this record formalises it. When E83-T01 lands, this step also creates the identity core as signed records with an instance UUID, replacing the sidecar `identity.json`.

## Tasks

1. Persist the vault's recovery secret in the private keys directory with owner-only permissions when the vault is created; never inside the repository.
2. Serve the wizard's state and the recovery key from `/onboarding`, hiding the key after acknowledgment.
3. Show the vault's real path, a device-unlock preference, and a confirmation step that requires the key's last eight characters and a safe-storage confirmation.
4. Keep the device-lock toggle honest: it is a stored preference until the signed app enforces it.

## Acceptance criteria

- [ ] RULE-82-02. The first run creates the vault, shows its location, offers an optional device lock, and presents the recovery key once with a confirmation step; after acknowledgment the key is never served again.

## Verification

~~~sh
hence query explain ready-vault-first-run development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl
cd spikes/local-http-api && cargo test --locked --test capture_bridge
cd spikes/local-http-api/node && npm test
~~~

## Result

In the spike, unclosed. `CaptureBridge::start` writes `recovery.key` with mode 0600 at vault creation; `/onboarding` returns the vault path, wizard progress and the key only until `recovery_acknowledged`. The wizard validates the last eight characters against the real key and refuses to continue otherwise. The bridge test checks permissions, one-time exposure and progress merging; the jsdom click-through checks the ceremony and a wrong confirmation. A live browser run on a fresh vault confirmed the flow. No CI captures are claimed.

The isolated bridge now consumes display permission before updating wizard progress. Stale writes, restart, concurrent updates and lost progress are covered by ten local Rust tests. Initialisation locks the vault and key directories, resumes a pending display and checks the vault binding before showing a key. A stale copy of the key directory cannot undo the acknowledgement in the vault. Legacy vaults without a known pending display keep the key private. This can prevent an unfinished legacy wizard from showing it again. Recovery custody remains intact.
