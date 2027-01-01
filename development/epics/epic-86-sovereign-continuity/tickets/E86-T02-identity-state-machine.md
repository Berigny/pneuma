# E86-T02 · Identity and commitment state machine with golden vectors

## Record

```record
trace = "ticket-walk/0"
subject = "task:identity-state-machine"
context = "epic-86"
goal = "P0 of the 2026-12-31 review. Identity and anchor transitions are explicit, with golden vectors for every valid and invalid transition."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-86-02"
says = "The identity and anchor state machines define genesis, supersession, correction, conflict, withdrawal, restoration, erasure, completion, stale writers and broken chains, with golden vectors for every valid and invalid transition."
artifacts = [
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/anchors.rs" },
  { path = "spikes/local-http-api/src/custody.rs" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/src/identity.rs" },
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "spikes/local-http-api/node/test/projectionReplay.test.js" },
  { path = "docs/design.md", section = "14. The Pneumeral roadmap and the custody amendment" },
  { path = "docs/contracts/README.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked --features trial-read", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the identity and anchor state machine and its golden vectors. **Depends on** E86-T01.

## Tasks

1. Specify exactly one genesis, named active predecessors, and refusal of stale or branching writers.
2. Make head withdrawal leave no current identity unless a signed revert event exists; historical withdrawal does not rewrite the chain; restoration is a new signed event.
3. Define anchor lifecycle: observation vs assertion, correction vs conflict, valid-from/until, completion, withdrawal, taint and erasure.
4. Add golden vectors for every transition and invalid transition; equal prefixes and semantic versions produce byte-identical projections, ambiguous histories stay unresolved.

## Acceptance criteria

- [ ] RULE-86-02. The identity and anchor state machines define genesis, supersession, correction, conflict, withdrawal, restoration, erasure, completion, stale writers and broken chains, with golden vectors for every valid and invalid transition.

## Verification

```sh
HENCE_AGENT=engineer hence task complete identity-state-machine development/epics/epic-86-sovereign-continuity/epic-86-sovereign-continuity.spl --agent engineer
```

## Result

Not started.

### Continuity integration trial

Head and historical withdrawal are distinguished. Stale prepared edits and malformed genesis fail. Controlled anchor projections cover correction, conflict, withdrawal and completion. Cross-device merges and the full signed anchor transition matrix are open.

### Default bridge integration

Local replay retains the latest slot revision after erasure and refuses a second remember or a stale position. Completion closes a work key. These cases supplement the controlled replay vectors. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.
