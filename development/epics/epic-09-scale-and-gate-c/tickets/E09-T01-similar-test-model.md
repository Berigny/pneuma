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

- [x] RULE-09-02 and RULE-09-03. No deciding crate reaches pneuma-similar, and failure gives an empty list and a notice.
- [x] RULE-09-02. Vectors agree with Python, and ties break by id.
- [x] RULE-09-03. A new index is built beside the old one and swapped in.
- [x] RULE-09-01. Zero unexplained mutants, and CI is green.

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

**Closed on 2026-12-13.** Merged in `6578d35` from [pull request #3](https://github.com/Berigny/pneuma/pull/3); CI run 49039112990 passed 10 of 10 jobs there, and the record is pinned at that commit, each claim citing the jobs that run its tests. The pull request's `mutants` workflow, run 49031551390 at `626246c`, passed every shard and the hand mutants; every file the claims pin is the same there as at the merge. The checker admits only `ci.yml` jobs until [E42-T13](../../epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md), so it is named here. The readings are recorded in [docs/decisions.md](../../../../docs/decisions.md), 2026-12-13, as RULE-09-01 asks.

Built on branch `worktree-agent-a211fe4740304c1c7`, on 2026-12-13:

1. **What was built.** The contract `docs/contracts/similar.md`; the reference `tools/ref/similar.py` and its tests; the generator `tools/make_similar_vectors.py`, writing `spikes/vectors/similar/model.json` (L1-L8) and `ties.json` (L9-L16); and `crates/pneuma-similar`: `Hundredths` and exact `hundredths`, the `SimilarityModel` trait, `TestModel` (64 buckets by SHA-256 of the label `pneuma-similar-test/1`, a zero byte and the word, modulo 64), brute-force `search` with ties by record id and the floor and limit as parameters, `query` with an empty list and a `model-failed` or `model-changed` notice, and in `src/adapter/` `build_beside`, `swap` (one rename of `current`), `open`, `erase` over every index folder, and the float score as hundredths. Nothing in the crate removes a file. It is registered in the workspace, `tools/vectors.toml` and the manifest test.
2. **Readings.** The contract's "Readings" gives ten. The main ones: the test model counts the words of `pneuma-match`'s compare normalisation with no case folded, and the Python reference splits only ASCII text, by UAX #29's ASCII rows, checked against all 477 ASCII lines of `WordBreakTest.txt`, with the words of other text written by hand; a text with no words scores 0; an entry holds at most 2^24 words, so the hundredths stay exact in 128 bits, and the test model refuses more with `too-many-words`; each index lives in `similarity/<model hash>/<generation>/index`, with `current` naming it, and old generations stay until a later step prunes them; the adapter holds both the folder access and the float score. RULE-09-01 asks for the readings in `docs/decisions.md`; the closing review recorded them there.
3. **Mutants, locally.** `cargo mutants -p pneuma-similar`: 179 mutants, 156 caught, 23 unviable, none missed, no timeouts, and no exclusions. An earlier run under heavy load found one test gap (`is_empty`), now killed; the contract's "Mutants" section gives both runs. A local run supports nothing by itself.
4. RULE-09-02's guard was already in `pneuma-scan deps`, with its planted fixture (scan.md, S35); `deps` and `purity` find nothing with the crate in the workspace.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:similar-test-model"
context = "epic-09"
goal = "Give recall a similarity seam with an exact integer test model that no deciding crate can reach, which fails to an empty list and a notice and rebuilds beside the index that serves."
commit = "6578d356df5e032288e1ac3a1b41c9d3a6db744d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-02-03-reach-and-failure"
says = "No deciding crate reaches pneuma-similar, and failure gives an empty list and a notice."
artifacts = [{ path = "crates/pneuma-scan/src/deps.rs", sha256 = "0270453f3f49fabc3cee23c4e01f32e201cfe05c793a34219130c9d3d95fad0f" }, { path = "crates/pneuma-scan/tests/deps.rs", sha256 = "248976aaf17fdacf8d6936094fdb5261cffd85ae0324540e257989a146f76635" }, { path = "docs/contracts/similar.md", section = "4. Failure", sha256 = "70a5a678295c1d31ac85fe9256d8ed2cb5f6f9ae623d3c27935491e2e5e98b62" }, { path = "crates/pneuma-similar/src/index.rs", sha256 = "d9b8a5c2bedbb484455f8502750ffd2a74098ad5dc289cec6a7d56c326e74abb" }, { path = "crates/pneuma-similar/tests/folders.rs", sha256 = "a6482aeb8b20cbcee84a48552431dfa5c685e376dcc524d1e4947f94f2687e4a" }, { path = "spikes/vectors/similar/ties.json", sha256 = "0768726718a877c56809912036711abd5fce524c9027f40915c3da3a9bc8c429" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- deps", by = "local" }, { command = "cargo test --locked -p pneuma-scan --test deps", by = "local" }, { command = "cargo test --locked -p pneuma-similar", by = "local" }]
captured = [{ run = "49039112990", job = "purity" }, { run = "49039112990", job = "rust" }]

[[claim]]
id = "rule-09-02-vectors-and-ties"
says = "Vectors agree with Python, and ties break by id."
artifacts = [{ path = "docs/contracts/similar.md", section = "3. Search", sha256 = "60946920ab6b5bafb60c11b017f1f9a4338491fb347df460440751df283dfd8b" }, { path = "tools/ref/similar.py", sha256 = "f7b38c4a4bac519799337cb64a34835683f8a643b27f0d2c8a6dff6f205336ef" }, { path = "tools/make_similar_vectors.py", sha256 = "03d7293e06a0e963dd048b17e811878d1a8d75320c33260cdbf36fb05c33909b" }, { path = "spikes/vectors/similar/model.json", sha256 = "dfa080c8c07449d04d7ae9bfd7fc323483ea86d6e0b646c29f18cf43943e582c" }, { path = "spikes/vectors/similar/ties.json", sha256 = "0768726718a877c56809912036711abd5fce524c9027f40915c3da3a9bc8c429" }, { path = "crates/pneuma-similar/src/model.rs", sha256 = "431a4dd8b478e2d5b8e8b9ae7e00374f3977122c8ae97e463f0a2f7362fcb55d" }, { path = "crates/pneuma-similar/src/hundredths.rs", sha256 = "7170e7cd6467d3c3de012d7e9a394cd51586aefb20e3b45ba613ec124c900c9c" }, { path = "crates/pneuma-similar/tests/vectors.rs", sha256 = "f10225326cc1423b25307b2038a4e9e47548a84196d5de6ae4d38158a00d496f" }, { path = "crates/pneuma-similar/tests/props.rs", sha256 = "59ad9bb3a3ae7ba1fd1785387e6bfc93bec110e3c02e8b3a9ea0e07f421e4664" }]
checks = [{ command = "python3 -B tools/make_similar_vectors.py --check", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }, { command = "cargo test --locked -p pneuma-similar", by = "local" }]
captured = [{ run = "49039112990", job = "vectors" }, { run = "49039112990", job = "rust" }]

[[claim]]
id = "rule-09-03-beside-and-swap"
says = "A new index is built beside the old one and swapped in."
artifacts = [{ path = "docs/contracts/similar.md", section = "5. Folders", sha256 = "e656adf8f8f739c71bb919441047e018789e5bbba0f80f0cbe9876fe43f6a1f6" }, { path = "crates/pneuma-similar/src/adapter/disk.rs", sha256 = "85fa59e8bf5d74ca2567457067d997f3d65b19730f5dc71e39415aefb27bc736" }, { path = "crates/pneuma-similar/src/folder.rs", sha256 = "11c7b4273a4bded44b7c7d6ed1122688ff36e23ba401957c3dd16f620d6b0250" }, { path = "crates/pneuma-similar/tests/folders.rs", sha256 = "a6482aeb8b20cbcee84a48552431dfa5c685e376dcc524d1e4947f94f2687e4a" }]
checks = [{ command = "cargo test --locked -p pneuma-similar --test folders", by = "local" }]
captured = [{ run = "49039112990", job = "rust" }]

[[claim]]
id = "rule-09-01-close"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/similar.md", section = "Mutants", sha256 = "2dbe7d3d90a98cf42a24774c2f530be7171a4a59a313254fe4f9a634c283db3f" }, { path = ".cargo/mutants.toml", sha256 = "4427fcc5ac5e0b3bc511a1458e2ae66fa6a595f2cefeeab1c1a3ba895104674c" }]
checks = [{ command = "cargo mutants -p pneuma-similar", by = "local" }]
captured = [{ run = "49039112990", job = "rust" }, { run = "49039112990", job = "vectors" }]
```
