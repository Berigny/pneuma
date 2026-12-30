# E82-T99 · Fresh-machine onboarding acceptance

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-82"
goal = "Owner request of 2026-12-29. Scripted fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill, feeding Epic 29."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-82-99"
says = "Scripted fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill; every exclusion is recorded."
artifacts = [
  { path = "spikes/local-http-api/node/acceptance-macos.mjs" },
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "development/epics/epic-82-onboarding-setup/epic-82.contract.yaml" },
  { path = "development/epics/epic-82-onboarding-setup/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run: waits for E82-T01 to E82-T07 and a Windows VM", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the scripted fresh-machine acceptance drill that feeds Epic 29. **Depends on** E82-T01 to E82-T07.

## Tasks

1. On a fresh Mac and a fresh Windows VM, run the complete onboarding from install to first captured turn without opening a terminal.
2. Prove no network connection occurs except to an opted-in inference provider.
3. Run the restore-from-recovery-key drill into an empty key store and open every surviving record.
4. Record each exclusion and its authority; review the epic contract, claim register and each ticket's evidence.

## Acceptance criteria

- [ ] RULE-82-99. Scripted fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill; every exclusion is recorded.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl --agent reviewer
```

## Result

Script prepared and passing on this Mac, unclosed: the ticket's entry conditions are not met. `spikes/local-http-api/node/acceptance-macos.mjs` (`npm run acceptance:macos`) creates a fresh vault, keys and browser profiles in temporary directories, drives all five wizard steps headlessly, refuses a wrong recovery confirmation, measures chat and bridge health, selects the offline mock provider, captures a real turn with its receipt ids, confirms the recovery key is never served again, and aborts any request beyond loopback. It finishes by running the bridge suite with the restore-from-recovery-key and migration drills. All 11 checks passed on 2026-12-30. Exclusions recorded in the script's output: no wiped macOS install, no Windows VM, no external provider call; the mock provider stands in for inference. The distribution signing identity and the production app binary remain outstanding. No CI captures are claimed.
