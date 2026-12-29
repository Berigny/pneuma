# Verified maturation and source proposals

[E80](../../development/epics/epic-80-verified-maturation/README.md) exercises a local text-only chat and a separate blinded source-selection trial. Use scripted conversations in throwaway vaults. Treat all provider responses as untrusted. Keep archives outside the repository.

## Capture

Build the local bridge with `--features trial-read`. Enable `PNEUMA_TRIAL_VERIFIED_USE=1` on the local chat server or pass `verifiedUse: true` to its constructor. The default chat and the ordinary recall route request no credit. For the trial the server reserves a turn before asking for context and gives the bridge its session and turn. The actor retains one return set and issues a random receipt. Only the next actor command can pair that receipt with the same prompt, session and turn. It expires on restart and on intervening commands. Concurrent requests can lose credit. Never accept a supplied list of source ids from the browser or the model.

The capturer reopens the current text scope, rechecks hits and reads the redacted reply from the pending batch. It requires exact displayed bodies after the same trim as recall. A truncated body, duplicate, changed or missing source, screened return, failed scope check or tainted citing session prevents credit. Prompts participate in uniqueness and cannot receive grades. A verified id alone gives link evidence. A quote must match a whole span of at least twelve words after compare normalisation, occur in one returned record and at most two other scope records. The reply check and source verification travel in the reply batch. The existing fold decides what counts and deduplicates by captured session. No caller sets a score. No record format changes.

This conservative trial supports one plain text part, up to 16 returns, 8 KiB per returned body and reply, 4,096 scope bodies and 1 MiB of scope text. A missing scope body including an erasure stops credit for the entire comparison. A search can decline quote credit after 32 matching starts per candidate. A cited id is independently checkable. This full scan is for small controlled projects only. It does not implement unused-return accounting, stable client identity across restarts, durable receipts, or persisted model selection. An application session reopened after process exit gets a new capture session key.

## Trials

The property reader uses the six-domain, fourteen-property synthetic catalogue from E79. These are test domains. They do not define the limits of subjects or change the original capture mode. The property cues describe the object and aspect together. The ledger checks the exact scoped observation and every relevant predecessor. No missing, conflicting, withdrawn or ungrounded value is filled from a nomination. The only admissible suggestion is a single in-range position. Zero means abstain. The direct result is computed before any proposal is parsed.

Use E79 for development. A separate author supplied E80's two fresh splits. Each has 24 positives and eight required holds. Freeze the panel hash before inference. Each source position receives an independent digest from a fixed seed, question number and original position. Sort by digest, then restore the chronological sequence within each identical scoped property. Keep opaque histories intact. The answer, domain, subject names and provider play no part in drawing positions. Every provider sees the same permutations. Score back in original positions, checking exact value offsets. Report changes of choice across permutations separately from aggregate accuracy. The three evaluation repetitions share 32 questions.

The separate parallel-language control uses synthetic book, chapter and verse addresses. It checks two explicit request forms in English, Greek and Hebrew against the same synthetic assertions. It exercises Unicode, address collisions and the distinction between label text and colour. It uses no downloaded passages and tests no general translation capability.

## Reproduction

Run from the repository root. Give each local adapter and weights path in an external JSON manifest keyed by provider alias, using the two-element arrays of the earlier comparison. Use an empty external directory for each fresh comparison. Keep identities, input frames and individual replies. Replay needs no model runtime.

~~~sh
cargo test --locked --release -p pneuma-capture
cargo test --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
# Set PNEUMA_VERIFIED_BRIDGE to the absolute path of the built trial binary.
node --test spikes/local-http-api/node/test/*.test.js
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_*.py' -q
# Repeat for each alias, using the same archive and manifest.
python3 -I -B -X utf8 spikes/blind-recall/order_trial.py <archive> <manifest> <alias>
python3 -I -B -X utf8 spikes/blind-recall/source_choice.py <archive> <alias>
~~~

The hook fixture supplies a prior exchange, the person's project setting, a matching display and a next prompt. The separate two-server test uses the actual chat route with an offline provider and supplies none of those extra observations. Report their scores separately. CI captures and ticket closure require independent checks at the recorded revision.
