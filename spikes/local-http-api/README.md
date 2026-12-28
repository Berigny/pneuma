# Pneumeral — local-http-api spike

A standalone local chat application (brand: **Pneumeral**) that sends prompts to online inference providers (both HTTP APIs and Playwright-driven web UIs), returns replies to a custom web UI, and records both prompt and reply in a Pneuma vault.

## Layout

- **Rust capture bridge** (`src/lib.rs`, `src/main.rs`): opens a throwaway vault outside the repository and exposes `/record-turn` and `/end-session` over HTTP. Writes `PromptSubmitted` and `ReplyStopped` events through `pneuma-capture`.
- **Providers** (`node/src/providers/`):
  - API: `OllamaProvider`, `OpenAiApiProvider`
  - Browser (Playwright): `DuckAiProvider`, `GoogleSearchAiProvider`
  - Offline: `MockProvider`
- **Chat server** (`node/src/server.js`): serves the UI and `/api/chat`, `/api/providers`, `/api/session/end`.
- **UI** in `public/` pairs prompts and replies in one conversation, newest first. Scroll down to widen the replies. Select the wordmark or **Write** to return to the composer. Smaller screens stack each pair. Reduced motion keeps the divider still.

## Offline preview

Run `node node/paired-preview.mjs` from this directory and open the printed loopback address. Or run `node node/paired-preview.mjs --export conversation.html` with a fresh destination outside the repository. The example includes six scripted turns. Its in-memory responses never contact a model or vault. Reload to restore the example.

Select an underlined phrase to inspect the excerpt it matches. The record count opens all the context supplied for that reply, including unmatched snippets. Shared wording is a navigation hint. It gives a statement no evidence or grade. The client sees only the excerpts the server supplies, up to 400 characters per record. The details also show the turn IDs and grade when a capture receipt exists.

Use the model button or Ctrl/Command + K for settings. Send with the arrow or Ctrl/Command + Enter. Enter alone adds a line. **New chat** starts a new session in the page. **End session** also calls the session endpoint. History lives in the page and resets on reload. These actions do not erase vault records.

## Running locally

1. Build and start the capture bridge (vault outside the repo):

   ```sh
   cargo run --locked --bin pneuma-local-http-api -- \
     --vault /tmp/pneumeral-vault --keys /tmp/pneumeral-keys
   ```

   Note the printed `http://127.0.0.1:<port>`.

2. Start the chat server:

   ```sh
   cd node
   npm install
   PNEUMA_BRIDGE_URL=http://127.0.0.1:<bridge-port> npm start
   ```

3. Open the printed chat URL.

## Tests

```sh
cargo test --locked
cd node && npm test
```

For the optional local layout test, set `PNEUMA_UI_BROWSER` to an installed browser channel such as `msedge` before running the Node tests. It runs the actual chat page against a scripted loopback server. The separate live provider tests remain off by default.
