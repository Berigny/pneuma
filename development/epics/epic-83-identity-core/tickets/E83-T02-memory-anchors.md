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
  { path = "development/epics/epic-83-identity-core/epic-83.contract.yaml" },
  { path = "development/epics/epic-83-identity-core/tickets/E83-T01-signed-identity-records.md" }
]
checks = [{ command = "Not run: waits for E83-T01", by = "local" }]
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
