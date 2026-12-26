# Web-inference adapter spike

[E61-T01](../../development/epics/epic-61-web-llm-adapter/tickets/E61-T01-adapter-spike.md) supplies a mock-backed inference adapter. [E61-T02](../../development/epics/epic-61-web-llm-adapter/tickets/E61-T02-browser-provider.md) adds an opt-in browser provider for one bundled synthetic page. The spike has its own Cargo workspace and lock file. Its one route is `POST /v1/chat/completions`. The binary binds to `127.0.0.1` and uses an OS-assigned port by default.

## Run and verify

From `spikes/web-inference-adapter`:

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt -- --check
cargo run --locked -- --fixture tests/fixtures/responses.json
```

Use `--port` or `PORT` to select a loopback port. The binary reads a synthetic fixture from `--fixture` and an optional check configuration from `--checks`. Use only scripted synthetic inputs. Default tests call the router in-process through Tower. Once Cargo has fetched dependencies, the tests and Clippy can run with `--offline`.

## Synthetic browser provider

Default tests use a scripted driver and need only the locked Rust dependencies. To exercise the real driver, use Node 20 or later and the Chromium revision listed in the locked `playwright-core` package's `browsers.json`. Chromium must already be installed in Playwright's local cache. The driver uses that executable on Windows or Linux. Windows uses Windows PowerShell without a profile to create a Job Object. Linux uses a dedicated process group supervised by `/bin/sh`. The browser tests never install a browser.

```sh
npm ci --ignore-scripts --no-audit --no-fund
cargo test --locked --offline -- --ignored --nocapture --test-threads=1
cargo run --locked --offline -- --synthetic-browser
cargo run --locked --offline --example browser_demo -- --show
```

The browser-backed endpoint accepts model `synthetic` and exactly one `user` message. The supported fixture selectors are `hello`, `retry`, `banned` and `stall`. To exercise the retry with the server, use `--checks` and configure `"banned_terms": ["forbidden"]`. Attempt one in the `retry` scenario then fails the check and attempt two supplies the accepted reply. The explicit `--show` demo uses the same route in process and shows Chromium for one synthetic turn.

Each attempt opens a fresh context in a temporary Chromium instance with the sandbox enabled. Playwright controls the browser over a pipe. Its context is offline, service workers are blocked, and the bundled page restricts network access and has no external resources. The page reveals scripted chunks asynchronously. The driver reads the reply's text only after `#last-reply[data-state="done"]` appears. The browser closes before the driver returns a capture. Closing the worker's input pipe signals cancellation. The supervisor can stop the browser and worker together if Node stalls. Rust removes the attempt's private directory after disposal. The forced-timeout test stalls Node after Chromium starts and checks that the browser process and profile are gone. The visible demo passes through X11 and Wayland display settings on Linux. The opt-in tests cover the fixed fixture.

## Protocol shape and metadata

Send a nonempty model label, one or more messages with string content, and optionally `"stream": false`. The supported roles are `system`, `user` and `assistant`, matched exactly. An empty or unsupported role returns HTTP 422 with `invalid-request` before inference.

```json
{
  "model": "mock-model",
  "messages": [{"role": "user", "content": "hello"}],
  "stream": false
}
```

A successful response contains the chat completion ID, creation time in Unix seconds, model label, and one assistant choice with `finish_reason: "stop"`. The response ID uses a process-wide sequence with the process ID and timestamp. The top-level model uses the provider's report when available and otherwise uses the requested model.

The `pneuma_meta` extension records:

| Field | Meaning |
| --- | --- |
| `provider`, `provider_kind`, `thread_mode` | Adapter backend identity and the mode it reports. |
| `model_requested`, `model_reported`, `capture_method` | Accepted capture provenance. The provider's model label and method appear when reported by the provider. |
| `attempt`, `strategy` | The terminal attempt number. Strategy is `not-attempted` for zero calls, `single` for one call or `retry` for multiple calls. |
| `deterministic_checks` | The checks that ran on the terminal attempt. Each has a `pass` boolean and stable `why_not` codes on failure. |
| `raw_response_hash`, `cleaned_response_hash` | SHA-256 of the accepted capture's raw UTF-8 bytes and returned text's UTF-8 bytes respectively. Each is `sha256:` followed by 64 lowercase hex digits. |
| `latency_ms` | Elapsed whole milliseconds after request extraction, including provider calls, checks and waits. |
| `browser` | For an accepted browser capture, `engine`, the executable's reported `version`, and whether it ran `headless`. The capture method is `dom-poll`. |

Responses to the POST handler carry metadata on success or refusal. Invalid requests and unsupported options such as streaming and non-null sampling or token limits are refused before the provider runs. Axum determines the status for malformed JSON, unsupported content types and oversized bodies. Provider and check refusals use HTTP 503, an empty `choices` array and a structured `error` with `why` and `why_not`. A refusal contains adapter codes and the checks from the terminal attempt. Capture metadata and hashes appear only for accepted text.

## Deterministic checks and retries

The adapter trims the capture's edges. A known error prefix yields empty text, and the first line beginning with a known UI marker ends the text. Interior bytes are preserved, including whitespace inside JSON strings. The marker list is a heuristic for the synthetic provider interface.

Every capture must be nonempty after cleaning. Optional check configuration adds case-insensitive substring checks for required terms, banned terms and abstention phrases, and a whitespace-delimited word cap. The configured abstention phrases trigger a refusal if they occur. The configuration fields are `required_terms`, `banned_terms`, `abstention_phrases`, `word_cap`, `require_valid_json` and `schema`.

`require_valid_json` enables the `json_syntax` check. Setting `schema` also checks syntax, then reports `schema_valid` if validation ran. In schema mode, repeated object member names at any depth fail `schema_valid` with `duplicate-json-member`. Names are compared after decoding JSON escapes. A successful check preserves the cleaned text and its bytes. The supported JSON Schema subset covers `type` with `object`, `array`, `string`, `number`, `boolean` or `null`. Object schemas support `properties`, `required` and boolean `additionalProperties` with a default of true. Array schemas require an `items` schema. Properties and items can use the same subset. The configuration reader rejects other keywords and types, including references and schema composition.

For example, a check file can require a label:

```json
{
  "schema": {
    "type": "object",
    "properties": {"label": {"type": "string"}},
    "required": ["label"],
    "additionalProperties": false
  }
}
```

The first capture that passes every applied check is returned. A failed check, transient error or provider timeout can trigger another attempt. A refusal from the provider stops immediately. The binary allows three attempts, with a 10-second timeout per provider call and delays of 500 ms and 1 s between calls. Tokio enforces these deadlines for cooperative async providers. The provider receives the attempt number within the current request and must handle cancellation when a timed-out call is dropped. The mock keeps only its synthetic fixtures in memory and uses the supplied attempt number to decide when to succeed.

## Boundary with Pneuma

The adapter returns text and reports how it obtained and checked that text. The caller owns any subsequent evidence decision. The spike runs independently of Pneuma's capture and store, and a failure exposes only the adapter's stable reason codes. The browser driver receives only a fixture selector and attempt number. It uses no saved browser data or accounts.
