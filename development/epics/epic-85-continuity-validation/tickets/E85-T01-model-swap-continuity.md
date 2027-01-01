# E85-T01 · Mid-session model-swap continuity

## Record

```record
trace = "ticket-walk/0"
subject = "task:model-swap-continuity"
context = "epic-85"
goal = "Owner direction of 2026-12-30. One session crosses a model swap with identical identity inputs, shared recall and per-model attribution in the signed event."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-85-01"
says = "A mid-session model swap presents byte-identical identity inputs to each provider, recalls the shared session across the swap, and attributes each reply to its provider in the signed event."
artifacts = [
  { path = "spikes/local-http-api/node/bench/liveContinuity.mjs" },
  { path = "spikes/local-http-api/node/bench/providerContinuity.mjs" },
  { path = "spikes/local-http-api/node/bench/providerContinuity.md" },
  { path = "spikes/local-http-api/node/test/providerContinuity.test.js" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "spikes/local-http-api/node/test/continuity.test.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/src/lib.rs" }
]
checks = [
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" },
  { command = "cd spikes/local-http-api/node && npm test", by = "local" },
  { command = "cd spikes/local-http-api && cargo test --locked --test capture_bridge", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the first end-to-end proof of the model-agnostic thesis. **Depends on** none.

## Tasks

1. Drive one session through two providers in one vault: turn 1 with model A, turn 2 with model B.
2. Assert the identity string, posture and rules are byte-identical for both providers.
3. Assert model B receives turn 1's prompt and reply as recalled context from the same vault.
4. Attribute each reply's signed event to its provider, keeping dedup keyed on the turn id as well.
5. Extend to A → B → C with at least one local and one remote-capable adapter, introducing overflow, restart, correction, source withdrawal, unavailable providers and network loss; require state, policy and provenance to remain intact even when tone varies.

## Acceptance criteria

- [ ] RULE-85-01. A mid-session model swap presents byte-identical identity inputs to each provider, recalls the shared session across the swap, and attributes each reply to its provider in the signed event.

## Verification

~~~sh
hence query explain ready-model-swap-continuity development/epics/epic-85-continuity-validation/epic-85-continuity-validation.spl
cd spikes/local-http-api/node && npm test
cd spikes/local-http-api && cargo test --locked --test capture_bridge
~~~

## Result

In the spike, unclosed. `node/test/continuity.test.js` passes: identity, posture and rules are identical for `mock-a` and `mock-b`; `mock-b` receives `Who are you?` and `Reply from model A.` as recalled context; the capture calls record `mock-a` then `mock-b` with distinct reply ids and grades. The reply's capture event in `spikes/local-http-api/src/lib.rs` now carries the provider id, with dedup still keyed on the turn id, and all eight bridge tests pass. Mock providers stand in for two model families; a live two-provider comparison and persona-judgement criteria remain for the review. No CI captures are claimed.

Local switch tests also interleaved two sessions and verified that ending one kept the other intact. On a fresh ordinary server the scripted recall returned a hit but the transcript was empty and the server reused the first turn number. A warm transcript could repeat a superseded value even after recall excluded it. These controls establish the need for E84-T03. They do not verify the vault signature.

Three offline models on two runtimes exercised switches and restarts. Direct reads retained all citations. Ordinary workers gave one exact answer in twelve supported probes. This does not establish byte parity across providers. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
