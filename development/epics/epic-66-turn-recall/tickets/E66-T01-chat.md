# E66-T01 · Measure prior context in a scripted chat

## Record

```record
trace = "ticket-walk/0"
subject = "task:chat"
context = "epic-66"
goal = "Owner request for a synthetic chat with selected prior context. Measure prior context in a scripted chat."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-66-01"
says = "Compare normal recall with verification once per source per immutable read. Require equal decisions and citations. Count vault checks and measure complete chat turns, separating API time. Exercise missing and conflicting evidence."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/src/harness/chat.rs" },
  { path = "spikes/assistant-eval/src/bin/turn-recall.rs" },
  { path = "spikes/turn-chat/trial.mjs" },
  { path = "spikes/turn-chat/trial.test.mjs" },
  { path = "spikes/turn-chat/viewer.mjs" },
  { path = "spikes/turn-chat/app.js" },
  { path = "spikes/turn-chat/style.css" },
  { path = "spikes/turn-chat/README.md" },
  { path = ".github/workflows/turn-chat.yml" },
  { path = "development/epics/epic-66-turn-recall/findings/01-chat.md" }
]
checks = [
  { command = "node --test spikes/turn-chat/trial.test.mjs", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-66.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Run offline with a throwaway vault. Test the manual provider path with a bounded script only. Keep keys away from the browser, the ledger and logs. Distinguish retrieval, message delivery, provider answers and capture.

## Acceptance criteria

- [ ] RULE-66-01. Compare normal recall with verification once per source per immutable read. Require equal decisions and citations. Count vault checks and measure complete chat turns, separating API time. Exercise missing and conflicting evidence.

## Verification

```sh
hence query explain ready-chat development/epics/epic-66-turn-recall/epic-66-turn-recall.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat
```

## Result

The [chat comparison](../findings/01-chat.md) reduced retrieval checks from 27 to 20. The four-topic turn improved more consistently than a complete chat. The provider run is a separate observation.
