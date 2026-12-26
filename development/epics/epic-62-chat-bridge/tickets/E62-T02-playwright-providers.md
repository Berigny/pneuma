# E62-T02 · Playwright provider abstraction

## Summary

**Role** engineer. **Target** a Node.js provider abstraction in `spikes/chat-bridge/node/` with adapters for Duck.ai and Google Search AI driven by Playwright, plus a MockProvider for tests. **Depends on** [E62-T01](E62-T01-capture-bridge.md).

## Tasks

1. Create `spikes/chat-bridge/node/package.json` with `playwright` dependency and test scripts.
2. Define `InferenceProvider` interface: `{ id, label, kind, complete(sessionId, prompt) }`.
3. Implement `DuckAiProvider` that drives `https://duck.ai/chat` with Playwright: fill the prompt box, click Ask, wait for and extract the reply text.
4. Implement `GoogleSearchAiProvider` that drives Google Search (`https://www.google.com/search?q=...`) and extracts the AI Overview/AI Mode text when present.
5. Implement `MockProvider` returning scripted synthetic replies for tests.
6. Write unit tests that use `MockProvider` and a `file://` synthetic page with Playwright to test extraction logic without reaching the network.
7. Browser tests that hit real sites are optional and skipped by default.

## Acceptance criteria

- [ ] RULE-62-02. A Provider interface abstracts online inference backends; Playwright adapters drive Duck.ai and Google Search AI, and MockProvider passes deterministic tests without network. Prompts are rendered from canonical state using the plain-heading template with no XML/JSON markup.

## Verification

```sh
cd spikes/chat-bridge/node
npm test
```

Use [the ticket procedure](../../../INITIATION.md). Open the record before implementation. Pin only after a passing CI run.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:providers"
context = "epic-62"
goal = "A Playwright provider abstraction with adapters for Duck.ai and Google Search AI, plus a MockProvider for tests."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-62-02-providers"
says = "A Provider interface abstracts online inference backends; Playwright adapters drive Duck.ai and Google Search AI, and MockProvider passes deterministic tests without network."
artifacts = [{ path = "spikes/chat-bridge/node/package.json" },
             { path = "spikes/chat-bridge/node/package-lock.json" },
             { path = "spikes/chat-bridge/node/src/promptFormatter.js" },
             { path = "spikes/chat-bridge/node/src/provider.js" },
             { path = "spikes/chat-bridge/node/src/providers/duckAi.js" },
             { path = "spikes/chat-bridge/node/src/providers/googleSearchAi.js" },
             { path = "spikes/chat-bridge/node/src/providers/mock.js" },
             { path = "spikes/chat-bridge/node/test/providers.test.js" }]
checks = [{ command = "cd spikes/chat-bridge/node && npm test", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
