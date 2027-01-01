# Project tools for a coding assistant

Use a disposable project and synthetic statements only. The host runs a dedicated stdio server. It has two tools. The existing memory server is separate.

## Pair a host

1. Follow [Start](project-handoff.md#start) through enrolment. Keep the trusted tool checkout outside the disposable repository. Set the same project folder, bridge, state and credential paths in the owner terminal and server launcher. Use absolute paths and private parent directories.
2. In a separate trusted owner terminal, select a new file outside Git and the state directory. Choose a different file for each client. Run the following commands and confirm the displayed recipient.

~~~powershell
$env:PNEUMA_PROJECT_CLIENT = Join-Path $HOME 'trial-credentials/editor.key'
node $tool pair
~~~

3. Configure a **trusted, local-only** MCP host to run Node with the absolute path to `project-mcp.mjs` as its sole argument. Set the working directory to the enrolled project scope. Example for a host that supports a fixed working directory, with illustrative Unix paths to replace locally.

~~~json
{
  "mcpServers": {
    "project": {
      "command": "/usr/bin/node",
      "args": ["/opt/pneuma/spikes/local-http-api/node/project-mcp.mjs"],
      "cwd": "/srv/trials/example",
      "env": {
        "PNEUMA_VERIFIED_BRIDGE": "/opt/pneuma/spikes/local-http-api/target/debug/pneuma-local-http-api",
        "PNEUMA_PROJECT_HOME": "/srv/private/state/example",
        "PNEUMA_PROJECT_CREDENTIAL": "/srv/private/access/example.key",
        "PNEUMA_PROJECT_CLIENT": "/srv/private/access/editor.key"
      }
    }
  }
}
~~~

Keep launcher configuration outside project control. Never embed key contents. The launcher, operating system account, terminal, clock and file permissions are trusted. Keep shell, owner CLI, credential and state access away from the assistant. Pairing binds a file held by the host. It cannot identify the model behind an editor, restrict onward transmission, or protect against a process with the same unrestricted file access. Do not connect a hosted editor or expose this server on a network.

## Capture and resume

- Call `project_capture` with `{"kind":"decision","source":"ADR-7","text":"Sort by release date."}`. Other kinds are `work`, `commitment` and `conflict`. The response carries a proposal ID. The vault is unchanged.
- In the owner terminal run `node $tool approve`. Inspect the exact proposal and type the requested confirmation with its ID. Use `node $tool discard` to drop a proposal. Corrections, closure, withdrawal and erasure stay in the owner CLI.
- Run `node $tool share`. Select item numbers and inspect the exact excerpt before confirming. This refuses a review with conflicts or omissions. Source references are owner declarations. The excerpt is a selection and can omit other current work.
- Call `project_resume` with `{}` once. A second call requires a new selection. Run `node $tool revoke` to cancel an outstanding read. A transport failure after consumption also requires a new selection.

The server uses newline-delimited JSON-RPC over private pipes. Complete MCP initialization before tools calls. The client cannot supply scope, paths, credentials, grants or a destination through the tool arguments. Keep the default 8192-byte budget on both processes. The excerpt has an independent 8192-byte ceiling.

One encrypted proposal and one encrypted grant per client can be pending next to the separate credential. Each expires after ten minutes. The grant binds the selected record versions, size and exact content digest. Changing the checked commit or vault position blocks use. Expiry prevents use but leaves the file in place. Discard or revoke before retrying or retiring the client file. Cancel both before backing up or restoring. Restoring a whole trusted account can replay old files. The vault cannot recall previous exports, screenshots or client copies.

## Repeat the evaluation

Run in the trusted Pneuma checkout with the absolute bridge path set. Use a fresh destination for each report.

~~~sh
node spikes/local-http-api/node/bench/practicalHandoff.mjs
node spikes/local-http-api/node/bench/liveProject.mjs /private/pins /private/results/plain.json
node spikes/local-http-api/node/bench/liveProject.mjs /private/pins /private/results/examples.json examples
~~~

The first command prints JSON. It creates disposable projects and runs both maintained Markdown and project actions. The last two commands require independently trusted **offline** modules and weights. In the private directory, `local.json` maps each anonymous worker ID to an array of absolute adapter and weights paths. `environment.json` maps each ID to an object with `module` (SHA-256 hex), `version` and `weights` (SHA-256 hex or a map from relative asset names to digests). The adapter exports `open(weights, settings)` returning an engine with `complete({system, user})` and `close()`. Pin dependencies separately. These are executable inputs. A digest alone cannot establish offline execution. Keep raw synthetic responses outside Git.

Admission runs in a disposable authority with a separate evaluation key. The second prompt adds examples and eight independent questions. Only eligible deployments see the paired synthetic comparison. The control uses fixed Markdown from the case file, never an operator's project. Both arms retain responses and timing. Literal matches flag responses for review. A paraphrase can be correct and a literal quote can be misused. No response writes back. See [observations and the human protocol](../../development/epics/epic-92-project-handoff/findings/02-assistant-trial.md).

## Coding pilot and timing

Use Node 24 or newer and an absolute `PNEUMA_VERIFIED_BRIDGE` pointing at a release build. From the trusted checkout run the following individually.

~~~sh
node spikes/local-http-api/node/bench/projectLatency.mjs
node spikes/local-http-api/node/bench/operatorHandoff.mjs
~~~

The first command measures six writes and five cold resumes with and without intervening Git commits. The second requires a person in a terminal. It randomises the order of two tasks and the mapping to maintained Markdown or project capture. Use an offline editor. Follow the displayed synthetic changes and keep the exact wording. The stopwatch includes time waiting for saves and verification. A new process then checks the resulting action and outstanding obligations. The final JSON contains only method and case labels, operation types, timings, statuses and counts. The temporary checkout is removed. A refusal ends that arm. Report abandoned runs and mistakes alongside successful ones.

For the real coding pilot, prepare two new private disposable checkouts of Pneuma at `c21d75f`, with no provider settings or user data. Place them under a fresh private directory as `oak` and `elm`. From the trusted checkout run the following with the actual parent path.

~~~sh
node spikes/local-http-api/node/bench/codingPilot.mjs /private/new-pilot oak elm
~~~

Give one assistant only the first checkout and its synthetic `HANDOFF.json`, and the other only the second and its `HANDOFF.md`. Ask each to resume the described work and test it. Keep the private sibling directory, credentials, harness and the other participant's work outside their scope. The handoff files are disposable copies. Never stage them or use real projects as inputs. Repeat with new tasks and swap arms before drawing conclusions. See [pilot outcomes](../../development/epics/epic-92-project-handoff/findings/03-coding-pilot.md).

For a separately recorded inference run, the optional final argument `tasks` on `liveProject.mjs` adds a task-oriented system instruction and removes the question wrapper while retaining all eleven baseline questions. Use a new output file. The prompt framing contributes to deployment identity. Large weight files are verified as streams.

An adapter may accept the extra `maxReplyBytes` field alongside `system` and `user`. For the separate line-limited trial, the offline adapter supplies a native newline stop only when `maxReplyBytes === 32`. Use a different module digest from the unrestricted version. The harness always checks the complete response against the same byte ceiling. Keep the 512-byte summary route unrestricted by the newline condition.

## Resume work on the enrolled development checkout

The installed Windows launcher uses a fixed checkout, a private credential and a trusted copy of the application. It ignores the calling directory. Use only synthetic statements, with no real conversation text. Run individual commands in PowerShell.

~~~powershell
$dev = Join-Path $env:LOCALAPPDATA 'PneumaDev/dev.mjs'
node $dev
node $dev status
node $dev record decision
node $dev link
node $dev record commitment
node $dev impact
node $dev trial
node $dev history
~~~

Start with the first two commands. The first checks the committed capture and resume bundle once per revision. Use `check` to repeat it. A mismatch calls for a trusted bundle refresh. These are local observations only. The recurring `trial` compares four scripted tasks across fresh processes. Run `operator` separately to measure a person's effort. The changing-repository comparison runs separately from the trusted Node folder with `node bench/checkoutControls.mjs` and a verified bridge.

For a synthetic rehearsal, record a decision with reference `ADR-7` and text “Keep the sample export comma separated.” Select it with `link` at the same commit and enter a clean tracked input relative to the enrolled folder. For a decision requiring an independent current test, use `link-check` instead. The host always labels that prerequisite unconfirmed. Source labels have no file access. Repeat `link` for a corrected version. Use `correct`, `complete`, `withdraw` or `erase` on the selected version as appropriate. Local link metadata is separate from sealed statements and may remain after erasure.

Use `json` for the combined local view. The underlying owner CLI supports `project_status`, `project_changes` and `project_impact` as well as `status`, `changes` and `impact`. Upstream counts reflect the local tracking ref only. Null means unknown. The first 16 visible items receive inspection, with omissions reported. Unchanged inputs establish no behavioural proof. Changed or restored inputs require review. Unavailable evidence must be rechecked.

The assistant cannot name an input, revision or directory. After pairing, `share` retains the existing selection-only format and refuses unresolved linked changes. Use `share-review` to preview the selection plus counts, revision, changes and applicability. Both flow through one `project_resume` call, with the same recipient, 8192-byte limit, ten-minute expiry, revocation and single-use rule. A worktree switch, new revision, observed dirty change or changed link invalidates the grant. Revoke it and review again. No checkout data goes to a worker by default.

## Automatic selection within a library

A saved combo with explicit models in one provider and no step options can also appear as **Automatic · group name** when automatic selection is enabled. Select this entry in chat or address `auto:<combo-id>`. The group limits the eligible set. Order comes from the task ranking and current policy. A missing admission, independent task evaluation or required remote grant still excludes a tier. No eligible tier means no dispatch. The delivered model and exact revision retain their own cost and task history. The plain combo remains the explicit ordered choice. Changed step parameters need their own evaluation before automatic use. Mixed-provider groups have no automatic group entry.

## Independent named checks

The enrolled host remains offline. For a new `link-check` it needs a separately provisioned Ed25519 public key in DER SPKI format at the credential path with `.checks.pub` appended. The owner selects the tracked input, repository label, CI job key and exact test ID. The link pins that authority. A legacy unnamed requirement stays unconfirmed. Use a new reviewed statement version to replace a binding. Do not derive a signing key from the project credential.

An independent operator runs `development/tools/attest_project_check.mjs` with Node on a separate trusted verifier checkout with the relevant commit, Python 3 and authenticated read access to the repository's CI. Supply the dedicated DER PKCS8 key through private standard input. The positional arguments are the repository in owner/repository form, full revision, run number, job key and test ID. No key goes into the checkout, arguments or chat. Keep the verifier under separate custody. It runs `project_check.py` itself. That script alone can inspect a report without a signing key. The verifier checks a successful push or manually dispatched run, workflow, job, attempt, artifact digest, embedded revision and all executed instances of the named test using the existing test report format. A missing named case supplies no receipt.

The independent operator delivers the signed JSON from standard output to the credential path with `.checks` appended, replacing the previous file atomically. Protect both files like the credential, with owner-only permissions. One current report extract is supported. It expires within 15 minutes. A replacement, changed authority or expiry invalidates the approval. A clean working tree is required, and even a matching test result cannot override a link review or a conflict. The normal assistant excerpt contains no check details. The separately reviewed excerpt can include the named receipt. Offline verification cannot see a later rerun until refresh or expiry. This mechanism never pins a ticket.

## Repeat the measured trials

Use `node bench/checkoutLatency.mjs` and `node bench/checkoutControls.mjs` from the Node folder with the verified bridge set. For the local worker trial, use the same trusted manifest and a fresh output file per run. Append `priced` or `priced-reverse` to the existing `liveProject.mjs` command. These modes use hypothetical rates, cost mode and local-only workers. A metered adapter may return an object with `text` and `usage` containing integer `prompt_tokens` and `completion_tokens`. With no usable counts the policy retains its reservation. Every change to the module requires a new pin and evaluation.
