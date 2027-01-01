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
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/restore.rs" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --locked --offline --features trial-read", by = "local" }
]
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

Three recovery tests used independent directories and recovered keys. Checked startup served the verified copy and recovered the original commitment, source id and next ordinal. Older, newer, equal-length divergent, truncated and wrong-vault copies failed against the retained position. The witness must be trusted independently. No network transfer or real second device was tested.

Local checks only. The record remains unpinned pending CI.

### Default bridge integration

The exact-position restore check now runs in the default build. The sealed chat fixture checks the retained witness before serving a declaration and rejects the outdated witness after erasure. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.
