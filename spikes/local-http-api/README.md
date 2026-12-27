# Pneumeral — local-http-api spike

A standalone local chat application (brand: **Pneumeral**) that sends prompts to online inference providers (both HTTP APIs and Playwright-driven web UIs), returns replies to a custom web UI, and records both prompt and reply in a Pneuma vault.

## Layout

- **Rust capture bridge** (`src/lib.rs`, `src/main.rs`): opens a throwaway vault outside the repository and exposes `/record-turn` and `/end-session` over HTTP. Writes `PromptSubmitted` and `ReplyStopped` events through `pneuma-capture`.
- **Providers** (`node/src/providers/`):
  - API: `OllamaProvider`, `OpenAiApiProvider`
  - Browser (Playwright): `DuckAiProvider`, `GoogleSearchAiProvider`
  - Offline: `MockProvider`
- **Chat server** (`node/src/server.js`): serves the UI and `/api/chat`, `/api/providers`, `/api/session/end`.
- **UI** (`public/`): Pneumeral three-column layout inspired by the zetl concept-map UI — left model switcher, main message stream, right ledger-records panel.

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
