# E93-T02 · Subject and recursive constraint checks

## Record

```record
trace = "ticket-walk/0"
subject = "task:subject-passes"
context = "epic-93"
goal = "Use checked subject identity and native placement to trace constraint and adaptation through the hierarchy. Missing or defeated parents grant no support."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-93-02"
says = "Use checked subject identity and native placement to trace constraint and adaptation through the hierarchy. Missing or defeated parents grant no support."
artifacts = [
  { path = "spikes/local-http-api/node/src/subjectFocus.js" },
  { path = "spikes/local-http-api/node/test/subjectFocus.test.js" },
  { path = "spikes/local-http-api/node/src/chatSession.js" },
  { path = "spikes/local-http-api/node/test/chatSession.test.js" },
  { path = "spikes/local-http-api/src/foundation/probes.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "development/epics/epic-93-shared-retrieval/epic-93.contract.yaml" },
  { path = "development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md" }
]
checks = [
  { command = "cargo test --release --locked --offline --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. Origin in the [owner decision](../../../../docs/decisions.md#foundation-first). See the [scope and controls](../findings/SYNTHESIS.md).

## Tasks

Use checked subject identity and native placement to trace constraint and adaptation through the hierarchy. Missing or defeated parents grant no support. Preserve the E92 comparison, the sealed data boundary and current release rules.

## Acceptance criteria

- [ ] RULE-93-02. Use checked subject identity and native placement to trace constraint and adaptation through the hierarchy. Missing or defeated parents grant no support.

## Verification

Check the named object and its holder independently. Repeat with an explicit chain, a conflicting literal, a closed parent and an unnamed pronoun. Confirm exact source order and no alternate release on refusal.

Exercise the normal case and withdrawal, missing authority or stale evidence. Keep the demonstration separate from passing CI evidence at the reviewed revision.

## Result

Awaiting independent evidence.
