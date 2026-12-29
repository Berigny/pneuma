# Cross-model continuity

An isolated experiment on the shipped chat page. Synthetic, single writer, disposable local vault. No changes to default retrieval, stored formats, provider selection or release rules. Never use a real user's vault or conversations.

- Establish a workstream under A. Switch to B, probe it, revise a fact and a preference, advance the task and introduce disagreement. Close browser, app, reader, provider and bridge. Start a fresh stack on the same vault with C. Switch back to a newly opened A. Each phase must include at least one generated response. Include a one-off fact outside the recent window. Include a changed or withdrawn report ending with a question.
- Use three distinct local weights. Recreate the inference context on every call, including within phases. One shared transcript of scripted inputs and direct, checked replies per scenario. Capture statements without generation. No control reply becomes a source. The provider selector chooses the generator being tested. The visible reply is the direct cited value or a hold. Test whether the selected model can use that same evidence separately. This isolates memory from model compliance. It does not measure autonomous task completion.
- Before capturing each question, rotate the order of four otherwise identical requests. Supply only the checked structured assertion or no evidence, the previous six pairs, those pairs plus ordinary top-six bridge recall, or every prior pair. Preserve speaker labels. Reconstruct controls from the vault and cross-check all IDs. Verify the ordered prompt cut separately for the reader. Do not send previous replies to the checked model. No gold values, later turns or prior model state in a request.
- Score trimmed exact values and explicit UNKNOWN on holds against fixed keys after generation. Report secondary sensitivity to case, paired straight quotes and a terminal full stop after observing formatting variants on the separate smoke test. Count wrong answers, misses and false answers on holds separately. Direct delivery also requires the exact source and quote. Check the actual source drawer. Retain raw inputs, outputs, arm order, elapsed generation time and UTF-8 context bytes locally outside the repository. Distinguish appropriate silence from an unsupported guess even if the page held. Refuse incomplete replays or mismatched citations.
- Compare the bounded prior-request change with the frozen E74 combined reader on all historical panels, including rare probes. These are development results. Require original evidence, preserve corrections and keep potential withdrawals and unfamiliar assertions. An unsafe release defeats promotion. Never infer general safety from a small script.

## Follow-up with model-dependent display

Keep both direct runs unchanged. Replay the standard script in a separate vault and let the selected model determine whether a reply reaches the page. Show only an exact match to the independently verified value, allowing surrounding whitespace or a single pair of double quotes. Keep the citation from the reader. Otherwise withhold the response, with no direct fallback. Use the same four requests and report this separate replay on its own transcript.

## Review

Report each scenario and phase, changed values, disagreements, rare-source distance and failure classes. No promotion, durable index or evidence-format change is authorised.

## Reproduce

Build the local bridge with `cargo build --release --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml`. Install the existing browser runner with `npm ci --ignore-scripts` in `spikes/local-http-api/node`. Use a local Chromium installation supported by that runner. Set `PNEUMA_BROWSER` to the installed channel if needed. Use three trusted, local-only inference adapters with the interface in `generate.mjs`. Each must create fresh context per call, reject oversized frames and run offline. The manifest is a JSON object mapping each of `a`, `b`, `c` to an array of two absolute paths, first the entry module and then local weights. Keep it and all outputs outside the checkout.

```sh
python3 -I -B -X utf8 spikes/blind-recall/neutral.py
python3 -I -B -X utf8 spikes/blind-recall/crossover.py "$BRIDGE" "$MANIFEST" "$PAIRED"
python3 -I -B -X utf8 spikes/blind-recall/crossover.py --score "$PAIRED"
python3 -I -B -X utf8 spikes/blind-recall/crossover.py --live "$BRIDGE" "$MANIFEST" "$LIVE"
python3 -I -B -X utf8 spikes/blind-recall/crossover.py --score --live "$LIVE"
```

Use fresh output paths. The browser runner owns both stages. The temporary vault and keys survive the first process exit only. On reopening, the worker rechecks the old receipts before accepting any new turns. Once a new pair exists, an explicit `restart_after` names the final old reply. The trial bridge checks each complete session against its own log boundary at startup. The default read still rejects mixed sessions. This isolated mechanism assumes a trusted single writer and is unsuitable for joining user sessions.

The artefacts retain the system instruction, exact question, context, reply, timing, receipts, citations and displayed output. The user frame is reconstructed by `switch_chat.frame`. Rescoring verifies prompt order, distinct receipts, all four contexts against the preceding transcript and recorded hit IDs, and source spans. It cannot authenticate a replaced archive or reproduce a vault once destroyed. Keep local checks and digests separate from CI captures.
