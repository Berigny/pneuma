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

## Trial conversation recovery

The [recount and continuity trial](../blind-recall/recount-continuity.md) uses the bridge built with `trial-read` and the chat server started with `PNEUMA_TRIAL_VERIFIED_USE=1`. Set a fixed `PORT` and keep the same disposable vault, keys, browser profile and loopback origin. Use a single tab. The trial stores one random conversation label in browser storage. It recovers the next linked turn and recalls relevant evidence. It does not restore the page transcript. New chat and ending the session rotate the label. Use scripted data only.

## Cited answers trial

For a disposable, single-tab synthetic session, build from the repository root and then start the isolated loopback server. Supply an absolute path to the binary printed by the build.

```sh
cargo build --release --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
cd spikes/local-http-api
node node/cited-chat.mjs python3 /path/to/pneuma-local-http-api
```

Use only scripted examples on a trusted local machine. There is no sign-in. Open the printed URL and submit one line at a time, up to 240 characters. A final question mark asks a question. Other lines record statements.

1. My badge colour for Kite in Bay is Jade.
2. What is my badge colour for Kite in Bay?
3. My badge colour for Kite in Bay is Amber.
4. What is my badge colour for Kite in Bay?

Click the underlined value in the first answer to see its exact source. The last answer should say “Insufficient evidence.” End the session from the menu to discard the trial vault.

The default answers directly. To enable interpretation, append a trusted local runtime module and weights path to the start command. Only a supported question and its checked assertion go to the model. The scoped trial requires the exact quoted sentence for interpretation. Bare model output is withheld because a code can itself sound like a refusal. Direct delivery still returns the literal with its record link. See the [earlier comparison](../blind-recall/cited-answers.md) and [scoped trial](../blind-recall/scoped-objections.md).

For the quantity check, use a new session. Enter the four lines below individually.

1. My badge colour for Kite in Bay is Jade.
2. My mug capacity for Crane in Loft is seven litres.
3. What is my badge colour for Kite in Bay?
4. What is my mug capacity for Crane in Loft?

The first answer should cite “Jade” and the second should quote “seven litres” as written. A second incompatible capacity should block the capacity answer.

## Runtime checks

Keep the local bridge in a throwaway project. See [what the runtime tests establish](../../development/epics/epic-85-continuity-validation/findings/01-runtime-boundaries.md).

- The bridge imports a valid legacy profile once and keeps its subsequent signed history in the vault. A read refusal stops chat when the bridge supplies identity. Acknowledging recovery ends wizard display for that vault. Older vaults without a known display binding keep their key private.
- **Recall only** sends the query to the local server and its loopback bridge. It explains text matches. It issues no reservation, writes no turn and invokes no worker. An older bridge without `/search` reports an unavailable search.
- The registered path in `createServer` and `startServer` requires a host-supplied `ProviderRegistry` and matching vault identity. The registry takes trusted admission and baseline readers. Only the current request goes to a registered worker. The existing manual harness retains its earlier context behaviour. Neither path should receive personal data in this trial.

Run from the repository root. Build the bridge with `trial-read`, set `PNEUMA_VERIFIED_BRIDGE` to its absolute executable path and set `PNEUMA_UI_BROWSER` to an installed browser channel. Keep the external provider tests off.

~~~sh
cargo test --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
cargo build --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
npm ci --ignore-scripts --no-audit --no-fund --prefix spikes/local-http-api/node
node --test spikes/local-http-api/node/test/*.test.js
~~~

For the optional combined CI run select `selective_chat` and `early_selection` together on the same revision. The `vectors` job runs the browser and local bridge together. Inspect named Node results in its log and the Rust cases in `test-report-vectors`. Local runs do not close tickets.
