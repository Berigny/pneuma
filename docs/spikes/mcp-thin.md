# Thin MCP spike

[E24-T05](../../development/epics/epic-24-mcp-server/tickets/E24-T05-thin-mcp-spike.md): a thin MCP server over the vault as it stands today, so the owner can try pneuma from the Claude desktop app before [Epic 24](../../development/epics/epic-24-mcp-server/README.md)'s server. The owner chose to run it early, alongside the foundation ([decisions, 2026-12-15](../decisions.md#2026-12-15)). [E24-T06](../../development/epics/epic-24-mcp-server/tickets/E24-T06-code-tab-hooks.md) adds hook capture for the Claude Code tab, so a person's Code tab turns are captured and come back from `recall` ([decisions, 2026-12-16](../decisions.md#2026-12-16); [Hooks for the Code tab](#hooks-for-the-code-tab)). It calls the workspace's library crates and adds no decision logic. Where it departs from the design, it says so below.

## One-command setup

[E24-T08](../../development/epics/epic-24-mcp-server/tickets/E24-T08-trial-setup.md). `spikes/mcp-thin/setup.py` builds the trial, connects it to one project and removes it again, on a Mac or on Windows. Use a throwaway project, and chat with scripted or trial text only. It needs Python 3.9 or later and [Rust](https://rustup.rs), and on Windows the Visual Studio C++ build tools. Run it from the repository root.

For Claude Code on a Mac:

```sh
python3 spikes/mcp-thin/setup.py install ~/pneuma-demo
```

For Codex on Windows, in PowerShell:

```powershell
python spikes/mcp-thin/setup.py install $HOME\pneuma-demo --client codex
```

Either client works on either system: `--client` is `claude-code`, the default, or `codex`. Claude Code on Windows has not been tried in a live chat. The command prints what to do next in the client, which asks for its own approvals: Claude Code for the project's server, Codex for the folder, the three hooks and each tool. The setup never answers those for the person.

| Step | What it does |
|---|---|
| Build | The locked release, copied under its hash into a private folder, with the notice and licence |
| Check | A scripted chat captured through the hook command and recalled in a second session, in a throwaway vault. If it fails, the project is not touched |
| Connect | Three hooks and one server added to the project's own settings: `.claude/settings.local.json` and `.mcp.json`, or `.codex/hooks.json` and `.codex/config.toml` |

The private folder is `~/Library/Application Support/Pneuma/ProjectTrial` on a Mac and `%LOCALAPPDATA%\Pneuma\ProjectTrial` on Windows, open to the person alone. `--home DIR`, before the command, names another. Each project and client has a vault of its own there, so one never reads another's records unless both use [one shared memory](#one-shared-memory). Installing again updates the build and keeps the records.

```sh
python3 spikes/mcp-thin/setup.py status
python3 spikes/mcp-thin/setup.py uninstall ~/pneuma-demo
python3 spikes/mcp-thin/setup.py uninstall ~/pneuma-demo --erase-records
```

Uninstalling takes out only the entries this setup wrote and keeps the records. `--erase-records` asks first, then removes the project's records and keys. It refuses while a chat holds them. A backup of the computer may still hold copies.

- **What is refused.** A project inside a checkout of this repository, or one that holds the home folder. Settings that are not valid JSON, or that already name another `pneuma` server or a trial's hooks set up by hand. Nothing is changed when it refuses.
- **What changes in the files.** JSON settings are written again with the same values, so their spacing may differ. `config.toml` gets one marked block and is otherwise unchanged, byte for byte.
- **One chat at a time.** The server holds the vault while a chat is open ([Departures from the design](#departures-from-the-design)). Close one chat before you start the next, or install with `--shared` ([One shared memory](#one-shared-memory)).
- **Codex.** Its hooks give `session_id`, `turn_id`, the reply and the transcript's path, and the transcript has the form the [Windows desktop trial](#windows-desktop-trial)'s adapter reads. Seen on 2026-12-23 with Codex CLI 0.146.0 on a Mac, on scripted text: a chat was captured by its hooks and recalled from a second one. Codex runs a hook only once the person has approved it, and asks again when its command changes, as it does after an install with a new build. The earlier plugin's server has the same name, so remove the plugin first.

## One shared memory

[E24-T09](../../development/epics/epic-24-mcp-server/tickets/E24-T09-shared-memory.md). Two options of the setup command, both off unless given. Scripted or trial text only, as everywhere in this trial.

**Open chats on one computer.** Every project and client installed with `--shared` uses one memory, and its chats may stay open together:

```sh
python3 spikes/mcp-thin/setup.py install ~/pneuma-demo --shared
python3 spikes/mcp-thin/setup.py install ~/pneuma-demo --client codex --shared
```

`--memory NAME` keeps a second one apart. A project's earlier records stay in its own folder and are not moved.

**Several devices.** `--git URL` shares that memory through a git repository, and implies `--shared`. Use a new private repository of your own that git can already push to. On the first device:

```sh
python3 spikes/mcp-thin/setup.py install ~/pneuma-demo --git URL
```

It prints a code. Give that code on the other device, for example on Windows with Codex:

```powershell
python spikes/mcp-thin/setup.py install $HOME\pneuma-demo --client codex --git URL --join CODE
```

That prints a code of the new device's own. Read it there, and approve it on the first device:

```sh
python3 spikes/mcp-thin/setup.py approve CODE
```

The codes are not secret, but take each from the device's own screen, not from a message: the code is what shows you which device you let in. `setup.py devices` lists the devices, and `setup.py remove CODE`, on the first device, puts one out.

A reply is sent when it is done. A device receives twice a minute while a chat is open there, and at once with `setup.py sync`. `setup.py status` and the `sync` field of each result say whether the last sync finished.

### How it works

- **Taking turns.** With `--shared` the server opens the vault for one call and closes it before it answers. A call that finds the vault taken waits up to 20 seconds. A call costs the opening of the vault each time, which grows with the records.
- **Open chats stay in the spool.** The next call may come to another server, which knows nothing of a turn left open. So a chat's entries stay in the spool, in plain text, until the chat ends or has been silent for 12 hours, and each call feeds them from the chat's first. The vault finds earlier receipts by the [delivery keys](#delivery-keys) the hook chose for each entry.
- **A finished reply is written at once,** so another chat can recall it. In the unshared trial it waits for the next prompt or the end of the chat. The cost: a reply written before the next prompt never counts that prompt as evidence, so it can score lower and leave recall sooner than the same reply in an unshared memory.
- **Both clients.** Recall searches each client's records in turn, the asking client's first, and takes a hit from each in turn, since the rules rank one client's records only. Each hit names its `client`. One use is written, as the asking client's. `handover` stays within one client.
- **What git carries.** Hook entries, never the vault. Each is signed by its device (Ed25519), then sealed with XChaCha20-Poly1305 under the memory's key, with its device and name bound into both, and written once into its device's folder on the branch `pneuma-memory`. No file changes after it is written, so nothing conflicts. Each device writes the others' entries into its own vault.
- **Who wrote it.** The person has one random id, `human:…`, and each client on each device its own, `agent:…`. A prompt's author is the person, and a reply's is the client's id, on the person's behalf. The setup makes the ids, and an entry that names any other author than its signer's is not taken. Each recalled reply says so in `by`, with its device's code. That is kept beside the vault: the record itself still names only the app.
- **Which devices are in.** Each device makes its own signing and sealing keys, which never leave it, and its name and code are a hash of the public ones. The first device alone signs the list of devices, and hands each the memory's key sealed to that device. A new device checks the first one's code before it asks to join, so nobody else who can write the repository can start a list for it.
- **Removing a device.** The new list names each entry of its that stays, by hash, and the others change to a new key. It keeps what it had already received.
- **Who runs git.** Only the setup's sharing commands and `sync`, which never open the vault. The hook and the server start `sync` as a process of its own. The commits carry the name `pneuma trial`, not the person's.

### Limits

- **What the repository shows.** When each entry was written, its size, how many devices there are and which wrote it. The host also knows the account that pushed.
- **Erasing does not reach the others.** `--erase-records` erases one device. The other devices keep their records, and the repository keeps its sealed entries in its history, readable to any device that was in when they were written. The product's answer is [Epic 53](../../development/epics/epic-53-durable-across-years/README.md)'s.
- **What a signature shows.** Which installed client on which device sent an entry. Not which model wrote it, and nothing if someone else controls that device.
- **Only the first device approves and removes.** If it is lost, the others go on, but nobody can be let in or put out: share again through a new repository.
- **A removal has to arrive.** A device takes a removed one's entries until it has read the new list. Whoever controls the repository can hold that list back, though not forge one.
- **Before it is let in,** a device sends nothing, and what is said there until then is not sent later.
- **From now on.** Only entries written after sharing starts are sent, though a new device receives everything sent so far.
- **Import time.** A record from another device takes the time it was received there, so decay and order may differ a little between devices.
- **Use facts are not shared.** Each device counts its own recalls, so a record's grade can differ between devices.
- **This repository is refused** as the place to share.

## Windows desktop trial

[E24-T07](../../development/epics/epic-24-mcp-server/tickets/E24-T07-desktop-memory.md) uses one synthetic project, one local vault and one active writer. The trial has no real conversation hooks. Keep real transcripts, keys and projects out of it.

On Windows with Node, the pinned Rust toolchain, MSVC, Python and the Codex CLI, run from the repository root in PowerShell.

```powershell
./spikes/mcp-thin/install.ps1 -InstallPlugin
python -B spikes/mcp-thin/desktop_trial.py --codex <path-to-native-codex.exe>
```

The installer builds the locked release, restricts the trial directory to the current user, and copies the binary, notice and licence into `%LOCALAPPDATA%\Pneuma\DesktopTrial`. The launcher reads `active.sha256` to select the installed build. A running process retains its previous build until restart. The optional switch registers the local marketplace and installs `pneuma@pneuma-local` in the current profile. Restart the desktop app and open a new local thread to refresh discovery. Use `codex plugin remove pneuma@pneuma-local` to uninstall the plugin. That leaves trial records and keys intact.

The exercise installs the same plugin into a temporary profile. Two independent app-server processes use ephemeral threads with no model turns. The first ingests scripted hook events and saves a conflicting manual answer. The first also pins the witnessed record after its final write. The second checks the pin before any reads that log use, recalls the witnessed answer, retrieves its bytes, checks the rule explanation, compares the two records and verifies the vault. The exercise prints the query and both ids. It leaves those synthetic records in the installed trial vault. Try asking the new thread to recall the lighthouse inspection, explain its grade and cite the record. The skills are `recall`, `remember`, `investigate`, `reconcile` and `handover`.

### Delivery keys

The `codex-cli` adapter gets a session id and, when available, a stable `turn_id`. It marks new prompt and stop entries with `delivery = "turn"` when it has both. A retry can then come from another hook process and have another spool filename. Capture uses the client's session and turn for the prompt and adds the path and a keyed hash of the exact reply bytes for the stop. A second turn with identical text and a different answer to the same turn each keep their own record. The transcript must still match to witness the answer. [Capture contract §4.3](../contracts/capture.md#43-keys-and-draws)

**One prompt for a turn.** The capturer keeps one prompt for a turn and takes any other under the same turn id as a second delivery, which writes nothing ([capture contract §4.1](../contracts/capture.md#41-open-turns)). So when a prompt's text differs from the session's latest prompt under the same client turn id, the drain moves that entry aside as `second-prompt-in-turn` and counts it in `spool`, where it would otherwise leave no record and no code. The same text again is a retry and passes. The entry stays in the spool's `rejected` folder in plain text and is in no record. The check sees only the prompts one server has drained since it started, or in a shared memory the chat's waiting entries, so a different prompt that arrives after a restart is still taken as a second delivery. Whether a host sends two prompts under one turn id is unmeasured. [E24-T10](../../development/epics/epic-24-mcp-server/tickets/E24-T10-second-prompt.md)

Earlier entries, entries with no client turn id and the Code tab use the spool filename as their event id. Replaying a waiting entry keeps its original delivery key. A new hook call cannot identify a delivery previously recorded only by filename. Finish open chats and update every project, client and sync device connected to a shared memory before resuming capture. An older reader ignores the delivery marker, so mixed builds can write a duplicate. [Scripted retry and later live trial](../../development/epics/epic-58-memory-checks/findings/01-capture.md)

### What this demonstrates

- The local plugin uses `--client codex-cli`. Discovery takes no writer lease. The first tool call opens the vault, serialising first-time key creation with a sibling lock. Close an active writer before starting another. The Windows sync path opens writable handles, including directory handles, and propagates flush failures. These checks cover normal reopen and simulated faults. Power-loss qualification remains separate.
- For this client only, `hook --client codex-cli --vault DIR` accepts scripted `UserPromptSubmit`, `Stop` and `SessionEnd` inputs on stdin and queues them in `<vault>.spool.codex`. The adapter assumes automated input. It checks the session header, turn id and exact final assistant output in a bounded JSONL transcript against the separate Stop message. Missing, mismatched or stale copies give no witness. A turn must close through the capture library before restart. Pending in-memory turns have no restart guarantee. Live host event shapes, automatic capture and the ordinary ChatGPT chat surface still need independent tests.
- `why` and `reconcile` check the same client, scope, withdrawal, erasure and integrity limits as direct retrieval. They run the shipped eligibility rules with no asserted search match and report counted facts, sequences, grades, rule hashes and overturn conditions. They never return a quote or change a grade. A sole eligible record may be selected for recall. Both eligible or neither eligible yields an abstention. Correctness, owner approval and supersession require independent evidence.
- The vault uses file keys beside `trial-v1` and one fixed project scope. The trial does not provide a production key store, concurrent multi-agent use or access to other projects. Do not connect real data.

## Where it lives

| Path | What it holds |
|---|---|
| `spikes/mcp-thin/Cargo.toml`, `Cargo.lock` | The crate `pneuma-mcp-thin`, in its own workspace, with its own committed lock file. It depends on the workspace crates by path, the evidence store's among them; it reads no other repository. rmcp 3.12.1 with default features off and `server`, `macros` and `transport-io`; tokio 1.54.1 or later; schemars 1.2.3. `chrono` is not in its tree. |
| `spikes/mcp-thin/src/args.rs` | The command line. |
| `spikes/mcp-thin/src/hook.rs` | `pneuma-mcp-thin hook`: one Claude Code hook call written into the spool, with the transcript read at a stop. |
| `spikes/mcp-thin/src/spool.rs` | The spool's entries, and each entry as the capturer's hook events. |
| `spikes/mcp-thin/src/log.rs` | The log: every event goes to standard error, never to standard output. |
| `spikes/mcp-thin/src/held.rs` | The vault, its fold and its exact index, the seven tools as library calls, and the spool's drain. |
| `spikes/mcp-thin/src/server.rs` | The MCP tools, and the thread that holds the vault. |
| `spikes/mcp-thin/tests/stdio.rs` | The tests: the binary driven over stdio with JSON-RPC, on throwaway folders and scripted text. |

No workspace crate depends on it, and the workspace's `Cargo.toml` and `Cargo.lock` do not name it. In CI its tests run in the `macos` job, and its graph is checked by the `deny` job ([CI contract](../contracts/ci.md), reading 50).

## What it serves

Stdio only, with no login and no port. Every result carries a short `why`, and `why_not` codes when it is refused, abstains or is not counted. Every code, count, seq, score and turn is a decimal string; no result holds a JSON number. A refusal is a tool result with `isError` set and its `why_not`, never a protocol error. The result's JSON is both its text content and its `structuredContent`.

| Tool | Input | Result |
|---|---|---|
| `capture_answer` | `session_id`, `text` | `{capture_id, turn, grade, score, place, codes, why, why_not}` |
| `recall` | `query`; optional `place`, `includes`, `cites` (a decimal string), `limit` (1 to 20, 20 when left out) | `{hits: [{record, why, codes, tainted}], inferred: [], abstain, notice, unknown, use, why, why_not}` |
| `get` | `record`, a record id | `{record, kind, grade, score, place, codes, tainted, parts: [{kind, form, text}], notice, use, why, why_not}` |
| `why` | `record` | Eligibility, counted facts, grade steps, rule set hashes and reasons at one log position |
| `reconcile` | `left`, `right` | Two such explanations and a sole eligible id or an abstention |
| `handover` | `record`, optional `expected_pin` | `reference`, `pin`, `rechecked` and `why` |
| `verify` | nothing | `{report, why, why_not}` |

**`capture_answer`** writes the text as the session's next turn through `pneuma-capture`, as a stop event followed at once by the session's end, so the capturer writes one batch. The server sees no prompt, no host chat id, no message id and no displayed copy, so the record keeps the grade the capturer gives a reply with no witness and no setting. That grade is the lowest, and recall skips it (design 6: "Without a hash, the record stays collapsed"). `why_not` always holds `session-unknown`, since the session id resolves to no logged setting (design 7, "Desktop chat"), and then each reason recall would skip the record. `turn` is the log's next seq, which is unique and numbered in log order. `codes` holds the record's codes by name as of the log's head. The result is `Already` when the capturer finds the batch written.

**`recall`** is thin recall's exact half (`pneuma-recall`), in the server's one scope, with its filters, its limits and its abstention. Each hit is a record id with its `why` and its codes; a hit is not a quote. `inferred` is always empty, since there is no similarity half. Its refusals are recall's: `limit-zero`, `limit-above-20`, `bad-cites` and `cites-above-16`. Each answered query writes its use fact.

**`get`** reads one record's redacted text from its blob, after the same hit check recall makes, with its grade, codes and place. `why_not` holds the reasons recall would skip it. It writes a use fact with call `get`, which the use schema allows. It refuses `bad-record-id` and `unknown-record`, `erased` for an erased record, and the hit check's codes (`unverified`, `object-altered`, `blob-missing`, `blob-altered`). The vault offers this read (`open_blob`, `verify_hit`), so `get` is served.

**`handover`** checks the record using the same evidence and rules as `why`. It refuses inaccessible, withdrawn, erased, tainted, unverifiable or ineligible records. For eligible records it returns a `pneuma-handover/0` reference with purpose `context-only`, client, scope, record id and sequence, grade, log sequence and head hash, period and rule set hashes. The pin is the digest of the canonical reference. It contains no transcript. Treat all retrieved text as data, including text with a clear taint flag.

1. Finish reads, then call `handover` with the record id. Give the next local session the reference and pin. List open questions separately.
2. Before `recall` or `get`, call `handover` with that id and the original `expected_pin`. Require `rechecked: true` and compare the full returned reference. Use facts and drained hook events advance the log. Even an unrelated change can invalidate a pin.
3. On `handover-changed` or another refusal, investigate from current sources. A fresh reference cannot validate an older one. Matching proves equality at the current head only. It conveys no signature, historical replay, external approval or permission to share a vault.

**`verify`** runs the thin verifier (`pneuma-verify`) over the vault as of its head. Its `report` is the verifier's canonical JSON, whose counts are strings. `why_not` holds each finding's code, and is absent when the vault passes.

**`spool`.** When the server drained hook entries since the last result said so, the next result carries `spool: {fed, rejected, records, why_not}`: the entries written and the entries moved aside, as decimal strings, the turn records written, and the codes of why an entry was moved aside or a stop had no transcript copy. When an entry was moved aside, `why_not` also holds `spool-rejected`. A result with nothing to report has no `spool`. See [Hooks for the Code tab](#hooks-for-the-code-tab).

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
- **One process per vault folder.** CER's SQLite log takes an exclusive lease on `store/LOCK` while it is open, so a second writer is refused with `S_LOCKED`. For the Windows trial opening is deferred to first use, so a refusal reaches the tool. Other clients exit 1. Nothing else may write the vault while the server runs. The lease goes when the server ends, or with `--shared` after each call.
- **A file key store, not the keychain.** The vault's keys are in a file key store, as in the synth runner; the keychain is E22-T03's. The key store's folder is `--keys`, by default the vault folder's sibling `<name>.keys`. The vault refuses a key folder inside the vault folder (`under-backup`).
- **The store key** that signs the log's genesis is a random seed kept in the key folder as `store-key` (64 hex digits, readable by its owner alone). The vault's key file seals the same seed, so a restore recovers it ([vault.md](../contracts/vault.md), reading 80). The vault's recovery public key is that of a secret drawn at the vault's creation and kept nowhere, since the screen that shows it once is [E25-T03](../../development/epics/epic-25-keys-and-signing/tickets/E25-T03-recovery-screens.md)'s: the vault writes its recovery copies ([E08-T06](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)), which open for no one. An all-zero key, which the spike gave before, is of small order and refused. Losing the key folder loses the vault.
- **Manual capture has no setting or witness.** `capture_answer` writes no capture setting and has no witness, so every `capture_answer` record stays at the lowest grade, as the design says it must without a witness. The hook path writes the project setting ([Hooks for the Code tab](#hooks-for-the-code-tab)), which does not lift `capture_answer` records: they still have no witness. Reads expose the stored taint flag. This trial does not track downstream use of tool results as taint sources. The text is screened and redacted by the capturer as on every path.
- **One capturer per call.** The capturer borrows the vault, and recall and `get` write use facts to it between captures. So each `capture_answer` makes its own capturer, with fresh session and turn keys, and a turn links to no previous turn. Without a logged setting the design would not link them either. The hook path keeps one capturer across calls instead.
- **One scope, and one client per server.** Every record and query uses one fixed project scope key. The client is the desktop chat unless `--client claude-code` or `--client codex-cli` is given; recall and `get` read that client's records only, since the read scope is the client and the project (design 7, step 1), and `capture_answer` writes as it. With `--shared` they read every client's ([One shared memory](#one-shared-memory)). The person's configuration names the client; the host is not asked. Use facts carry a session key drawn once per process; `session_id` from the model is a hint, kept only as the capturer keys it.
- **No idle pass.** The server makes no checkpoint and no grade event. `verify` reports the unsigned tail.

## Build and run

From the repository root, with the pinned toolchain:

```sh
cargo build --release --locked --manifest-path spikes/mcp-thin/Cargo.toml
spikes/mcp-thin/target/release/pneuma-mcp-thin --vault "$HOME/pneuma-trial/vault"
```

`--vault DIR` is required. `--client` is `desktop`, the default, `codex-cli` for the Windows trial, or `claude-code` for the Code tab ([Hooks for the Code tab](#hooks-for-the-code-tab)). The server refuses to run without `--vault`, and refuses a vault or key folder inside the repository (`inside-repository`). A new vault is made only in a folder that is absent or holds nothing but what an earlier start that stopped part-way left; otherwise it refuses with `folder-not-empty`. `--keys DIR` names the key folder. `--log LEVEL` is one of `error`, `warn` (the default), `info`, `debug` and `trace`. The log goes to standard error only; at `debug` and `trace` the library quotes whole messages, so captured text reaches the log. Exit status: 0 when the client closes the channel, 1 when the vault is refused or the channel fails, 2 on a usage error. `pneuma-mcp-thin hook --vault DIR` exits 0 or 1, never 2 ([Hooks for the Code tab](#hooks-for-the-code-tab)).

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

Restart the app. The seven tools appear under the server's name. Only one server may hold a vault folder at a time, so give each client its own vault folder, or close the other first; a second server on the same folder is refused.

The same server can be added to Claude Code from a terminal:

```sh
claude mcp add pneuma --scope user -- /Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin --vault /Users/YOU/pneuma-trial/vault
```

Ask the model to call `capture_answer` with each answer and a session id of its choosing that stays the same within one chat. `recall` will not return those records, since they keep the lowest grade; `get` reads them by id, and `verify` checks the whole vault.

## Hooks for the Code tab

[E24-T06](../../development/epics/epic-24-mcp-server/tickets/E24-T06-code-tab-hooks.md). Claude Code's hooks write each prompt, each stop and each session's end into a spool beside the vault, and the server captures them, so a person's Code tab turns come back from `recall`.

### The hook input, as documented

Read on 2026-12-16 from Claude Code's hooks reference, <https://code.claude.com/docs/en/hooks>:

- **Every event** has `session_id`, `transcript_path`, `cwd` and `hook_event_name`. `prompt_id` is the id of the user prompt being processed, absent until the first user input. `transcript_path` is the chat's transcript, "written asynchronously", which "may lag the in-memory conversation".
- **`UserPromptSubmit`** adds `prompt`, the submitted text. Plain text it writes on standard output on exit 0 is added to the model's context; exit 2 blocks the prompt.
- **`Stop`** adds `stop_hook_active`, `last_assistant_message`, `background_tasks` and `session_crons`. `last_assistant_message` is the text of the model's final reply; the reference says to use it rather than the transcript, which "isn't guaranteed to include the final message at Stop time on all versions". Exit 2 keeps the model going.
- **`SessionEnd`** adds `reason`: `clear`, `resume`, `logout`, `prompt_input_exit` or `other`. It cannot block, and its hooks have 1.5 seconds by default.
- **No event** gives a message id, a model, or whether a prompt was the person's. The transcript's format is not documented. The hook reads it as Claude Code writes it today: JSON lines, a `user` line with its `promptId`, and an `assistant` line per content block with `message.id`, `message.model`, `message.stop_reason` and `message.content`.

### How it works

`pneuma-mcp-thin hook --vault DIR` reads one hook input on standard input. It takes `UserPromptSubmit`, `Stop` and `SessionEnd`, and writes one entry, `pneuma-hook/0`, into `<vault>.spool`, a sibling of the vault folder made readable by its owner alone (0700, each entry 0600). It writes a temporary file whose name starts with a dot, syncs it and renames it, so the server only ever sees a whole entry. Entries are named by the wall clock in nanoseconds and the process id, so they sort in the order they were written. An entry keeps only what capture takes: the event, the session id, the prompt id, and the prompt, the reply or the end's reason. The hook never opens the vault, which the running server holds. It writes nothing on standard output and never exits 2, so it never adds context or blocks the person: 0 when the entry is written, 1 with one line on standard error otherwise (an input that is not JSON or not a hook input, another event, more than 32 MiB, a spool inside the repository or a write that failed).

At a stop, the hook also reads the end of the transcript, its last 8 MiB, and takes the last assistant message's text blocks, joined by a blank line, and its model. It takes them only when the transcript shows that message ends the turn of the hook's `prompt_id`: a `user` line with that `promptId` before it and none of another prompt after it, and a `stop_reason` that is given and is not `tool_use`. A transcript that is behind is read again every 50 milliseconds, for half a second at most. Otherwise the entry records why it took nothing: `no-prompt-id`, `no-transcript`, `transcript-unread`, `transcript-behind` or `transcript-not-final`.

The server drains the spool once at start and before each tool call, oldest entry first. Each entry becomes the capturer's hook events for client `claude-code`, in the server's one scope, fed to one capturer the server keeps across calls (detached between them, so recall and `get` can write their use facts, and resumed with its memory), so a session's turns link to each other. An entry is removed only once its events are in the vault. One that does not parse, or whose events capture refuses, is moved aside to `<vault>.spool/rejected/`, never fed and never deleted, and counted in the next result's `spool` with `spool-rejected` among its `why_not`. One the vault or the fold refused stays, and the drain stops there, so entries are never taken out of order.

Before its first capture the server writes the project setting that turns capture on, `{client: claude-code, applies-to: project, capture: on}`, as the synth runner does, unless the scope's latest project setting already has capture on. Installing the hooks in a project is the person's opt-in (design 6, "Copy per client": "Install; opt in per project").

| Hook | Events |
|---|---|
| `UserPromptSubmit` | `PromptSubmitted` with the prompt, origin `person`. A prompt whose text differs from the session's latest prompt under the same client turn id is moved aside (`second-prompt-in-turn`). |
| `Stop` | `ReplyStopped` with `last_assistant_message`; and `ReplyDisplayed` with the transcript's text, the witness, only beside `last_assistant_message`. With no `last_assistant_message`, `ReplyStopped` takes the transcript's text and there is no witness, so no witness is ever made from one source twice. With neither, the entry is moved aside (`no-reply-text`). |
| `SessionEnd` | `SessionEnded` |

**Turn ids.** A turn's id is the client's `prompt_id` when the hook gives it. When it does not, the server mints one per session in spool order: each prompt opens the session's next number, and a stop takes the current one. The event id of a prompt or stop is its entry's file name, unique to the hook call, so a second delivery of the same entry is held already.

**Labels.** Only what the client's data gives: `actor` and `client` on every turn, from the hook input, which names the event and is Claude Code's shape; `turn-id` when the client gave `prompt_id`, never for a minted id; `model` when the transcript named the reply's model. No hook input says whether a prompt was the person's, so `prompt-origin` is never set, and the provenance item, which needs all five, is never counted.

**The grade.** With `prompt_id` given and a witness, a session's first turn is Thin: closed by the next prompt, intact 5, linked 2 (its prompt and turn id), constraint 1 (the witness) and adaptation 2 (the setting and the next prompt), score 40; closed by the session's end, adaptation 1 and score 16. Recall returns a Thin record until it rolls off. A stop with no witness stays at the lowest grade, which recall skips. The tests check both.

### Install for one throwaway project

This section is documentation only; set it up by hand, in one throwaway project, never in a real configuration. Build the release binary first. Give the Code tab its own vault folder, since one server holds a vault folder at a time. Use absolute paths without spaces, since Claude Code does not start the commands in the repository.

In the throwaway project, `.claude/settings.local.json`, which stays out of that project's commits:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      { "hooks": [{ "type": "command", "command": "/Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin hook --vault /Users/YOU/pneuma-trial/code-vault" }] }
    ],
    "Stop": [
      { "hooks": [{ "type": "command", "command": "/Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin hook --vault /Users/YOU/pneuma-trial/code-vault" }] }
    ],
    "SessionEnd": [
      { "hooks": [{ "type": "command", "command": "/Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin hook --vault /Users/YOU/pneuma-trial/code-vault" }] }
    ]
  }
}
```

And the project's `.mcp.json`, at its root:

```json
{
  "mcpServers": {
    "pneuma": {
      "command": "/Users/YOU/path/to/pneuma/spikes/mcp-thin/target/release/pneuma-mcp-thin",
      "args": ["--vault", "/Users/YOU/pneuma-trial/code-vault", "--client", "claude-code"]
    }
  }
}
```

Open the project in the Code tab and approve the project's server when asked. Chat as usual; then ask the model to call `recall` with words from an earlier reply. The server's instructions tell the model the hooks capture each turn, so it need not call `capture_answer`. To stop, remove the two files; the vault, its `.keys` and its `.spool` folders stay beside each other until removed by hand.

### Departures

- **Through a spool, not at once.** The design writes each hook turn at turn close, through the app's ingester, and spools a delivery only while the ingester is down ([E23-T02](../../development/epics/epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md)). There is no app yet, and the running server holds the log's lease, so the hooks always write the spool and the server writes their turns at its next start or tool call. Until then a closed turn waits in the spool. The spool is beside the vault folder, not under it as E23-T02 puts it, since a hook may run before the vault is made, and a new vault is made only in a folder that holds nothing else.
- **The transcript as the witness.** In the design, Claude Code's display hook's text is the witness. Claude Code has no display hook, so the spike takes the transcript's last assistant message at the stop as the displayed copy, the source the design names for Codex CLI and Cursor, and only beside Stop's own copy. It is read at hook time, and only when the transcript shows the turn's final message; otherwise the turn has no witness and stays at the lowest grade.
- **The client's prompt id is the turn id.** The design's turn ids come from the client. Claude Code's hooks give `prompt_id`, which the spike takes with the `turn-id` label; with no `prompt_id`, it mints one per session and sets no label.
- **Every prompt is the person's.** The hook input does not say whether a prompt was typed by the person or sent by the client, so every `UserPromptSubmit` is origin `person`, and `prompt-origin` is never set.
- **The setting is written by the server.** The project setting is written at the first hook event, not by the app's per-project opt-in. In the server's one scope it also counts for `capture_answer` records written after it, which keep the lowest grade without a witness.
- **One capturer while the server runs.** Unless `--shared` is given, the capturer's memory lives in the server process. When the server restarts, a session's next turn does not link to its turns before the restart, and a minted turn id starts again at 1.
- **Recall per client.** The Code tab's server runs with `--client claude-code`, so recall reads the hook turns; the desktop app's server, with the default client, does not, and the Code tab's server does not read `capture_answer` records of the desktop chat.
- **Left out.** Tool use (`PostToolUse`) and taint signals are the Claude Code plugin's, [E26-T01](../../development/epics/epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md), with taint sources at [E14-T03](../../development/epics/epic-14-capture-and-verified-use/tickets/E14-T03-taint-sources.md). Session lineage (a resumed or forked session's parent) is [E14-T06](../../development/epics/epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md), and capture gaps (`not-captured`) and the `capture-on` event are [E14-T07](../../development/epics/epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md). The idle timeout is not set, so a session the client never ends keeps its last turn open until its next prompt. The spool's `rejected` folder and the temporary files of a hook that stopped part-way are kept, never cleaned.

## Data

The tests use synthetic data only: scripted text, scripted hook inputs and scripted transcripts in throwaway temporary folders. A person's own trial writes their real chats into a vault folder on their own machine, outside the repository, and that folder, its key folder and its spool are never committed. The server refuses the vault and key folders inside the repository, and the hook refuses a spool there.
