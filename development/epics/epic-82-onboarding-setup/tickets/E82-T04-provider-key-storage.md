# E82-T04 · Provider setup with Keychain or DPAPI key storage

## Record

```record
trace = "ticket-walk/0"
subject = "task:provider-key-storage"
context = "epic-82"
goal = "Owner request of 2026-12-29. Provider secrets live in platform key custody, and an unavailable provider says what it needs in the wizard."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-04"
says = "Provider secrets are stored in the macOS Keychain, or DPAPI on Windows, never in the repository, the vault's plain files or the UI; an unavailable provider says what it needs."
artifacts = [
  { path = "spikes/local-http-api/node/src/keychain.js" },
  { path = "spikes/local-http-api/node/src/connections.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/onboarding.js" },
  { path = "spikes/local-http-api/node/test/keychain.test.js" },
  { path = "spikes/local-http-api/node/test/connections.test.js" },
  { path = "spikes/local-http-api/node/test/onboarding.test.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** macOS Keychain storage for provider API keys, with DPAPI left to E82-T07. **Depends on** none.

## Tasks

1. Add a keychain module that reads and writes generic-password items through the platform's own tooling, with an injectable runner for tests.
2. Store a provider key through `/api/provider-key`, return only whether a key is stored, and apply it to the running provider without writing it to any file.
3. Load a stored key at server start when the environment does not supply one.
4. In the wizard, let a person paste a key for an unavailable provider, store it in the Keychain, and show the provider become ready; on unsupported platforms show the environment alternative.
5. Owner request of 2026-12-30: give browser providers a one-click Connect that opens a visible window for the person's own sign-in, keeps a persistent per-provider profile outside the repository, and marks the provider connected only after a readiness check.

## Acceptance criteria

- [ ] RULE-82-04. Provider secrets are stored in the macOS Keychain, or DPAPI on Windows, never in the repository, the vault's plain files or the UI; an unavailable provider says what it needs.

## Verification

~~~sh
hence query explain ready-provider-key-storage development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

In the spike, unclosed. `node/src/keychain.js` stores generic-password items through macOS `security`, with the secret written twice on standard input for the tool's password and retype prompts, never in process arguments or files. `/api/provider-key` stores a key and applies it to the running provider, returns only custody and configured state, and refuses unsupported platforms with 501; `startServer` loads a stored key when the environment has none. The wizard offers key entry for an unavailable API provider and marks it ready after storage. Unit and endpoint tests pass, and a live round trip on this Mac wrote, read back and removed a Keychain item successfully. Windows DPAPI stays with E82-T07, unmeasured.

On 2026-12-30 the owner asked for near-one-click provider connection. `node/src/connections.js` now gives each browser provider a persistent profile under `~/.pneumeral/browser-profiles` (or `PNEUMA_BROWSER_PROFILES`), opens a visible window for the person's own sign-in, waits for the provider's composer before writing a small connection marker, and closes the window. `/api/connect` and `/api/connections` expose it, the wizard shows a Connect CTA and the connected state, and the browser providers reuse the same profiles headlessly for replies. A live headless connection to Duck.ai succeeded; no sign-in was automated. No CI captures are claimed.
