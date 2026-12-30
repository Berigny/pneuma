# E84-T06 · Preference trial

## Record

```record
trace = "ticket-walk/0"
subject = "task:preference-trial"
context = "epic-84"
goal = "Test the owner's global inference preferences with synthetic libraries and independently checked workers before activating T02."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-06"
says = "Exercise model discovery, persistent preferences, signed worker checks, task ranking, spending limits and restricted memory in an isolated local trial."
artifacts = [
  { path = "spikes/local-http-api/Cargo.toml" },
  { path = "spikes/local-http-api/Cargo.lock" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/routing.rs" },
  { path = "spikes/local-http-api/node/src/autoRouting.js" },
  { path = "spikes/local-http-api/node/src/inferencePolicy.js" },
  { path = "spikes/local-http-api/node/src/customProviders.js" },
  { path = "spikes/local-http-api/node/src/providerRegistry.js" },
  { path = "spikes/local-http-api/node/src/providers/openaiApi.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/persistentAssistant.js" },
  { path = "spikes/local-http-api/node/test/autoRouting.test.js" },
  { path = "spikes/local-http-api/node/test/inferencePolicy.test.js" },
  { path = "spikes/local-http-api/node/test/providerForm.test.js" },
  { path = "spikes/local-http-api/node/test/persistentAssistant.test.js" },
  { path = "spikes/local-http-api/public/index.html" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/public/providerForm.js" },
  { path = "spikes/local-http-api/public/onboarding.js" },
  { path = "spikes/local-http-api/public/styles.css" },
  { path = "spikes/local-http-api/README.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Independent local experiment under the [decision](../../../../docs/decisions.md#global-inference-preferences) and design sections 9 and 13. Use the existing registry and session prototypes as fixtures. Use synthetic providers only. No paid calls.

## Tasks

1. Exercise the library setup and global preferences with a synthetic catalog and bounded refresh.
2. Check the rule engine, cost accounting and task-specific ranking against changing evidence.
3. Exercise automatic chat, controlled releases and refusals. Keep manual compatibility and report exclusions.

## Acceptance criteria

- [ ] RULE-84-06. Exercise model discovery, persistent preferences, signed worker checks, task ranking, spending limits and restricted memory in an isolated local trial.

## Verification

Run the local bridge and Node suites including the real rule checker. Keep checks separate from CI captures.

## Result

Awaiting local checks.
