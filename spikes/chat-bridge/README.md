# pneuma-chat-bridge

A standalone online-inference chat bridge (Epic 62). Prompts go to online inference providers through Playwright in the background; replies return to a custom chat UI and both prompt and reply are written to a throwaway Pneuma vault.

The bridge never writes inside the repository and never commits vault data.

## Parts

- **Rust capture bridge** (`src/lib.rs`, `src/main.rs`): opens or creates a throwaway vault outside the repository, exposes `POST /record-turn` and `POST /end-session` over HTTP, and writes prompt/reply pairs through `pneuma-capture` as `PromptSubmitted` and `ReplyStopped` events for `client: Other`. Each turn is closed immediately by a `Tick` so prompt and reply are committed to the log.
- **Node/Playwright providers** (`node/` — E62-T02): provider abstraction with adapters for Duck.ai, Google Search AI and a mock provider.
- **Chat server** (`node/src/server.js` — E62-T03): routes prompts to providers, calls the capture bridge and serves the chat UI.
- **Chat UI** (`public/` — E62-T04): prompt box, message history and model switcher.

## Running the capture bridge

```sh
cd spikes/chat-bridge
cargo run --locked -- --vault /tmp/pneuma-chat-vault --keys /tmp/pneuma-chat-keys
```

The server prints its bound address to stderr. Both paths must be outside the repository.

## Tests

```sh
cd spikes/chat-bridge
cargo test --locked
```
