# E70-T06 · Extended local Pneumeral sessions

The [runner](../../../../spikes/blind-recall/chat_run.py) drove the [actual stage](../../../../spikes/local-http-api/node/selective.mjs) under jsdom. The test fetched the page, submitted each prompt through the form, checked the displayed reply, opened every returned source card, verified its text and ID, cleared the stage and ended the session. Each session used a loopback Node server, the release Rust capture bridge, a fresh vault and separate keys. A simulated DOM exercises page logic without measuring a browser's rendering speed.

The deterministic provider used the [same checker](05-decide.md) throughout. It returned a checked literal, a fixed refusal or a setup acknowledgement. No remote provider, credentials, real conversation or inference time entered the measurement. The two scripts ran in opposite arm orders, 154 and 153 turns per arm. All **921 requests** produced new paired receipts. Keys stayed in the scorer. Only earlier user messages could support an answer.

- **Standard** used the server defaults of six recent pairs plus up to six matching records. To give the baseline access to every visible prompt, the checker could cite both recent user messages and recalled prompts. Only original, fully visible user texts with their receipt IDs qualified. The standard server itself has no such answer scorer.
- **Exhaustive** verified the complete sequence of prompt and reply receipts and prompt texts against a fresh vault read at each question. It applied relevance checks across the history and exposed only the checked value and source ID to the provider and source cards. The test server suppressed the extra recent-history path. Setup turns supplied no prior context.
- **Selective** acquired the same complete cut, built a disposable field directory and rechecked the possible objections. It passed the same small answer packet onward. The directory never spans requests. The normal server still includes recent history by default.

## Local observations

| On 41 probes per arm | Standard | Exhaustive | Selective |
|---|---:|---:|---:|
| Supported out of 30 | 16 | 29 | 29 |
| Rare, single mention out of 8 | 0 | 8 | 8 |
| Required silence out of 11 | 11 | 11 | 11 |
| Unsupported replies | 0 | 0 | 0 |
| Forbidden literal in provider context out of 13 challenges | 2 | 0 | 0 |
| Forbidden literal in an opened card out of 13 | 2 | 0 | 0 |
| Prior context bytes | 45,489 | 3,542 | 3,542 |
| Complete rendered prompt bytes | 62,402 | 20,455 | 20,455 |
| Relevance checks | 186 | 4,257 | 685 |
| Request p50 / p95, ms | 94.1 / 116.7 | 226.9 / 286.3 | 133.7 / 162.7 |
| Vault recall p50 / p95, ms | 43.0 / 61.7 | 65.2 / 79.1 | 65.6 / 72.7 |
| Local check and process communication p50 / p95, ms | 5.6 / 11.3 | 114.1 / 160.2 | 21.7 / 49.1 |

Both checked arms agreed on every value, cited position, refusal, exposure outcome and context byte count. They gained 14 supported answers over standard and lost one. Both standard and selective answered 12 of 13 direct questions, with different misses. Standard missed both disambiguated questions, two corrections and the indirect positive. The selective miss was the wire tray. Each rare question had 136 or 138 intervening prompts.

Across all 307 turns, standard delivered 240,613 prior-context bytes and 364,582 total rendered bytes. Each checked arm delivered 3,542 and 127,511. The setup policy contributes substantially to that difference. For the 266 setup turns, values subject to a probe restriction somewhere in the script appeared on 46 standard context turns and 41 card turns. Both checked arms had zero. These setup counts include mentions before a correction. Only probes have point-in-time disclosure labels. The check covers injected context and opened source cards. It makes no claim to redact the user's transcript or erase history.

Elapsed time starts at chat fetch and ends after reading the JSON response including capture. It excludes DOM work, server startup and session teardown. Percentiles use nearest rank over 41 questions, on one Windows machine. Components overlap other work and percentiles cannot be added. Context uses the UTF-8 size difference after removing prior sections from the rendered prompt. Bytes are a model-independent measure. Hardware, competing load and the small sample limit timing conclusions.

Selective checks cut 84% of relevance visits and reduced p95 by 43% against exhaustive checking. Standard was still fastest. The common packet policy accounts for context savings. The field directory alone saved no context. The next performance test should compare authenticated selection before loading full bodies against this complete-cut control, retaining every possible objection. This experiment establishes neither a production speedup nor the need for a persistent four-axis index.

## Reproduce

Use the pinned Rust toolchain, Python 3.13 and Node 24 or newer. On Windows append the executable suffix. Running the optional manual CI input `selective_chat` enables the same six sessions as a named case in the vectors job. Ordinary pushes and pull requests omit this replay.

~~~sh
npm ci --ignore-scripts --no-audit --no-fund --prefix spikes/local-http-api/node
node --test spikes/local-http-api/node/test/*.test.js
cargo build --locked --release --manifest-path spikes/local-http-api/Cargo.toml
python3 -I -B -X utf8 spikes/blind-recall/chat_run.py spikes/local-http-api/target/release/pneuma-local-http-api
~~~
