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

In progress. Not closed: no CI run has passed on it yet.

Built on branch `worktree-agent-a211fe4740304c1c7`, on 2026-12-13:

1. **What was built.** The contract `docs/contracts/similar.md`; the reference `tools/ref/similar.py` and its tests; the generator `tools/make_similar_vectors.py`, writing `spikes/vectors/similar/model.json` (L1-L8) and `ties.json` (L9-L16); and `crates/pneuma-similar`: `Hundredths` and exact `hundredths`, the `SimilarityModel` trait, `TestModel` (64 buckets by SHA-256 of the label `pneuma-similar-test/1`, a zero byte and the word, modulo 64), brute-force `search` with ties by record id and the floor and limit as parameters, `query` with an empty list and a `model-failed` or `model-changed` notice, and in `src/adapter/` `build_beside`, `swap` (one rename of `current`), `open`, `erase` over every index folder, and the float score as hundredths. Nothing in the crate removes a file. It is registered in the workspace, `tools/vectors.toml` and the manifest test.
2. **Readings.** The contract's "Readings" gives ten. The main ones: the test model counts the words of `pneuma-match`'s compare normalisation with no case folded, and the Python reference splits only ASCII text, by UAX #29's ASCII rows, checked against all 477 ASCII lines of `WordBreakTest.txt`, with the words of other text written by hand; a text with no words scores 0; an entry holds at most 2^24 words, so the hundredths stay exact in 128 bits, and the test model refuses more with `too-many-words`; each index lives in `similarity/<model hash>/<generation>/index`, with `current` naming it, and old generations stay until a later step prunes them; the adapter holds both the folder access and the float score. RULE-09-01 asks for the readings in `docs/decisions.md`; that entry is left to the review that closes this ticket.
3. **Mutants, locally.** `cargo mutants -p pneuma-similar`: 179 mutants, 156 caught, 23 unviable, none missed, no timeouts, and no exclusions. An earlier run under heavy load found one test gap (`is_empty`), now killed; the contract's "Mutants" section gives both runs. A local run supports nothing by itself.
4. RULE-09-02's guard was already in `pneuma-scan deps`, with its planted fixture (scan.md, S35); `deps` and `purity` find nothing with the crate in the workspace.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:similar-test-model"
context = "epic-09"
goal = "Give recall a similarity seam with an exact integer test model that no deciding crate can reach, which fails to an empty list and a notice and rebuilds beside the index that serves."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-02-03-reach-and-failure"
says = "No deciding crate reaches pneuma-similar, and failure gives an empty list and a notice."
artifacts = [{ path = "crates/pneuma-scan/src/deps.rs" }, { path = "crates/pneuma-scan/tests/deps.rs" }, { path = "docs/contracts/similar.md", section = "4. Failure" }, { path = "crates/pneuma-similar/src/index.rs" }, { path = "crates/pneuma-similar/tests/folders.rs" }, { path = "spikes/vectors/similar/ties.json" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- deps", by = "local" }, { command = "cargo test --locked -p pneuma-scan --test deps", by = "local" }, { command = "cargo test --locked -p pneuma-similar", by = "local" }]
captured = []

[[claim]]
id = "rule-09-02-vectors-and-ties"
says = "Vectors agree with Python, and ties break by id."
artifacts = [{ path = "docs/contracts/similar.md", section = "3. Search" }, { path = "tools/ref/similar.py" }, { path = "tools/make_similar_vectors.py" }, { path = "spikes/vectors/similar/model.json" }, { path = "spikes/vectors/similar/ties.json" }, { path = "crates/pneuma-similar/src/model.rs" }, { path = "crates/pneuma-similar/src/hundredths.rs" }, { path = "crates/pneuma-similar/tests/vectors.rs" }, { path = "crates/pneuma-similar/tests/props.rs" }]
checks = [{ command = "python3 -B tools/make_similar_vectors.py --check", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }, { command = "cargo test --locked -p pneuma-similar", by = "local" }]
captured = []

[[claim]]
id = "rule-09-03-beside-and-swap"
says = "A new index is built beside the old one and swapped in."
artifacts = [{ path = "docs/contracts/similar.md", section = "5. Folders" }, { path = "crates/pneuma-similar/src/adapter/disk.rs" }, { path = "crates/pneuma-similar/src/folder.rs" }, { path = "crates/pneuma-similar/tests/folders.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-similar --test folders", by = "local" }]
captured = []

[[claim]]
id = "rule-09-01-close"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/similar.md", section = "Mutants" }, { path = ".cargo/mutants.toml" }]
checks = [{ command = "cargo mutants -p pneuma-similar", by = "local" }]
captured = []
```
