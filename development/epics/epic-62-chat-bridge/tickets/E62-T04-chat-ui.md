# E62-T04 · Custom chat UI

## Summary

**Role** engineer. **Target** a standalone web chat UI in `spikes/chat-bridge/public/` with a prompt box, message history and model switcher, adapted from the layout patterns of `dss-codebase/apps/chat-surface`. **Depends on** [E62-T03](E62-T03-chat-server.md).

## Tasks

1. Build `index.html`, `app.js` and `styles.css` in `spikes/chat-bridge/public/` with a clean message list, prompt input and provider selector dropdown.
2. On send, POST to `/api/chat` with `{session_id, model, prompt}` and display both the user's prompt and the returned reply in the message list.
3. Fetch `/api/providers` on load to populate the model switcher and show the active provider.
4. Show provider status and record-grade metadata from the server response.
5. Keep all client-side text escaped to avoid reflected XSS.
6. Add a simple smoke test that the static files are served and the JS handles `/api/chat` responses in a headless DOM test.

## Acceptance criteria

- [ ] RULE-62-04. A custom chat UI lets the person type a prompt, choose a provider and see the reply in the same view.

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
subject = "task:ui"
context = "epic-62"
goal = "A custom chat UI with prompt input, message history and a model switcher that displays replies from the chat server."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-62-04-chat-ui"
says = "A custom chat UI lets the person type a prompt, choose a provider and see the reply in the same view."
artifacts = [{ path = "spikes/chat-bridge/public/index.html" },
             { path = "spikes/chat-bridge/public/app.js" },
             { path = "spikes/chat-bridge/public/styles.css" },
             { path = "spikes/chat-bridge/node/package.json" },
             { path = "spikes/chat-bridge/node/package-lock.json" },
             { path = "spikes/chat-bridge/node/test/ui.test.js" }]
checks = [{ command = "cd spikes/chat-bridge/node && npm test", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
