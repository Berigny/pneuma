# E86-T04 · One-position projection and rehydration

## Record

```record
trace = "ticket-walk/0"
subject = "task:projection-rehydration"
context = "epic-86"
goal = "P1 of the 2026-12-31 review. Identity, claims, session turns and next-turn numbering come from one checked log position, with in-flight invalidation and snapshot-plus-delta equal to a full fold."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-86-04"
says = "Identity, claims, session turns and next-turn numbering come from one checked log position, with in-flight invalidation and snapshot-plus-delta equal to a full fold."
artifacts = [
  { path = "spikes/local-http-api/src/anchors.rs" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/06-integration-review.md" },
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/node/src/persistentAssistant.js" },
  { path = "spikes/local-http-api/node/src/memoryProjection.js" },
  { path = "spikes/local-http-api/node/test/projectionReplay.test.js" },
  { path = "spikes/local-http-api/node/test/persistentAssistant.test.js" },
  { path = "spikes/local-http-api/node/test/surfaceContinuity.test.js" },
  { path = "spikes/local-http-api/tests/session_position.rs" },
  { path = "spikes/local-http-api/tests/trial_read.rs" },
  { path = "docs/decisions.md" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/src/session_read.rs" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked --features trial-read", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** one consistent projection service and its in-flight invalidation. **Depends on** E86-T03 and E84-T03.

## Tasks

1. Bind identity, anchors, recall and session turns to one vault, instance, person, project, session and log position.
2. Resume from the next stored turn; reject gaps and stale writers; bind every released claim to its source and read sequence.
3. Recheck snapshot and grant immediately before dispatch; mark or withhold responses whose supporting state changed in flight, and capture what occurred with provenance.
4. Use verified projection snapshots plus deterministic deltas; a failed hash or version check forces reconstruction, and snapshot-plus-delta equals a full fold.

## Acceptance criteria

- [ ] RULE-86-04. Identity, claims, session turns and next-turn numbering come from one checked log position, with in-flight invalidation and snapshot-plus-delta equal to a full fold.

## Verification

```sh
HENCE_AGENT=engineer hence task complete projection-rehydration development/epics/epic-86-sovereign-continuity/epic-86-sovereign-continuity.spl --agent engineer
```

## Result

Not started. In-memory history remains an authority in the spike and must be removed.

### Continuity integration trial

The controlled-session/1 trial binds reads to the verified vault head, identity, person, scope and session. Another session advancing the head prevents a stale append. The projection checks the prefix before applying a delta and agrees with a full fold on the scripted histories. The bridge still verifies and reads the full prefix. This is an in-memory optimisation only.

### Default bridge integration

The default chat read binds the verified transcript, active declarations, identity and next ordinal to the checked vault head. The local tests cover stale captures, cold replay and a bounded recent suffix. This path uses full verification on each read. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.

Ordinary chat-session/2 checks identity and history together and counts legacy private pairs withheld from the numbered suffix. No recovery of unnumbered histories is claimed. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
