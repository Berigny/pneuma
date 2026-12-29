# E73-T03 · Client-connection wizard with a health check

## Record

```record
trace = "ticket-walk/0"
subject = "task:client-connection"
context = "epic-73"
goal = "Owner request of 2026-12-29. The wizard detects supported clients, reports their state honestly, and proves the chat and capture bridge with a live health check."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-03"
says = "The connection step detects supported clients, reports their state honestly, and proves the chat and capture bridge with a live health check; it never answers a client's approvals for the person."
artifacts = [
  { path = "spikes/local-http-api/node/src/clients.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/onboarding.js" },
  { path = "spikes/local-http-api/public/onboarding.css" },
  { path = "spikes/local-http-api/node/test/clients.test.js" },
  { path = "spikes/local-http-api/node/test/onboarding.test.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** a connection step in the wizard that detects supported clients and runs a real health check. **Depends on** none.

## Tasks

1. Detect supported clients (Claude Code, Codex, a local model runtime) by probing their commands, with an injectable detector for tests.
2. Report the chat server and capture bridge health from live requests; an unmeasured state is reported as unknown, never as healthy.
3. Explain that plugin setup for other clients comes from the desktop trial, and never answer a client's approvals for the person.
4. Let the person re-run the health check and continue regardless, with the state visible.

## Acceptance criteria

- [ ] RULE-73-03. The connection step detects supported clients, reports their state honestly, and proves the chat and capture bridge with a live health check; it never answers a client's approvals for the person.

## Verification

~~~sh
hence query explain ready-client-connection development/epics/epic-73-onboarding-setup/epic-73-onboarding-setup.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

Not started.
