# E67-T02 · Verification across one turn

## Method

The existing chat harness captures two local 128-exchange histories into separate throwaway vaults. One has a prompt that states two tags, two independent prompts with one tag each, and loading-ramp filler. The second has twelve distinct prompt records for each of two tags. All replies are scripted acknowledgements. Questions take only topic words. Each comparison keeps the cut, time, caller, indexes and recall rules fixed.

The combined arm sends the joined words through one paired lookup. The separate arm does one paired lookup per topic. The shared arm makes the same per-topic calls and shares only the verification verdicts within that read. All three use one text-open cache for eligible prompt excerpts during assembly. That cache and the verification cache are dropped with the read.

The count comes from the verifier interface. Distinct check identifiers include every attempted record. Returned identifier counts include any paired reply, attached prompt, siblings and standalone prompt. The quote packet is scored separately by exact ordered text, source, turn and grade. Successful separate and shared reads must match in full, including the order within each lookup and abstention reasons. A combined lookup has its own order and cap, so the small comparisons check its unique identifier set and ordered quote packet.

## Checks and evidence

Each compact read quoted identical evidence in topic order, with the expected original prompt identifiers. There were zero negative or errored verification results in these reads. The fixture's returned pairs were standalone prompts.

| Profile | Check calls combined / separate / shared | Distinct check IDs per arm | Returned ID entries combined / separate / shared | Distinct returned IDs per arm | Quotes / text bytes per arm |
|---|---:|---:|---:|---:|---:|
| Overlap | 1 / 2 / 1 | 1 | 1 / 2 / 2 | 1 | 2 / 39 |
| Disjoint | 2 / 2 / 2 | 2 | 2 / 2 / 2 | 2 | 2 / 39 |
| Mixed | 3 / 4 / 3 | 3 | 3 / 4 / 4 | 3 | 4 / 78 |

Sharing saved one check in each profile with overlap and zero on disjoint sources. The combined arm made the same number of checks as sharing on those profiles. In the wider history, the union hit the 20-pair limit and emitted zero quotes. Each separate lookup returned 12 pairs and the read emitted both quotes. Check calls were 20 combined, 24 separate and 24 shared. The omitted checks in the combined arm accompany lost coverage.

The invalid-limit request refused with zero attempts in every mode. An injected error took two attempts and produced one error and no result packet per mode. The separate and shared arms had already verified the first topic's prompt. The lagging-index case refused with zero attempts. After withdrawal the overlapping reads made 1 / 2 / 1 checks and returned 1 / 2 / 2 entries of the live prompt alone. They emitted zero quotes, and a separate unrelated lookup still emitted its quote.

## Timing

Each mode had 21 reads per profile on the same local Windows release build. Arm order rotated each round. Retrieval times include lookup, verification and quote assembly. The response time measures local joining of the selected text only. Capture, raw identifier tracing and network and provider time lie outside both timings. No timing threshold is asserted.

| Profile | Combined retrieval ms | Separate retrieval ms | Shared retrieval ms | Local response µs combined / separate / shared |
|---|---:|---:|---:|---|
| Overlap | 0.768 / 1.466 | 1.300 / 2.457 | 0.915 / 1.419 | 0.8 / 0.9 · 0.8 / 0.8 · 0.8 / 0.9 |
| Disjoint | 1.663 / 3.886 | 2.065 / 2.730 | 1.808 / 3.186 | 0.8 / 0.9 · 0.8 / 1.0 · 0.8 / 1.0 |
| Mixed | 2.646 / 3.730 | 2.921 / 7.435 | 2.660 / 3.980 | 1.0 / 1.1 · 1.1 / 1.2 · 1.1 / 1.2 |

Cells are median / p95. The disjoint arm's check counts are identical despite the timing variation. These are repeated reads on the same small set of sources.

## Read boundary

The prepared vault's last fact, both indexes and the fold must name the same position at entry. The comparison borrows one locally owned vault, index pair and fold for all lookups. It runs synchronously at one timestamp and scope. The module neither writes during that borrow nor passes the verification cache through a response callback. A lagging prompt index stops the read before verification. An invalid query limit is a typed refusal, and an injected source failure aborts the whole read even if another lookup was already successful.

The Rust borrow excludes mutation through this harness instance. A same-position comparison cannot establish that files or keys stay unchanged under a second writer or an external change. Sharing is supported only in this single-owner experimental read. The withdrawal test runs at a new position and rebuilds the per-read state. The reply still verifies as stored bytes, and its withdrawal still removes the quote from all three arms. A quote from another exchange survives. This separates current authority from a previous successful check.

## Reproduce

```sh
cargo test --release --offline --locked --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat -- --nocapture --test-threads=1
```

- `harness::chat::turns::long_turn_overlap_disjoint_and_mixed_compare_actual_checks`
- `harness::chat::turns::combined_lookup_can_fill_its_one_cap_while_separate_topics_fit`
- `harness::chat::turns::refusal_and_failed_check_return_no_partial_packet`
- `harness::chat::turns::withdrawal_between_reads_changes_authority_for_all_arms`
- `harness::chat::turns::a_lagging_prompt_index_refuses_before_any_source_check`

This is the Rust tag lookup trial. It uses an in-memory ledger, one author of synthetic fixtures and a fixed short vocabulary. The local response has no language generation. The timings do not estimate end-to-end chat latency or the frequency of overlap. The independent history and scoring runs are separate.
