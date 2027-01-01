# E87-T01 · Verified session replay

## Record

```record
trace = "ticket-walk/0"
subject = "task:session-snapshot"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Read only the requested numbered turns from the current vault with their prompt sources, reject incomplete or unsafe history and resume numbering across restarts."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-01"
says = "Read only the requested numbered turns from the current vault with their prompt sources, reject incomplete or unsafe history and resume numbering across restarts."
artifacts = [
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/session_read.rs" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --locked --offline --features trial-read", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Read only the requested numbered turns from the current vault with their prompt sources, reject incomplete or unsafe history and resume numbering across restarts.
2. Run the local bridge tests and replay the failure cases. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-01. Read only the requested numbered turns from the current vault with their prompt sources, reject incomplete or unsafe history and resume numbering across restarts.

## Verification

Run the local bridge tests and replay the failure cases. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

Six session tests checked cold replay, stale writes, gaps, duplicate replies, taint, withdrawal and loss of the corrected source through actual erasure. An unsafe session is withheld in full. Numbered history is bounded to 2,047 recorded pairs. Replaying a full prefix at each command is a correctness trial without a long-history latency claim.

Local checks only. The record remains unpinned pending CI.

### Default bridge integration

The ordinary application now has its own versioned replay alongside the controlled trial. It checks linked multiline pairs, refuses stale appends and restores recent history after a cold start. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.
