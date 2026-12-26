# Web-inference adapter spike

[E61-T01](../../development/epics/epic-61-web-llm-adapter/tickets/E61-T01-adapter-spike.md) supplies a mock-backed inference adapter. The spike has its own Cargo workspace and lock file. Its one route is `POST /v1/chat/completions`. The binary binds to `127.0.0.1` and uses an OS-assigned port by default.

## Run and verify

From `spikes/web-inference-adapter`:

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt -- --check
cargo run --locked -- --fixture tests/fixtures/responses.json
```

Use `--port` or `PORT` to select a loopback port. The binary reads a synthetic fixture from `--fixture` and an optional check configuration from `--checks`. Use only scripted synthetic inputs. Default tests call the router in-process through Tower. Once Cargo has fetched dependencies, the tests and Clippy can run with `--offline`.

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

The adapter returns text and reports how it obtained and checked that text. The caller owns any subsequent evidence decision. The spike runs independently of Pneuma's capture and store, and a failure exposes only the adapter's stable reason codes. Browser capture is the subject of [E61-T02](../../development/epics/epic-61-web-llm-adapter/tickets/E61-T02-browser-provider.md).
