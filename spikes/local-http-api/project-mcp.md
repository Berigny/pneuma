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
