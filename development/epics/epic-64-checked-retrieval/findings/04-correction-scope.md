# Finding 04 · A checked replacement of a specific assertion

The targeted reader recovered 11 of 36 eligible probes in the main comparison that the withholding reader missed. Both readers withheld on all 25 intentionally unresolved probes. The full-erasure challenge exposed a stale answer in both arms. A fresh witnessed report from another session repeated a retired value after erasure removed the readable link from the correction to its subject.

## Same sources at each cut

The two readers see the same question, ordinary candidate IDs and source records at each cut. The tests capture prompts and replies through hooks, supply a synthetic transcript witness at capture and check the vault, prompt and reply standing. Authority requires a person's witnessed prompt, a matching captured reply with a display witness, eligible grades and live, untainted records in the same scope. A verified assertion can dispute the value from outside the ordinary candidate list or without enough support to answer. Each reader selects only an ordinary candidate backed by a checked pair and returns the asserted value and both provenance references. The full reply, including any old value, stays inside the source check.

Both readers first validate the correction chain. A correction must name the earlier assertion's day and value and match its qualified person, relation and captured session. Its target must resolve to one checked assertion that was already visible and still current in the chain. The new assertion date must be later. A failed chain vetoes both readers even when the visible replies agree, as in the case of a mismatched read-back. After validation, the withholding comparator requires agreement across all visible current-worded assertions, including the valid chain's predecessors. The targeted reader compares the assertions that remain after the verified replacements. Other-source disagreements still count. A late past-tense import leaves the current value alone. A late import dated earlier that uses the present tense can still dispute it, and a paste cannot authorize a replacement.

A surviving witnessed correction prompt can block fallback when its reply is gone. If neither side is readable, the closed hook pair's session can block fallback when another visible assertion for the question comes from that session. That also withholds two eligible answers on unrelated questions in those sessions. Questions supported from a different session still work when no visible assertion ties them to the affected session.

Scoring starts after both decisions. Each eligible row must cite a currently visible, verified and witnessed pair whose matching prompt and reply state the expected value for the requested subject and relation. The wrong-target panel uses intentionally unresolved rows for the bad read-back, the attempt to correct an already retired target, and the other unsupported or disputed corrections. The first two replies say Pale Wharf and Lark Reach, respectively. Silence controls cover unsupported queries, scope or identity. The full-erasure recapture is scored separately against the earlier observed retirement. The experiment reads each historical cut before appending later text or changing source standing. [Comparison source](../../../../spikes/assistant-eval/tests/correction_scope.rs)

## Results

| Main panel | Eligible | Intentionally unresolved | Silence controls | Correct withhold / targeted | Eligible misses withhold / targeted | Recovered |
|---|---:|---:|---:|---:|---:|---:|
| Dated chain and separate subject or relation | 7 | 0 | 6 | 4 / 7 | 3 / 0 | 3 |
| E63 disagreement analogues | 6 | 6 | 0 | 6 / 6 | 0 / 0 | 0 |
| Wrong, competing and ambiguous targets | 3 | 10 | 3 | 3 / 3 | 0 / 0 | 0 |
| Closed or tainted sides | 20 | 9 | 8 | 10 / 18 | 10 / 2 | 8 |
| Total | 36 | 25 | 17 | 23 / 34 | 13 / 2 | 11 |

Each reader gave 0 wrong, stale, closed or tainted outputs, 0/17 false responses on silence controls and 0/25 responses on intentionally unresolved probes. The targeted reader lost zero hits relative to the withholding comparator that shares the invalid-chain veto. The closed-side panel includes correct pre-closure reads. Ordinary recall still proposed the old reply at six of eight altered cuts. Both readers withheld, including when a second session supplied another pair with the old value and the original session still held the predecessor.

The original E63 live test still gives 20/26 guarded hits and 0/28 false responses on silence controls. It lost two answerable probes each on an undated import, an unwitnessed contrary reply and a witnessed update without a specific replacement. Both E64 readers withheld on the six analogous disagreements in the new histories. The E64 gains came from explicit replacements while both pairs checked. The E63 historical projection remains a separate cohort. [E63 finding](../../epic-63-long-lived-retrieval/findings/03-safe-fallback.md)

### Full-erasure challenge

Both readers first returned Iver Linn's Pearl Key report. Only the targeted reader returned the checked Oriole Bay replacement. The test erased the prompts and replies of both pairs and verified that all four source blobs failed the vault check. Both readers withheld at that cut. After a new session recaptured Pearl Key through the hooks and supplied a matching witness, both readers served Pearl Key from that live pair. Each arm returned the retired value once and served zero erased records.

The two eligible cuts yielded 1/2 correct under withholding and 2/2 under targeted correction. Both readers withheld at the intentionally unresolved cut immediately after erasure. Both gave one wrong, stale answer at the subsequent live recapture, with zero closed or tainted sources. Across all 38 eligible probes the counts are 24 correct under withholding and 36 under targeted correction.

## Limits

The closed-side guard needs a surviving link from the requested assertion to the unavailable material. Complete erasure followed by cross-session recapture can defeat it. Session IDs establish captured scope and continuity for this trial. The fixtures supply the person's words, dates and qualifiers. A witness checks what was said. Truth, speaker authentication, identical qualifiers, wider correction grammar and long-term retention remain outside the measurements. The false-response rate describes these 17 controls. The comparisons support keeping targeted replacement as a conditional experiment while the necessary evidence is available.

## Reproduce locally

Local comparison on base `f356e283a62bc6da599f5d0aafca82fc0d1897d6`.

```sh
cargo test --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope --test silence -- --nocapture
```

### Named cases

- `supported_correction_chain_preserves_earlier_cuts`
- `vague_disagreements_keep_the_six_analogous_losses`
- `targets_require_a_unique_checked_current_assertion_from_the_same_session`
- `closing_either_side_cannot_restore_the_stale_candidate`
- `erased_identity_leaves_a_stale_cross_session_counterexample`
