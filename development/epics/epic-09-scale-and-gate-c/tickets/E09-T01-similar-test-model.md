# E09-T01 · F6.1 pneuma-similar with the integer test model

## Summary

**Role** engineer. **Target** `docs/contracts/similar.md`, `tools/ref/similar.py`, `spikes/vectors/similar/` (`model.json`, `ties.json`) and `crates/pneuma-similar`. **Depends on** [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md).

## Tasks

1. Write the similar crate contract, and the Python reference of the integer test model.
2. Build `Hundredths`, the `SimilarityModel` trait and `TestModel`: 64 buckets by SHA-256 of a fixed label and the word, with exact hundredths.
3. Build brute-force search with ties by id, and the floor and limit as parameters.
4. Return an empty list and a notice when the model fails. Build beside and swap, and add `drop_record`. Keep floats in the adapter module only.
5. Write the vectors, and test identical lists across two runs, a failing model, a rebuild while serving and erasure removing entries in every folder.

## Acceptance criteria

- [ ] RULE-09-02 and RULE-09-03. No deciding crate reaches pneuma-similar, and failure gives an empty list and a notice.
- [ ] RULE-09-02. Vectors agree with Python, and ties break by id.
- [ ] RULE-09-03. A new index is built beside the old one and swapped in.
- [ ] RULE-09-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_similar_vectors.py --check
cargo test --locked -p pneuma-similar
cargo run --locked -p pneuma-scan -- deps
cargo mutants -p pneuma-similar
```

## Notes

Step F6.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-similar`](../../../../docs/foundation.md#pneuma-similar-f6), and "Similar" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify).

F6.1 needs only F3.2 ([E04-T03](../../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)), and foundation 7.1 lets it run beside F5. Handoffs are whole-epic, so the plan waits for E04-T99 ([finding 02](../findings/02-early-start.md)).

The test model stays the correctness model. The real similarity model, its runtime and its timings are deferred ([foundation 11](../../../../docs/foundation.md#11-deferred)) to [Epic 21](../../epic-21-model-and-quote-limits/README.md) and [Epic 28](../../epic-28-similarity-runtime/README.md).

## Result

Pending. Ticket verification not run.
