# E83-T02 · Long-term memory anchors

## Record

```record
trace = "ticket-walk/0"
subject = "task:memory-anchors"
context = "epic-83"
goal = "Owner direction of 2026-12-30. Key facts, preferences and relationship history persist as governed anchors with grades and sources."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-83-02"
says = "Memory anchors hold key facts, preferences and relationship history with grades and sources under E59-T08; a model-written anchor follows E14-T05, and a tainted, withdrawn or erased anchor supports nothing."
artifacts = [
  { path = "spikes/local-http-api/node/src/interpretDeclaration.js" },
  { path = "spikes/local-http-api/node/test/interpretDeclaration.test.js" },
  { path = "spikes/local-http-api/node/test/interpretationCases.js" },
  { path = "spikes/local-http-api/node/test/interpretationBlind.js" },
  { path = "spikes/local-http-api/node/bench/interpretation.mjs" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/anchors.rs" },
  { path = "spikes/local-http-api/src/identity.rs" },
  { path = "spikes/local-http-api/src/custody.rs" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "development/epics/epic-83-identity-core/epic-83.contract.yaml" },
  { path = "development/epics/epic-83-identity-core/tickets/E83-T01-signed-identity-records.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/interpretation.mjs", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" },
]
captured = []
```

## Summary

**Role** engineer. **Target** long-term memory anchors on the identity core. **Depends on** E83-T01 and E59-T08's source rules. The record shapes are `anchor/0` and `anchor-withdrawal/0` in [design section 13](../../../../docs/design.md#13-the-identity-core).

## Tasks

1. Define the anchor record shape: fact, preference or relationship note, with its source and grade.
2. Give anchors temporal semantics: observation versus current assertion, correction versus conflict, valid-from and valid-until or completion states, and conflict and doubt states that never silently choose a value.
3. Source anchors only by E59-T08's rules; a model-written anchor follows E14-T05's verified-use path.
4. Prove a tainted, withdrawn or erased anchor supports nothing, including on replay, and that ordinary conversational decay does not implicitly delete a long-lived preference or open commitment.
5. Feed anchors into Epic 84's rehydration and Epic 85's continuity scenarios.

## Acceptance criteria

- [ ] RULE-83-02. Memory anchors hold key facts, preferences and relationship history with grades and sources under E59-T08; a model-written anchor follows E14-T05, and a tainted, withdrawn or erased anchor supports nothing.

## Verification

```sh
HENCE_AGENT=engineer hence task complete memory-anchors development/epics/epic-83-identity-core/epic-83-identity-core.spl --agent engineer
```

## Result

Not started.

### Default bridge integration

Explicit owner declarations now support session-scoped storage, direct recall, correction, withdrawal, completion and erasure. An owner declaration has no independent fact grade. Admission of derived or model-authored anchors remains outside this implementation. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.

A bounded first-person request can author a sealed owner declaration. Independent wording produced no exact proposals on 28 supported examples. Broad automatic promotion remains disabled. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
