# E84-T03 · Session rehydration and model attribution

## Record

```record
trace = "ticket-walk/0"
subject = "task:rehydration-attribution"
context = "epic-84"
goal = "Owner direction of 2026-12-30. Every turn's context is rebuilt from the vault, and each reply is attributed to its provider in the signed event."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-03"
says = "Every turn's context is rehydrated from the vault — identity, relevant recall and session turns read from the log — and each reply is attributed to its provider in the signed event."
artifacts = [
  { path = "spikes/local-http-api/node/bench/sessionScale.mjs" },
  { path = "spikes/local-http-api/node/bench/sessionScale.md" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/src/session_read.rs" },
  { path = "spikes/local-http-api/node/src/persistentAssistant.js" },
  { path = "spikes/local-http-api/node/test/surfaceContinuity.test.js" },
  { path = "spikes/local-http-api/tests/session_position.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/continuity.test.js" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/sessionScale.mjs --sizes 64,512,1024 --samples 3 --seconds 620", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "cd spikes/local-http-api/node && npm test", by = "local" },
  { command = "cd spikes/local-http-api && cargo test --locked --test capture_bridge", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked --features trial-read", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** vault-sourced session state and complete model attribution. **Depends on** E84-T01 and E83-T01 for the signed identity core. The attribution half landed in the spike on 2026-12-30.

## Tasks

1. Replace the Node server's in-memory session history with turns read back from the log on each request, bound to one vault, instance, person, project, session and log position.
2. Rehydrate identity, relevant recall and session turns for whichever provider drives the turn.
3. Attribute each reply's signed event to its provider, keeping dedup keyed on the turn id as well.
4. Prove a restart loses no session state: after a server restart, the next turn recalls the same session, with no turn reuse.
5. Recheck the snapshot and release grant immediately before dispatch; mark or withhold responses whose supporting state changed in flight, and use verified projection snapshots plus deterministic deltas that equal a full fold.

## Acceptance criteria

- [ ] RULE-84-03. Every turn's context is rehydrated from the vault — identity, relevant recall and session turns read from the log — and each reply is attributed to its provider in the signed event.

## Verification

```sh
HENCE_AGENT=engineer hence task complete rehydration-attribution development/epics/epic-84-model-orchestration/epic-84-model-orchestration.spl --agent engineer
```

## Result

Partly in the spike, unclosed. The reply's capture event now carries the provider id, with dedup still keyed on the turn id, and `node/test/continuity.test.js` proves a mid-session swap: identical identity strings, posture and rules for two providers, turn 1 recalled for the second provider, and capture calls attributed `mock-a` then `mock-b`. In-memory history and read-back of attribution remain open.

### Continuity integration trial

The opt-in controlled listener uses one checked session response for both interfaces after bootstrap. A stale read position prevents append. Ordinary free-form manual chat still uses process-local history. Its migration and general rehydration remain open.

### Default bridge integration

Ordinary chat checks and resumes numbered pairs across application restarts. A worker switch uses the current checked position. A stale response fails capture. Separate signed worker attribution remains open. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.

Ordinary chat reads profile and history together. Timings through 1,024 pairs show substantial replay cost. Append still checks the position again. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
