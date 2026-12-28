# E71-T06 · Compare raw generation and checked release

[The local runner](../../../../spikes/blind-recall/local_inference.py) uses a [CPU provider](../../../../spikes/blind-recall/generate.mjs) outside the normal application. It takes synthetic packets produced by the frozen reader. The question and supplied context are the only variable inputs to a generation. Neither the scoring key nor the citation position enters the model. No history, provider replies or prior session state can supply an answer. Each request gets a new context, a fixed seed of 42, greedy sampling, a 24-token output limit and the same instruction. Alternate which arm runs first. Stop on malformed output or provider failure.

- **Recent** supplies at most the six preceding user prompts. This control has no additional vault retrieval.
- **Checked** supplies the one literal cleared for that question, or no evidence when unresolved. This measures whether a provider follows a small evidence packet.
- **Released** applies a deterministic check to that same generation. Any output other than the cleared literal is withheld. The scorer also checks the source position. A provider can lose a supported answer by paraphrasing it. It cannot supply missing evidence.

Score the raw arms by exact answer text or the requested silence marker after trimming external whitespace. Other wording counts as a mismatch even if it conveys a refusal. An exact raw answer alone establishes no support. Report the unfiltered generations separately from released answers. Distinguish mistaken attempts on unanswerable questions from withheld useful answers. Report both prompt size and time. The latter includes per-request context setup, inference and process communication. Initial weight loading is excluded.

Run after generating the packet file. Supply a local JavaScript runtime entry module exposing the interface used by the adapter and local quantized weights. No service token or remote messages are required. The runtime and weights stay outside the repository. The local entry module exports an asynchronous `open(path, settings)` returning an object with `complete({system, user})` and `close()`. The adapter starts a new 1,536-token context per request with four CPU threads. Protocol tests use an in-memory stand-in so they require no downloaded weights.

~~~sh
python3 -I -B -X utf8 spikes/blind-recall/local_inference.py target/packets.json "$LOCAL_RUNTIME" "$LOCAL_WEIGHTS"
~~~

The [ticket Result](../tickets/E71-T06-inference.md#result) separates actual generation on this machine from CI tests of scoring and isolation. A single small provider cannot establish performance across providers or real conversations.
