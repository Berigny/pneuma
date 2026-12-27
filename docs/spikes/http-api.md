# Local HTTP API spike

`spikes/http-api` serves the [thin MCP server](mcp-thin.md)'s vault calls over HTTP on `127.0.0.1`, so that a program on the same computer can use a vault without an MCP client. The owner asked for it on 2026-12-27 ([decisions](../decisions.md#2026-12-27)). It adds no decision logic. Use scripted or trial text only, as everywhere in the trial.

## Run

From the repository root:

```sh
cargo run --release --manifest-path spikes/http-api/Cargo.toml -- --vault ~/pneuma-api --token-file ~/pneuma-api.secret
```

It listens on port 8787 (`--port` names another, 0 any free one). `--keys`, `--client`, `--shared` and `--log` are the thin server's. A new secret is drawn at each start, written to `--token-file` or, without one, to standard error.

```sh
auth="Authorization: Bearer $(cat ~/pneuma-api.secret)"
curl -s -H "$auth" http://127.0.0.1:8787/v1/verify
curl -s -H "$auth" -H 'Content-Type: application/json' \
  -d '{"session_id":"t1","text":"The survey lists four moorings."}' \
  http://127.0.0.1:8787/v1/captures
```

## Routes

| Route | Body | The thin server's call |
|---|---|---|
| `GET /v1/health` | | none |
| `POST /v1/captures` | `session_id`, `text` | `capture_answer` |
| `POST /v1/recall` | `query`, `place?`, `includes?`, `cites?`, `limit?` | `recall` |
| `GET /v1/records/{id}` | | `get` |
| `GET /v1/records/{id}/why` | | `why` |
| `POST /v1/records/{id}/handover` | `expected_pin?` | `handover` |
| `POST /v1/reconcile` | `left`, `right` | `reconcile` |
| `GET /v1/verify` | | `verify` |

A refusal keeps the thin server's `why` and `why_not`, with status 422, or 409 when another process holds the vault. An abstention is an answer, with status 200.

## What recall returns

A record written by `POST /v1/captures` has no witness and no setting, so it keeps the lowest grade and recall skips it, as for `capture_answer` ([mcp-thin.md](mcp-thin.md), Departures from the design). `get` reads it by id. Recall returns records captured by hooks: run with `--client claude-code` on a vault the hooks write, with `--shared`. There is no route for hook events or for a card's rendered hash, so no HTTP caller can witness its own text.

## Who may call

- The server binds `127.0.0.1` and has no option to bind anything else. It opens no outgoing connection.
- Every request, health included, needs the launch's secret as a bearer token.
- `Host` must be `127.0.0.1:<port>` or `localhost:<port>`, and a request with an `Origin` header is refused, so a web page cannot call it ([auth.md](../auth.md), section 2).
- A request is at most 16 KiB of head and 1 MiB of body, by `Content-Length` only, within 5 s. At most 16 connections are served at once.
- The connection is plain HTTP. Another process running as the same person can read the vault's files and the secret file; the secret does not guard against that.

## Departures and limits

- The design has no listener in the first build (section 1); this spike is the owner's exception, for a trial.
- No HTTP library is used, since `deny.toml` bans `hyper`.
- Without `--shared` the server holds the vault while it runs, so no MCP chat can open it.
- CI does not build or test it: run `cargo test --manifest-path spikes/http-api/Cargo.toml`.
- Accounts, TLS and use from another computer are not here; they wait for [auth.md](../auth.md).
- It takes no code from DSS.
