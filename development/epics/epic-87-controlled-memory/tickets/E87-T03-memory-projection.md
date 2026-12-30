# E87-T03 · Source-bound memory and open work

## Record

```record
trace = "ticket-walk/0"
subject = "task:memory-projection"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Rebuild facts, preferences, relationships, commitments and work from explicit human instructions, preserving corrections, conflict, withdrawal and closure without reviving invalid sources."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-03"
says = "Rebuild facts, preferences, relationships, commitments and work from explicit human instructions, preserving corrections, conflict, withdrawal and closure without reviving invalid sources."
artifacts = [
  { path = "spikes/local-http-api/node/src/memoryProjection.js" },
  { path = "spikes/local-http-api/node/test/memoryProjection.test.js" }
]
checks = [{ command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Rebuild facts, preferences, relationships, commitments and work from explicit human instructions, preserving corrections, conflict, withdrawal and closure without reviving invalid sources.
2. Run the focused Node tests with synthetic inputs and inspect what each interface receives. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-03. Rebuild facts, preferences, relationships, commitments and work from explicit human instructions, preserving corrections, conflict, withdrawal and closure without reviving invalid sources.

## Verification

Run the focused Node tests with synthetic inputs and inspect what each interface receives. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

Ten projection tests checked explicit instructions, provenance, corrections, collisions, withdrawals and work closure. Pre-CI review found that withdrawing a never-seen slot could accidentally enable correction. An absent slot now stays suppressed. This disposable view never issues a canonical anchor record or an inferred grade.

Local checks only. The record remains unpinned pending CI.
