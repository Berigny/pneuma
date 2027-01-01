# E87-T04 · Continuity across interfaces

## Record

```record
trace = "ticket-walk/0"
subject = "task:surface-continuity"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Compare independent text and simulated device clients across restarts and task changes, checking the same cited current state and the absence of withdrawn material or device actions."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-04"
says = "Compare independent text and simulated device clients across restarts and task changes, checking the same cited current state and the absence of withdrawn material or device actions."
artifacts = [
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "spikes/local-http-api/node/test/surfaceContinuity.test.js" }
]
checks = [
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" },
  { command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Compare independent text and simulated device clients across restarts and task changes, checking the same cited current state and the absence of withdrawn material or device actions.
2. Run the focused Node tests with synthetic inputs and inspect what each interface receives. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-04. Compare independent text and simulated device clients across restarts and task changes, checking the same cited current state and the absence of withdrawn material or device actions.

## Verification

Run the focused Node tests with synthetic inputs and inspect what each interface receives. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

A synthetic client alternated between the native and compatibility interfaces across three cold stacks. Both returned the corrected value with the same source, withheld withdrawn material, retained open work and excluded completed items. Wrong sessions, injected history and device actions were refused. The simulated device exercised text only.

Local checks only. The record remains unpinned pending CI.

The controlled surface check now verifies cited prompt ids through its scoped session and requires absence from public search. Ordinary compatibility reads stay local. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
