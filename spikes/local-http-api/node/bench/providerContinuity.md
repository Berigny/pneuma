# Ordinary chat provider continuity benchmark

Run this with synthetic data in a dedicated Node process on a host with the
Node spike's existing dependencies and a built bridge that implements
`chat-session/2`. The harness creates a temporary vault and opens it with
the default `startServer` path. It stops and restarts the bridge and server
twice, keeping the vault, keys and conversation label. Each reopen checks the
verified recent pairs against captured prompts and replies.

```js
import { runProviderContinuity } from './bench/providerContinuity.mjs';

const report = await runProviderContinuity({
  bridgeExecutable: process.env.PNEUMA_VERIFIED_BRIDGE,
  createWorkers: () => [makeLocalWorkerA(), makeLocalWorkerB()],
  timeoutMs: 120_000,
});
process.stdout.write(JSON.stringify(report, null, 2) + '\n');
```

`createWorkers` can be async and runs once per phase. It returns two fresh
stateless adapter objects with distinct and stable `id` values, a `kind`,
and `complete(opaqueSession, state)` returning `{ text }`. For real local
workers supply an explicit loopback `baseUrl` and configure fixed deployment
IDs in the adapters. Use adapters without credentials or private configuration.
For scripted tests, `kind: 'mock'` models local context and an API adapter
without a URL exercises refusal of ungranted external release. The harness rejects provided
non-loopback URLs. Injected adapters are trusted code and are responsible for
limiting their own I/O and timeouts. The benchmark uses its own provider
aliases. It temporarily redirects application settings and restores the
environment before returning. Run only one benchmark per process.

The `provider-continuity/1` report separates these rows and counts.

- `worker` checks initial recall, retention after switching to B, a
  correction, an absent report, and retention and withdrawal on returning
  to A. It keeps each original HTTP reply, raw worker reply, recipient
  alias, prompt fields and capture IDs. Scoring trims and case-folds the
  one-word response. A supported value scores `supported-answer`.
  `HOLD` scores `appropriate-silence` only where the worker had no
  current report. Withholding despite available support scores
  `missed-answer`. Other responses score `wrong-answer`. Report prompts
  that establish or change the scenario are recorded as `primer`.
  A denied release with no worker call scores `release-refused`. Other failed dispatch or capture scores `delivery-error`. A failed primer
  leaves later successful probes unscored because the recorded history
  no longer matches the scenario.
- `direct` checks sealed declarations separately. It records local
  replies, citations, and refusal on a duplicate write. These requests
  are expected to produce zero worker calls. The task-only comparison
  contains no earlier worker context or declaration values.

A run compares one fixed history and one exact-answer protocol. A
loopback endpoint represents its configured adapter. The run gives no
independent proof of the actual backend revision or access beyond that
endpoint. It does not measure long-history retention, free-form response
quality, or a recovery from a lost vault. Raw response text is intended
only for this scripted synthetic benchmark.

```sh
node --test test/providerContinuity.test.js
```

Set `PNEUMA_VERIFIED_BRIDGE` to the executable to run the two scripted
checks. No workers external to the test process or browser processes
participate in these checks.

## Local inference

Set `PNEUMA_VERIFIED_BRIDGE` and supply a trusted local JSON manifest mapping
each of `a`, `b` and `c` to a pair of absolute adapter-module and weights
paths. The adapter exports `open(weights, settings)` with asynchronous
`complete({ system, user })` and `close()` methods. The adapter is executable
code. Use only independently verified offline runtimes that start each
completion without previous context. Keep weights and manifests outside the
repository. The loopback wrapper does not sandbox an adapter.

~~~sh
node bench/liveContinuity.mjs /path/to/local.json /new/ab.json ab ordinary
node bench/liveContinuity.mjs /path/to/local.json /new/reports-ab.json ab reports
~~~

Repeat with `bc` and `ca` using fresh output paths. Both frames run the same
fixed scenario. The second omits earlier assistant messages and the ordinary
prompt wrapper. Each run switches back to the first adapter after a second
restart of both application processes. The inference hosts stay running.
Exact answers and source delivery measure different things. The two paths
also use different facts. Do not read this as a paired accuracy comparison.
