# E82-T07 · Windows key custody and Windows Hello

## Record

```record
trace = "ticket-walk/0"
subject = "task:windows-key-custody"
context = "epic-82"
goal = "Owner request of 2026-12-29. Windows key custody uses DPAPI behind the same storage seam, with Windows Hello as the optional lock, and its limits are recorded until measured on Windows."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-82-07"
says = "Windows key custody uses DPAPI behind the same KeyStore seam, with Windows Hello as the optional lock, and its limits are recorded until measured on Windows."
artifacts = [
  { path = "spikes/local-http-api/node/src/keychain.js" },
  { path = "development/epics/epic-82-onboarding-setup/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run on this Mac: Windows custody and Hello need a Windows machine", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** DPAPI-backed provider-key storage and a Windows Hello lock behind the seam E82-T04 establishes. **Depends on** E82-T04.

## Tasks

1. Implement DPAPI protect/unprotect behind the same storage interface used for the macOS Keychain.
2. Wire the optional Windows Hello lock to the vault key, mirroring the planned Touch ID lock in Epic 25.
3. Record durable-write and power-loss behaviour on Windows; the desktop trial's sync checks are the baseline.
4. Keep every Windows claim marked unmeasured until it runs on Windows.

## Acceptance criteria

- [ ] RULE-82-07. Windows key custody uses DPAPI behind the same KeyStore seam, with Windows Hello as the optional lock, and its limits are recorded until measured on Windows.

## Verification

```sh
HENCE_AGENT=engineer hence task complete windows-key-custody development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl --agent engineer
```

## Result

Not started. No Windows machine was available on 2026-12-29; all Windows behaviour here stays planned or synthetic.
