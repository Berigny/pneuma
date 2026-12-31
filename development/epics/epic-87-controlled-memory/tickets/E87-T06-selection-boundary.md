# E87-T06 · Single selection endpoint

## Record

```record
trace = "ticket-walk/0"
subject = "task:selection-boundary"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Use the shared chat entry with one replaceable selector accepting only bounded task metadata, reject malformed or unavailable selections and grant no authority from rank alone."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-06"
says = "Use the shared chat entry with one replaceable selector accepting only bounded task metadata, reject malformed or unavailable selections and grant no authority from rank alone."
artifacts = [
  { path = "spikes/local-http-api/node/src/selectionClient.js" },
  { path = "spikes/local-http-api/node/test/selectionClient.test.js" }
]
checks = [{ command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Use the shared chat entry with one replaceable selector accepting only bounded task metadata, reject malformed or unavailable selections and grant no authority from rank alone.
2. Run the focused Node tests with synthetic inputs and inspect what each interface receives. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-06. Use the shared chat entry with one replaceable selector accepting only bounded task metadata, reject malformed or unavailable selections and grant no authority from rank alone.

## Verification

Run the focused Node tests with synthetic inputs and inspect what each interface receives. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

Ten tests screened candidate lists and restricted selection input to the task alone. A single endpoint also switched between two scripted workers with distinct permissions. The selector was injected. No live ranking, speed or quality claim follows from this test.

Local checks only. The record remains unpinned pending CI.
