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
  { path = "tools/hand_mutants.toml" },
  { path = "crates/pneuma-rules/tests/routing_trial.rs" },
  { path = "spikes/local-http-api/src/routing.toml" },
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
  { path = "spikes/local-http-api/node/test/routingBridge.js" },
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
checks = [
  { command = "cargo test --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read", by = "local" },
  { command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" },
  { command = "python3 -I -B tools/hand_mutants.py E84-T06", by = "local" }
]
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

The synthetic trial accepted a library without a typed model id, withheld an unsigned choice, then served an independently admitted deployment through the compatibility endpoint. Refreshing an empty catalog removed eligibility. A local-only policy, stale evidence, missed silence, unknown prices, an unaffordable reservation and changed admission all stopped calls. The controlled memory trial chose the lower-ranked permitted worker, kept cited recall local and refused a stale grant after correction.

Global preferences and a manual override share the same listener. The budget is reserved before dispatch, then reduced only for confirmed usage. The host supplies independent evaluations and remains responsible for the service contract. A rule test covers all 64 combinations of six eligibility facts. A hand mutation removing the monthly constraint failed that test. Browser checks exercised unit conversion, a narrow viewport and persistence across reload. These checks leave T02's deployment decision and T06's CI evidence open. No live service, paid inference or general-purpose task classifier was tested.
