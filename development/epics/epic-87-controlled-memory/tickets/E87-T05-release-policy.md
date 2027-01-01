# E87-T05 · Worker disclosure policy

## Record

```record
trace = "ticket-walk/0"
subject = "task:release-policy"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Apply host-defined task, worker, privacy and size limits to the minimum set of requested current claims and refuse missing or ambiguous authority."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-05"
says = "Apply host-defined task, worker, privacy and size limits to the minimum set of requested current claims and refuse missing or ambiguous authority."
artifacts = [
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/providers/ollama.js" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/node/test/providerContinuity.test.js" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/06-integration-review.md" },
  { path = "spikes/local-http-api/node/src/memoryRelease.js" },
  { path = "spikes/local-http-api/node/test/memoryRelease.test.js" }
]
checks = [
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" },
  { command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Apply host-defined task, worker, privacy and size limits to the minimum set of requested current claims and refuse missing or ambiguous authority.
2. Run the focused Node tests with synthetic inputs and inspect what each interface receives. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-05. Apply host-defined task, worker, privacy and size limits to the minimum set of requested current claims and refuse missing or ambiguous authority.

## Verification

Run the focused Node tests with synthetic inputs and inspect what each interface receives. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

Nine policy tests covered exact host grants, ambiguity, locality, private material and byte limits. Host tests also required the independent adapter pin for local treatment and checked the final transformed bytes. Pattern-based filtering cannot recognise every sensitive phrase. External release always requires a grant for the exact source.

Local checks only. The record remains unpinned pending CI.

Manual external selection in verified chat is refused. Both chat routes denied synthetic ungranted workers with zero calls. Authorised automation remains separately governed. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
