# Pneumeral — local-http-api spike

A standalone local chat application (brand: **Pneumeral**) that sends prompts to online inference providers (both HTTP APIs and Playwright-driven web UIs), returns replies to a custom web UI, and records both prompt and reply in a Pneuma vault.

For the separate local coding workflow, see [Resume a coding project](project-handoff.md). It runs without the web server.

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

Use the model button or Ctrl/Command + K for settings. Send with the arrow or Ctrl/Command + Enter. Enter alone adds a line. **New chat** starts a new session in the page. **End session** also calls the session endpoint. The preview resets on reload. With a vault, [ordinary chat](sealed-chat.md) restores up to six verified pairs and supports private memory commands. These actions do not erase vault records.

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
   PORT=4317 PNEUMA_BRIDGE_URL=http://127.0.0.1:<bridge-port> npm start
   ```

3. Open the printed chat URL.

## Tests

```sh
cargo test --locked
cd node && npm test
```

For the optional local layout test, set `PNEUMA_UI_BROWSER` to an installed browser channel such as `msedge` before running the Node tests. It runs the actual chat page against a scripted loopback server. The separate live provider tests remain off by default.

## Trial conversation recovery

The [recount and continuity trial](../blind-recall/recount-continuity.md) uses the bridge built with `trial-read` and the chat server started with `PNEUMA_TRIAL_VERIFIED_USE=1`. Set a fixed `PORT` and keep the same disposable vault, keys, browser profile and loopback origin. Use a single tab. The trial stores one random conversation label in browser storage. It recovers the next linked turn and recalls relevant evidence. The standalone trial harness retains only a label. The ordinary vault-backed server also replays the recent verified pairs. New chat and ending the session rotate the label. Use scripted data only.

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

## Local gateway trial

The gateway can rotate providers behind one loopback address and combo alias. Keep the existing setup and catalogue discovery for scripted connectivity checks. Providers may log requests. Use synthetic inputs only.

The gateway always uses **remote policy**. The local listener cannot establish which deployment answered, whether it stayed offline, or whether a later request will reach the same model. Verified manual chat refuses dispatch. Automatic remote selection still requires independent evidence, current rates, a permitted task and an exact release. A key, alias or successful catalogue check grants none of these.

1. Install and start the gateway bound to loopback, and change its default dashboard password straight away:

   ```sh
   npm install -g 9router
   9router -H 127.0.0.1
   ```

2. In its dashboard, build a combo named `free-auto` across the pooled providers and create a local API key.
3. From `node/`, register the gateway and start the chat server:

   ```sh
   PNEUMA_GATEWAY_KEY=<dashboard-key> npm run gateway
   PORT=4317 PNEUMA_BRIDGE_URL=http://127.0.0.1:<bridge-port> npm start
   ```

   The script probes the combo catalog, refuses a gateway that is not loopback or lacks the alias, stores the key in platform custody where available and records one remote definition in the provider store outside the repository. Re-running replaces the earlier definition. Overrides: `PNEUMA_GATEWAY_URL`, `PNEUMA_GATEWAY_MODEL`, `PNEUMA_PROVIDERS_FILE`.

The settings preset marks the provider as forwarding. Keep this flag on every custom forwarding endpoint. The server also treats loopback listeners on the default and configured gateway ports as remote. With a custom port set the same `PNEUMA_GATEWAY_URL` at registration and startup. The host cannot detect an unmarked proxy on an arbitrary port. For project handoff, pin and evaluate each offline worker separately. Never attach one combo result to every worker behind it.

See the [coding assistant trial](project-mcp.md) for local MCP capture, selective resume, and the offline comparison.

`node/test/gateway.test.js` covers the provider and the script against a scripted loopback gateway. `node/src/providers/gateway.js` is the adapter for host wiring.

## Combo providers

A combo is one selectable entry standing in front of an ordered list of provider/model steps. The steps can pool several providers behind one alias, or walk the tiers of a single provider's suite — a low tier first, then mid, then high — where each step may also pin a request option such as the suite's effort level. This covers locally what an external gateway offers, with the chat UI's own providers as the pool.

Define a combo from `node/` and restart the chat server:

```sh
npm run combo -- "Free auto" local-gateway:free-auto ollama:tier-low ollama:tier-high
```

The definition is written to the combo store outside the repository (`PNEUMA_COMBOS_FILE` overrides it). Per-step options are edited there directly:

```json
[{ "id": "free-auto", "label": "Free auto",
   "steps": [
     { "providerId": "suite", "modelId": "tier-low" },
     { "providerId": "suite", "modelId": "tier-high", "options": { "effort": "high" } }
   ] }]
```

Failover follows the no-replay rule. A step fails over only when nothing was sent (the endpoint is unreachable) or when the endpoint explicitly rejects the request (a 429 or 5xx). Anything after a possible submission — a timeout, a broken stream, a garbled reply — stops the combo instead of replaying the prompt to the next step. A failed or uncertain step cools down for a minute, so the next turn starts from the following step. Every attempt is recorded on the reply as `comboAttempts`. A combo counts as a local worker only while every step resolves to one; a remote-marked step such as the gateway keeps the whole combo external and its traffic pseudonymised.

`node/test/combo.test.js` covers the failover semantics, suite tiers and options, the store and the server wiring.

## Finding evidence locally

For a synthetic application comparison, build from the repository root with `cargo build --release --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-lookup`. This includes `trial-read`. It binds compact posting rows to the current admitted source IDs for verified search, recall and citation focus. A mismatched binding stops the read. Blank searches keep the existing path. This feature is off by default. The [protocol and measurements](../../development/epics/epic-94-foundation-hardening/findings/25-application-and-clarification.md) distinguish lookup from startup and source checks. The synthetic clarification experiment is separate.

The shared reader selects exact terms through the vault term key. A match identifies a source. It cannot confirm an answer, restore a withdrawn statement or grant worker access.

- **Recall only** in the local UI searches the scoped transcript. The bridge supplies matched terms from the excerpt. Search creates no use receipt. A second query at the same position can reuse postings. Returned sources are checked again.
- In ordinary local chat, type `find memory ink` to search current declarations in this conversation. The response cites both the declaration and its sealed source. The command stays local. Use `recall preference ink` for a specific slot. The ordinary conversation still has a six-pair window. Only matching sources within that permitted window get references in local context.
- In an enrolled throwaway checkout run `node /path/to/project.mjs find`. Enter terms on standard input. Results include matching items in the current bounded brief, unresolved conflicts and omission counts. Use `share-find` in an interactive owner terminal to choose, inspect and grant one excerpt to a paired client. There is no worker query tool.
- A registered worker still receives only the task by default. A permitted project handoff binds the selected source IDs in its local receipt. Automatic routing rechecks the deployment, task qualification and policy on receipt. An uncertain submission cannot be tried again.

The separate verified-use trial remains opt-in. It can supply unconfirmed captured hook text for a quotation check. It keeps that text out of the factual section. Discovery, price, quality ranking and search hits alone never earn credit.

For a synthetic comparison run `python -I -B spikes/local-http-api/foundation_panel.py ORIGINAL_DIRECTORY` at the repository root with the original four paired trial and plain scripts. This runs the application selector on each historical cut and two in-memory sizes. Full vault timings and evidence admission require separate runs.

### Related subjects and reconfirmation

In a synthetic local conversation, save these three declarations in order.

~~~text
remember fact badge-colour = Red
remember relationship badge-holder = Iris
remember fact iris-colour = Blue
~~~

The separate read-only vault search waits up to 30 seconds for the local bridge to answer once. Its first search can include building a projection. A timeout reports unavailability and never retries or calls a provider.

Use `find memory What colour is the badge?` and `find memory What colour is the badge holder?` to compare the direct fact with the two-source chain. `find memory What is the colour of the holder of the badge?` spells out the relationship. Use ordinary keywords for navigation. Missing links, competing interpretations and cycles withhold the chain. The resolver only accepts explicit current declarations and a bounded set of question forms. It does not infer a relationship from a name in a value.

A missing local `recall fact` or `recall preference` offers a neutral template for a new slot. Only a fresh explicit write supplies content. A withdrawn or erased slot remains protected. Compatibility clients receive the ordinary absence response.

For local application measurements set `PNEUMA_VERIFIED_BRIDGE` to the absolute path of the release bridge. Use the repository root and the pinned synthetic scripts.

~~~sh
node spikes/local-http-api/node/bench/foundationRuntime.mjs --sizes 8,32 --repeats 10 --restarts 5
node spikes/local-http-api/node/bench/reconfirmationPanel.mjs ORIGINAL_DIRECTORY
cargo test --offline --locked --release --features trial-read --manifest-path spikes/local-http-api/Cargo.toml --lib verified_use::application_scale::durable_application_read -- --exact --ignored --nocapture
~~~

The HTTP comparison allows one to five restarts. The last command creates a large temporary vault and may take tens of minutes. Append `_probe` to the test name for a 64-row smoke run. Both Rust cases use five fresh processes per size and check cited source IDs. Total time includes startup through receipt of the first verified search report. The capture distribution includes all writes so far. See [the replay measurements](../../development/epics/epic-94-foundation-hardening/findings/01-integration.md). See [the application measurements](../../development/epics/epic-93-shared-retrieval/findings/SYNTHESIS.md) for test boundaries.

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

## Controlled memory trial

[E87](../../development/epics/epic-87-controlled-memory/README.md) runs on a dedicated loopback listener with one trusted local client, a throwaway vault and a dedicated session. This opt-in harness is for scripted inputs. It provides no account authentication, general-purpose chat, automatic actions or physical device control. Keep the raw bridge and both ports private. Do not share the vault with another writer.

Build the spike with `cargo build --locked --features trial-read` in this directory. Start that binary with `--vault` and `--keys` naming separate temporary directories outside any repository. Pass its loopback address to the host. From the Node directory, the following starts a local listener with no inference or disclosure permissions.

```js
import { createServer } from './src/server.js';

const trial = createServer({
  persistentAssistant: {
    bridgeUrl: process.env.PNEUMA_BRIDGE_URL,
    sessionId: 'pilot-example',
  },
});
trial.listen(0, '127.0.0.1', () => console.log(trial.address().port));
```

Alternatively set `PNEUMA_BRIDGE_URL` to the trial bridge's loopback origin, set `PNEUMA_CONTROLLED_SESSION` to a dedicated synthetic session label and run `npm start` in `node`. This starts the same local API listener without loading manual connections. It provides no remote workers, browser UI or management endpoints. Unset the session variable to return to the ordinary application.

After initial identity bootstrap, each controlled read returns a `controlled-session/1` snapshot. The opaque `read_position` binds the vault head, scope, session and signed identity. A stale write fails even if another session advanced the log. The caller must obtain a fresh snapshot before attempting new work. Neither the position nor an identity id grants access. The in-memory projector checks the whole verified prefix before reusing a fold. It rebuilds on divergence and refuses unknown replay versions. The Rust bridge still reads the full prefix. The ordinary free-form listener still has its own in-memory conversation path.

Send JSON to `POST /v1/chat/completions` with a single user message. For the text interface use `POST /api/chat` and replace `messages` with a single `prompt` string. Use the same host-pinned session and `auto` on either interface. The trial rejects browser requests carrying an origin, extra history, control fields and management requests.

```json
{"session_id":"pilot-example","model":"auto","messages":[{"role":"user","content":"remember work lamp = Check the glass"}]}
```

| Instruction | Effect |
| --- | --- |
| `remember work lamp = Check the glass` | Capture a person prompt as the source. Different values for the same slot create a conflict. |
| `correct work lamp = Check the hinge` | Supply a new source for an existing slot, including after a conflict or withdrawal. |
| `recall work lamp` or `recall open` | Return the current value or outstanding work and commitments with local source citations. |
| `withdraw work lamp` | Suppress the slot. An ordinary repeat cannot revive it. |
| `complete work lamp` | Close the slot. Use a new key for new work. |
| `draft work lamp` or `summarise fact route` | Ask for optional advisory text using at most one authorised source. |

The classes are `fact`, `preference`, `relationship`, `work` and `commitment`. Only work and commitments support completion or drafting. The other three support summarising. Keys start with a lower-case letter and use at most 32 lower-case ASCII letters, digits or hyphens. Values are one line up to 512 UTF-8 bytes. Use exactly these commands. The capture acknowledgement means the instruction was logged. Use recall to see which claims survived.

At each command the bridge checks the signed identity and numbered session. The host reconstructs current claims from verified prompts. A missing, screened, tainted, withdrawn or erased source breaks replay of that session. Application withdrawal is an instruction in the intact history. It differs from deleting the underlying record. The bridge checks the next turn and identity again at append. It stores the human instruction and a short acknowledgement. Model output and retrieved text are never copied into another lasting claim. A display citation names the original prompt. No verified-use credit is awarded.

### Host contract for optional advice

The host supplies a `ProviderRegistry` and the trial options `select` and `grants`. The existing chat endpoint is the sole compatibility entry. The host adapter receives only `{ task }` and returns an ordered array of one to eight `{ providerId, modelId }` pairs within one second. Ranking belongs to the host. A manually configured provider and a leaderboard score confer no access.

Each grant has `identityId` (the signed identity record), `sourceId` (the exact current human prompt), `descriptorDigest` and one `rule` containing `providerId`, `modelId`, `task`, `kind`, `key`, `zone` and `maxBytes`. Missing, duplicate and outdated grants cannot authorise disclosure. The default zone of an adapter is external. Local grants also require the host to pin the adapter object in the registry's `trustedLocalAdapters`. Only a local adapter may receive preferences, commitments or relationships. A correction requires a fresh grant. The host checks the final pseudonymised request size, rereads the source after the last baseline check and withholds a stale reply. Each call has a fresh opaque session and token map. There is no automatic retry, fan-out, persistent leaderboard copy or tool call. See [the scripted host](node/test/persistentAssistant.test.js) for the executable contract.

### Recovery

After recovering keys in a second directory, use `CaptureBridge::start_restored` with an independent `restore::TrustedPosition` retained from the trusted closed source. It binds the log identifier and exact signed head, instance, sponsor and current identity record. This entry point verifies and serves the same open vault under one lease. A stale copy must be replaced by a matching current copy. Never derive the trusted position from the candidate backup or fall back to ordinary startup on failure. The ordinary CLI start does not recover or retain this outside witness. The two-directory test exercises the Rust entry point. Distribution of the witness between real devices remains open.

### Reproduce the local checks

Use a temporary home for synthetic tests or set `PNEUMA_PII_DIR`, `PNEUMA_LEADERBOARD_DIR` and `PNEUMA_PROVIDERS_FILE` to separate scratch locations. The Node dependencies are installed in `node`. Set `PNEUMA_VERIFIED_BRIDGE` to the absolute path of the freshly built executable. The native surface test skips without it. From this directory run

```sh
cargo test --locked --features trial-read
node --test node/test/persistentAssistant.test.js node/test/surfaceContinuity.test.js
```

## Global inference preferences

[E84-T06](../../development/epics/epic-84-model-orchestration/tickets/E84-T06-preference-trial.md) is the local trial for [E84-T02](../../development/epics/epic-84-model-orchestration/tickets/E84-T02-routing-policies.md). The standalone listener supports saving preferences and connecting libraries. Automatic dispatch additionally needs a trusted host supplying independent task evaluations, a signed admission reader and the local rule checker. A catalog listing grants no permission to call a model.

### Set up a library

1. In **Chat settings → Connect a library**, choose a preset or URL. Supply a key only for the intended service. A library uses its own key and never inherits the default provider key. Open **Advanced** only to pin a manual choice.
2. In **Inference preferences**, choose a priority, privacy mode, input and output rates in USD per million tokens, monthly limit and response target. Save once for the host. Paid automatic use starts at zero. The example rate ceilings are adjustable. Direct manual calls are outside this budget.
3. Use **Refresh now** after a catalog change. A connection requests `GET /models` once. With discovery enabled the host refreshes inventory on demand after 15 minutes. No background polling, model downloads or paid probes run. Unavailable catalogs lose eligibility. This trial recognises `data[].id`, `context_length` and exact decimal strings in `pricing.prompt` and `pricing.completion` expressed in USD per token. Entries missing a rate or a context limit remain visible in the count and cannot qualify for automatic library use.
4. Choose **Automatic** or send `model: "auto"` with one current user message to `POST /v1/chat/completions`. The same decision serves `/api/chat`. An unavailable selection returns 503. No manual worker is substituted. The automatic chat path excludes earlier messages and vault search results. It keeps detected sensitive material local by default. Detection has limits. Use local-only when remote disclosure is inappropriate.

### Host and decision boundaries

Use a Node version with built-in SQLite enabled. The host persists global preferences, reservations and per-task statistics in `~/.pneumeral/routing.sqlite` or `PNEUMA_ROUTING_FILE`. The settings API is restricted to the loopback listener. The ledger stores the worker, deployment digest, task, priority and privacy mode, evaluation counts, grade, elapsed time, estimated or metered cost and outcome. It contains no prompt, answer, key or memory reference. Settings show separate rows for each deployment, task and baseline. An independent evaluation measures correctness and appropriate silence. A score of 336 alone cannot make a worker eligible.

Pass `autoRouting` to `createServer` or `startServer` with the loopback `bridgeUrl`, an independent `evaluations` reader and either the server's `providerRegistry` or a trusted `library` configuration. The [synthetic integration test](node/test/autoRouting.test.js) is an executable host example.

- A library host supplies `evaluate`, `instanceId`, `sponsor`, `readAdmission` and `verifyBaseline`. Its evaluator maps each complete catalog entry to an independently tested deployment descriptor. A signed admission binds the endpoint revision, model revision, capabilities, rates, baseline and sponsor. Catalog metadata is an additional constraint. Library adapters default to external. Local privileges require a separately pinned adapter in a host registry.
- The signed evaluation reader receives the task, provider, model, descriptor digest and baseline digest. A test-only `assess` callback can supply simulated results for mock workers. API workers always require signed observations.
- The Rust rule engine requires all six inputs. Admission and task checks must pass, rates and remaining spend must fit, context must suffice and disclosure must be permitted. The host ranks the surviving workers by local preference and then the chosen priority. Balanced prefers meeting the response target, then accuracy. The target is a preference. Quality ties for capture use record quality. Costs use a byte-based input estimate and 512 output tokens. The monthly reservation is deliberately larger, using the entire verified combined context at the higher rate rounded up to a whole millionth of a dollar. Missing or invalid usage and failed calls retain the reservation. UTC calendar months are independent. This is a token budget, excluding taxes, other service fees and direct manual use.
- The generic host ranks capture, interpretation, correction, retrieval, reasoning, chat, drafting and summarisation independently. The public chat route uses the chat task. The controlled memory listener determines its own drafting or summarisation task from the checked command. It rechecks grants immediately before dispatch and keeps direct recall local. No client chooses its own release policy. Only one worker receives data. No second worker is tried after dispatch.
- A production evaluation service, paid benchmarks, provider-specific tariff adapters and formal deployment approval are outside this local trial. Use only synthetic inputs in a disposable project.

### Independent evaluation and provider availability

The [evaluation host](node/src/liveEvaluation.js) sends only generated probes. Keep its private key separate from both the chat service and the vault sponsor. The following are two different host configurations. All variables representing keys, custody, registry inputs and context limits come from the trusted deployment. Never accept them from the chat request.

```js
// Evaluation host. The selected deployment already passed a separate signed baseline.
const registry = await store.registry(library);
const { record, report } = await measureWorker({
  registry, providerId, modelId, task, context, privateKey: evaluatorSigningKey,
});
await custody.replace(record.data.target, record);
```

The example allows zero cost. The evaluator checks the current model listing and refuses a priced deployment unless the host explicitly supplies an `allowance` in millionths of USD for this one trial. The bound charges every probe at the higher rate for the entire host-verified context. These evaluation calls are separate from the automatic chat budget. Keep failed results as the current result as well as in history. If setup fails, retire any prior result pending recheck. Do not search backward for a passing run.

```js
// Chat host. Only the public evaluation key and latest record reader are present.
const autoRouting = {
  policy, bridgeUrl, library,
  remoteGrants: [], // No remote inference until the host supplies permission.
  evaluations: { publicKey: pinnedEvaluatorKey, read: target => custody.current(target) },
};
```

The host controls `remoteGrants` outside the chat request and preferences UI. Each entry binds `task`, `instanceId`, `sponsorId`, `providerId`, `modelId`, `descriptorDigest`, `baselineDigest` and an integer UTC expiry in milliseconds named `expiresAt`. Require exactly one matching permission, including at submission and on return. An approved worker still needs its own current evaluation. Revoke a grant by removing it from the host's list. A manual id stays explicit. Connecting without one registers a library. Candidate nominations can inform the trusted host's evaluation queue and confer no permissions.

A signed record covers one task, assistant instance, sponsor, deployment, baseline, context limit, challenge seed, issue time and six individual observations. The reader verifies the signature and recomputes results at ranking and before dispatch. It rejects future dates and expires results after 24 hours. The worker must return its exact identifier and all six answers, including both required silences. Compare case-insensitively after trimming whitespace. The worst observed latency enters ranking. Capture has no live suite yet. One-word label and summary checks are deliberately narrow. They do not measure complete writing performance or evidence maturation. The ledger stores the evaluation digest and leaves the capture grade empty.

Automatic API routes request `GET /models` before submission without including the prompt. A missing worker, unreachable endpoint or changed library rate or context excludes that option. The next choice must qualify independently and, for controlled memory, have its own grant for that source. Only a static loopback endpoint may use signed metadata when the catalog omits pricing or context. Malformed prices cannot establish a free route. An endpoint without the listing cannot participate in automatic switching. Explicit manual choices never switch. After a failed submission the host keeps the reservation, stops that turn and skips the affected deployment for 60 seconds in that server process. No automatic replay occurs.

### Personal details

The provider boundary uses a new in-memory HMAC-SHA256 key per call. Repeated values have the same token within a call. Only tokens from that request can be rebuilt locally. Unknown tokens stay masked. The standalone vault still supports deterministic local mappings. Provider calls never consult its historical map. Detection includes email, common telephone formats, selected secret patterns and terms registered on the host, including in nested retry feedback.

Masked email and phone tokens can reach an eligible external automatic chat worker only with the separate contact option enabled. Local-only policy, explicit privacy instructions, detected secrets, protected terms and controlled memory restrictions still apply. Manual external providers retain automatic masking by default. **Details** shows masking, rebuilding and skipped choices when applicable. Free text may identify people even after masking. Keep sensitive material local.
