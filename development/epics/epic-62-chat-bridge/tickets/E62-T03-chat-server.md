# E62-T03 · Chat server and model switcher API

## Summary

**Role** engineer. **Target** a Node.js HTTP server in `spikes/chat-bridge/node/` that serves the chat API, routes prompts to the selected provider, returns replies and records both prompt and reply through the Rust capture bridge. **Depends on** [E62-T02](E62-T02-playwright-providers.md).

## Tasks

1. Implement an HTTP server with `POST /api/chat` accepting `{session_id, model, prompt}` and returning `{reply, provider, record_ids, grades}`.
2. Implement `GET /api/providers` returning the list of available providers for the model switcher.
3. Wire the selected provider adapter to get a reply, then call the Rust capture bridge's `/record-turn` endpoint.
4. Keep a per-session conversation context so the bridge's turns link through `previous`.
5. Add `POST /api/session/end` to close a session.
6. Serve static files for the chat UI from `spikes/chat-bridge/public/`.
7. Write integration tests that use `MockProvider` and a mock capture bridge to verify the flow without network.

## Acceptance criteria

- [ ] RULE-62-03. A chat server exposes a model switcher and records both prompt and reply for each turn through the capture bridge.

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
subject = "task:server"
context = "epic-62"
goal = "A chat server with model switcher that routes prompts to providers and records prompt and reply through the capture bridge."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-62-03-chat-server"
says = "A chat server exposes a model switcher and records both prompt and reply for each turn through the capture bridge."
artifacts = [{ path = "spikes/chat-bridge/node/src/server.js" },
             { path = "spikes/chat-bridge/node/src/captureClient.js" },
             { path = "spikes/chat-bridge/node/test/server.test.js" }]
checks = [{ command = "cd spikes/chat-bridge/node && npm test", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
