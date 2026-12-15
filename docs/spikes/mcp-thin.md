# Thin MCP spike

[E24-T05](../../development/epics/epic-24-mcp-server/tickets/E24-T05-thin-mcp-spike.md): a thin MCP server over the vault as it stands today, so the owner can try pneuma from the Claude desktop app before [Epic 24](../../development/epics/epic-24-mcp-server/README.md)'s server. The owner chose to run it early, alongside the foundation ([decisions, 2026-12-15](../decisions.md#2026-12-15)). It calls the workspace's library crates and adds no decision logic. Where it departs from the design, it says so below.

## Where it lives

| Path | What it holds |
|---|---|
| `spikes/mcp-thin/Cargo.toml`, `Cargo.lock` | The crate `pneuma-mcp-thin`, in its own workspace, with its own committed lock file. It depends on the workspace crates by path and on CER at the pinned commit. rmcp 3.12.1 with default features off and `server`, `macros` and `transport-io`; tokio 1.54.1 or later; schemars 1.2.3. `chrono` is not in its tree. |
| `spikes/mcp-thin/src/args.rs` | The command line. |
| `spikes/mcp-thin/src/log.rs` | The log: every event goes to standard error, never to standard output. |
| `spikes/mcp-thin/src/held.rs` | The vault, its fold and its exact index, and the four tools as library calls. |
| `spikes/mcp-thin/src/server.rs` | The MCP tools, and the thread that holds the vault. |
| `spikes/mcp-thin/tests/stdio.rs` | The tests: the binary driven over stdio with JSON-RPC, on throwaway folders and scripted text. |

No workspace crate depends on it, and the workspace's `Cargo.toml` and `Cargo.lock` do not name it. In CI its tests run in the `macos` job, and its graph is checked by the `deny` job ([CI contract](../contracts/ci.md), reading 50).

## What it serves

Stdio only, with no login and no port. Every result carries a short `why`, and `why_not` codes when it is refused, abstains or is not counted. Every code, count, seq, score and turn is a decimal string; no result holds a JSON number. A refusal is a tool result with `isError` set and its `why_not`, never a protocol error. The result's JSON is both its text content and its `structuredContent`.

| Tool | Input | Result |
|---|---|---|
| `capture_answer` | `session_id`, `text` | `{capture_id, turn, grade, score, place, codes, why, why_not}` |
| `recall` | `query`; optional `place`, `includes`, `cites` (a decimal string), `limit` (1 to 20, 20 when left out) | `{hits: [{record, why, codes}], inferred: [], abstain, notice, unknown, use, why, why_not}` |
| `get` | `record`, a record id | `{record, kind, grade, score, place, codes, parts: [{kind, form, text}], notice, use, why, why_not}` |
| `verify` | nothing | `{report, why, why_not}` |

**`capture_answer`** writes the text as the session's next turn through `pneuma-capture`, as a stop event followed at once by the session's end, so the capturer writes one batch. The server sees no prompt, no host chat id, no message id and no displayed copy, so the record keeps the grade the capturer gives a reply with no witness and no setting. That grade is the lowest, and recall skips it (design 6: "Without a hash, the record stays collapsed"). `why_not` always holds `session-unknown`, since the session id resolves to no logged setting (design 7, "Desktop chat"), and then each reason recall would skip the record. `turn` is the log's next seq, which is unique and numbered in log order. `codes` holds the record's codes by name as of the log's head. The result is `Already` when the capturer finds the batch written.

**`recall`** is thin recall's exact half (`pneuma-recall`), in the server's one scope, with its filters, its limits and its abstention. Each hit is a record id with its `why` and its codes; a hit is not a quote. `inferred` is always empty, since there is no similarity half. Its refusals are recall's: `limit-zero`, `limit-above-20`, `bad-cites` and `cites-above-16`. Each answered query writes its use fact.

**`get`** reads one record's redacted text from its blob, after the same hit check recall makes, with its grade, codes and place. `why_not` holds the reasons recall would skip it. It writes a use fact with call `get`, which the use schema allows. It refuses `bad-record-id` and `unknown-record`, `erased` for an erased record, and the hit check's codes (`unverified`, `object-altered`, `blob-missing`, `blob-altered`). The vault offers this read (`open_blob`, `verify_hit`), so `get` is served.

**`verify`** runs the thin verifier (`pneuma-verify`) over the vault as of its head. Its `report` is the verifier's canonical JSON, whose counts are strings. `why_not` holds each finding's code, and is absent when the vault passes.

**Input that breaks a tool's schema** (a missing `query`, a number where a string is due) is refused by the library as an invalid-params protocol error, before the tool runs. The server never sees that input, so it cannot answer with a tool result.

### Protocol revisions

rmcp 3.12.1 offers 2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25 and 2026-07-28, which is every revision in the range. The tests run in all five. Up to 2025-11-25 a client opens with `initialize`. 2026-07-28 has no handshake: each request carries the revision, client and capabilities in `_meta`, and the tests ask `server/discover` first.

## What it leaves out

| Left out | Where it comes |
|---|---|
| The capture card (MCP Apps), `card_shown` and the card's witness | [Epic 26](../../development/epics/epic-26-capture-paths/README.md) ([E26-T03](../../development/epics/epic-26-capture-paths/tickets/E26-T03-desktop-capture-cards.md)) |
| `/capture-mode`, and a logged setting for the chat | Epic 24 ([E24-T03](../../development/epics/epic-24-mcp-server/tickets/E24-T03-write-tools.md)) and Epic 26 |
| `place` | Epic 24 (E24-T03) |
| `flag_turn` | Epic 24 (E24-T03) |
| `record_note`, `record_decision` and `record_supersession` | Epic 24 (E24-T03) |
| The brief, `lineage`, `history`, `places` and `session` | Epic 24 ([E24-T02](../../development/epics/epic-24-mcp-server/tickets/E24-T02-read-tools.md)) |
| The similarity half (`inferred[]`) | [Epic 28](../../development/epics/epic-28-similarity-runtime/README.md) |
| The keychain | [E22-T03](../../development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md) |

## Departures from the design

- **The server writes the vault directly.** The design makes the app's ingester the vault's only writer, and the server a client of the app. That app does not exist yet ([E23-T01](../../development/epics/epic-23-app-and-ingester/tickets/E23-T01-app-binary.md)), so the spike holds the vault itself, as the synth runner does.
- **One process per vault folder.** CER's SQLite log takes an exclusive lease on `store/LOCK` while it is open, so a second server on the same folder is refused with `S_LOCKED` and exits 1. Nothing else may write the vault while the server runs. The lease goes when the server ends.
- **A file key store, not the keychain.** The vault's keys are in a file key store, as in the synth runner; the keychain is E22-T03's. The key store's folder is `--keys`, by default the vault folder's sibling `<name>.keys`. The vault refuses a key folder inside the vault folder (`under-backup`).
- **The store key** that signs the log's genesis is a random seed kept in the key folder as `store-key` (64 hex digits, readable by its owner alone). The vault's recovery public key is that of a secret drawn at the vault's creation and kept nowhere, since the screen that shows it once is [E25-T03](../../development/epics/epic-25-keys-and-signing/tickets/E25-T03-recovery-screens.md)'s: the vault writes its recovery copies ([E08-T06](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)), which open for no one. An all-zero key, which the spike gave before, is of small order and refused. Losing the key folder loses the vault.
- **No setting, no witness, no taint.** The server writes no capture setting, so every `capture_answer` record stays at the lowest grade, as the design says it must without a witness. No tool's result is marked as a taint source. The text is screened and redacted by the capturer as on every path.
- **One capturer per call.** The capturer borrows the vault, and recall and `get` write use facts to it between captures. So each `capture_answer` makes its own capturer, with fresh session and turn keys, and a turn links to no previous turn. Without a logged setting the design would not link them either.
- **One scope and one client.** Every record and query uses one fixed project scope key and the desktop chat client. Use facts carry a session key drawn once per process; `session_id` from the model is a hint, kept only as the capturer keys it.
- **No idle pass.** The server makes no checkpoint and no grade event. `verify` reports the unsigned tail.

## Build and run

From the repository root, with the pinned toolchain:

```sh
cargo build --release --locked --manifest-path spikes/mcp-thin/Cargo.toml
spikes/mcp-thin/target/release/pneuma-mcp-thin --vault "$HOME/pneuma-trial/vault"
```

`--vault DIR` is required. The server refuses to run without it, and refuses a vault or key folder inside the repository (`inside-repository`). A new vault is made only in a folder that is absent or holds nothing but what an earlier start that stopped part-way left; otherwise it refuses with `folder-not-empty`. `--keys DIR` names the key folder. `--log LEVEL` is one of `error`, `warn` (the default), `info`, `debug` and `trace`. The log goes to standard error only; at `debug` and `trace` the library quotes whole messages, so captured text reaches the log. Exit status: 0 when the client closes the channel, 1 when the vault is refused or the channel fails, 2 on a usage error.

Run the tests with:

```sh
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml
```

## Connect it to the Claude desktop app

This section is documentation only; set it up by hand. Build the release binary first, then add an entry under `mcpServers` in the desktop app's `claude_desktop_config.json` (on a Mac, `~/Library/Application Support/Claude/claude_desktop_config.json`). Use absolute paths, since the app does not start the server in the repository or expand `~`:

```json
{
  "mcpServers": {
    "pneuma": {
      "command": "/Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin",
      "args": ["--vault", "/Users/YOU/pneuma-trial/vault"]
    }
  }
}
```

Restart the app. The four tools appear under the server's name. Only one server may hold a vault folder at a time, so give each client its own vault folder, or close the other first; a second server on the same folder is refused.

The same server can be added to Claude Code from a terminal:

```sh
claude mcp add pneuma --scope user -- /Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin --vault /Users/YOU/pneuma-trial/vault
```

Ask the model to call `capture_answer` with each answer and a session id of its choosing that stays the same within one chat. `recall` will not return those records, since they keep the lowest grade; `get` reads them by id, and `verify` checks the whole vault.

## Data

The tests use synthetic data only: scripted text in throwaway temporary folders. A person's own trial writes their real chats into a vault folder on their own machine, outside the repository, and that folder and its key folder are never committed. The server refuses both inside the repository.
