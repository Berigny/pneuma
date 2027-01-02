# Resume a coding project

This is a single-person, synthetic CLI trial. Use a disposable Git checkout with at least one commit. Choose its root or one stable project subfolder. Sessions and linked worktrees share the enrolled scope. A different clone or sibling folder needs separate enrolment. The host must be trusted. Never use project-controlled executables or allow a worker to set the paths, manage the credential or run the owner actions.

## Start

Use Node 22.12 or newer and the pinned Rust toolchain. From the Pneuma checkout, build the default bridge. The project CLI uses Node built-ins. This example assumes Cargo's default output directory.

~~~powershell
cargo build --locked --manifest-path spikes/local-http-api/Cargo.toml
$tool = (Resolve-Path spikes/local-http-api/node/project.mjs).Path
$env:PNEUMA_VERIFIED_BRIDGE = (Resolve-Path spikes/local-http-api/target/debug/pneuma-local-http-api.exe).Path
$env:PNEUMA_PROJECT_HOME = Join-Path $HOME 'trial-data/export-handoff'
$env:PNEUMA_PROJECT_CREDENTIAL = Join-Path $HOME 'trial-credentials/export.key'
$env:PNEUMA_PROJECT_WITNESS = Join-Path $HOME 'trial-witnesses/export-001.json'
~~~

On other systems omit the executable suffix. Choose absolute paths under separate existing, private, non-repository parent directories. The three destination paths must be new. Keep credentials and witnesses under independent access controls. On Windows use private ACLs. Node checks ordinary permission bits on Unix and cannot establish equivalent Windows ACL protection. Do not use shared or synchronised directories.

Change to the disposable project folder. Run the following commands individually. For each record give a short source reference such as `ADR-7` or `issue 42`, then the selected text. Use short ASCII source labels, issue references or a relative filename with an optional line number. The statement can contain Unicode text. No special sentence structure is required.

~~~powershell
node $tool init
node $tool record decision
node $tool record commitment
node $tool resume
~~~

For example, save “Use a tab separator for exports.” and “Check a quoted field before release.” Start a new terminal in the corresponding folder in another worktree. Set the same tool and host paths, then run `node $tool resume`. It needs no conversation history or inference service.

## Local controls

| Action | Effect |
| --- | --- |
| `record decision`, `record commitment`, `record work`, `record conflict` | Create one sealed item and generate its key. A conflict is an explicit unresolved note. The host does not infer conflicts from free prose. |
| `resume`, `resume json` | Render local Markdown or the bounded structured review. Source labels are inert links for inspection. The commit identifies checkout history. Neither establishes a document's truth or verifies uncommitted work. |
| `resume counts` | Print JSON with visible decision, open and conflict totals and four omission counts. No statements, paths or identifiers are included. Counts can themselves be sensitive. |
| `correct` | Select the old item, then provide a new reference and value. The new record identifies the previous version. |
| `complete`, `withdraw` | Close open work or suppress a current entry. No predecessor becomes current. |
| `erase` | Select a live item and type ERASE. This destroys only its current sealed payload. Historical versions, copies and exports have separate custody. Withdrawal alone leaves the payload intact. |
| `witness` | Save the checked position to a new independent witness path while holding the writer lease. Use a new file for every position. |
| `recover` | Review an already restored copy against the exact trusted witness. A position mismatch refuses the operation. |

Private selection inputs go through standard input. In noninteractive mode use one line per field. Record expects source then text. Changes start with the exact current `recordId` from the JSON review. Correction then expects source and text. Erasure then expects ERASE. Never put a selected value in a command argument, shared transcript or shell history. A missing acknowledgement requires a fresh review before any retry.

The structured review defaults to 8192 UTF-8 bytes. Set `PNEUMA_PROJECT_BYTES` between 512 and 65536 to change the limit. Both renderers omit whole entries and count omissions. If there is no room for an entry, increase the local review budget. The host refuses worker release when an entry is missing, a branch lacks a source commit or a conflict is open. A branch can inherit an item only when its pinned commit is an ancestor. An incompatible correction hides the slot rather than reviving an earlier value. Git ancestry cannot resolve a substantive disagreement.

## Recovery drill

Save a witness with no other writer, close the project, and keep a consistent copy of the private state and matching vault keys. Keep the owner credential and its adjacent `.position` file outside the backed-up state. Retain the current witness separately. The position is checked on every opening and updated after each mutation. A mismatch, missing position or interrupted pending update blocks access. Preserve all copies for inspection instead of removing the check. Restore to a fresh private location on the enrolled machine with the same Git registration. Select that copy with the home variable and use `recover` before any ordinary operation. Never issue a witness from the copy being examined. Even the position check cannot detect a complete rollback of both state and independent trust material. This trial does not transfer identities to a new device. A failed enrolment may leave private files. Preserve them for inspection and choose fresh paths before repeating enrolment.

## Host adapter

The trusted host calls `enrollProject` once and `openProject` with a directory, state directory, credential path and bridge executable. See [the host](node/src/projectHost.js) and [end-to-end tests](node/test/projectHost.test.js). A selected source can be recorded in one host action with `project.change({ action: 'record', kind: 'decision', source, text })`. Reopen after a change. The signed owner attestation is separate from corroboration of external content. One serialized declaration, including its source, revision and any predecessor, must fit in 512 UTF-8 bytes.

Keep the local review private. The CLI never sends it to inference. An optional programmatic adapter accepts a separately configured router, exact host grant, task and current grant check. It selects an independently admitted local worker for summarising or drafting, constrains the disclosed rows and checks the grant, project and worker again. No default worker, remote delivery, automatic write from a reply or retry after uncertain dispatch is enabled. The returned receipt describes the selected deployment and the size of the submitted task text. It does not certify a remote responder or represent a durable wire transcript.

The private child mode has no HTTP listener. A host that can read all the local data and keys remains privileged. Keep credentials, executables, parent directories and the OS account protected. This is not a general account system, device lock, web bridge upgrade or authorisation to store real conversations.

## Checks

Run `node spikes/local-http-api/node/bench/projectReport.mjs` for the independent synthetic comparison. Set the bridge path before running the Node tests. Build the bridge with `--features trial-read` for the entire pre-existing suite. See [E92](../../development/epics/epic-92-project-handoff/README.md) for the review boundary and evidence.

See the [coding assistant trial](project-mcp.md) for owner-reviewed proposals, one-use resume and the practical controls.
