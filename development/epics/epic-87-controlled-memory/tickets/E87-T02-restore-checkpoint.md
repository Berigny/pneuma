# E87-T02 · Portable identity and rollback protection

## Record

```record
trace = "ticket-walk/0"
subject = "task:restore-checkpoint"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Check a restored vault against an independently retained trusted position and identity, reject stale or divergent histories and demonstrate recovery with a current copy."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-02"
says = "Check a restored vault against an independently retained trusted position and identity, reject stale or divergent histories and demonstrate recovery with a current copy."
artifacts = [
  { path = "spikes/local-http-api/src/restore.rs" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Check a restored vault against an independently retained trusted position and identity, reject stale or divergent histories and demonstrate recovery with a current copy.
2. Run the local bridge tests and replay the failure cases. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-02. Check a restored vault against an independently retained trusted position and identity, reject stale or divergent histories and demonstrate recovery with a current copy.

## Verification

Run the local bridge tests and replay the failure cases. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

Awaiting evidence.
