# E94 independent holdouts and first-round review

The review started at integration head `6a7b6d0`, with working changes in the T01, T02 and T07 paths. The fixture oracle was authored before reading the T03 and T04 implementations. The JSON uses synthetic IDs throughout and has no dependency on the T03 or T04 implementation.

## Holdout inputs

[holdouts.json](holdouts.json) contains six erasure cases and seven subject queries. The independently supplied UTF-8 LF fixture had SHA-256 `3c32cb79d3174f4588ea14b6af2aaee1b59d1addeb92afe2117df277b75b7965`. Integration removed one final blank line to satisfy the whitespace check. The checked-in SHA-256 is `4a63d99e9ccd2284cc25e3f5adf1c316ffe8406b82e5b26c493e8a9842f0c3fc`. Appending one LF reproduces the original hash. The parsed objects are identical.

- **Erasure.** Replay the labelled history, cut `erased_ids`, and compare the surviving released claim IDs to `unrelated_ids` in the shadow result. `affected_ids` names claims whose evaluation still depends on the cut. `never_return_ids` also includes the earlier superseded version in the correction case. `body_sources` names an explicitly shared body. `unknown_scope_ids` marks a scope whose dependency boundary cannot be reconstructed. Use the same expectations after restart and when opening a stale backup against the later witness. Test the live route separately with its existing conservative refusal.
- **Subject overlap.** Preserve the raw `candidate_ids` ordering as the control input. `mode_ids` labels synthetic shared modes. `eligible_ids` gives the exact scoped evidence chain, `answer_ids` names the supported answer, and `citation_ids` gives its chain in order. Empty answers require silence. `form_id` labels wording classes for the runner. The role case puts its answer seventh in the raw input to expose truncation before eligibility. Apply the same cases to both readers and compare first supported hit, top six, answer release and citation order.

I checked JSON parsing, unique case and claim IDs, the erasure survivor partitions, subject and candidate references, and ordered citation references. The fixtures still need the independent shadow and reader runs.

## Review findings

1. **T07 delete guard.** The new disk test file placed its scratch-folder cleanup in a top-level `Drop` implementation without an inner test attribute. The parent module's `#[cfg(test)]` does not exempt a separate file in the delete guard. A file-level `#![cfg(test)]` above the implementation gives the guard the test range it requires. [Cleanup](../../../../crates/pneuma-similar/src/adapter/disk/tests.rs#L30) · [Delete guard](../../../../crates/pneuma-scan/src/deletes.rs#L26)
2. **T07 first publication.** Build creates the similarity root when needed through `create_dir_all`, then flushes the generation, model directory and similarity root. A newly created root still needs its directory entry persisted in its parent. Either require a previously durable root or account for any parent entries the build creates. The existing scratch tests pass the pre-existing root and exercise errors at the explicit barriers. [Build](../../../../crates/pneuma-similar/src/adapter/disk.rs#L146)
3. **T07 interrupted erasure.** The injected cut before the serving generation's rename permits a fresh open to see the target until erasure retries. The new test explicitly checks that intermediate state. Before adapter use, the caller needs to keep reads closed across an unfinished erase and complete recovery before reopening. The existing adapter allows an already-open reader to keep a complete copy. [Cut test](../../../../crates/pneuma-similar/src/adapter/disk/tests.rs#L120) · [Adapter contract](../../../../docs/contracts/similar.md#53-erasure)
4. **T02 capture timing cohort.** The capture sample list sits outside the size loop. The larger row reports a cumulative distribution containing the earlier size's writes. Label it cumulative, or take only the new observations when comparing per-size write latency. The restart timing has its own per-size observations. [Capture driver](../../../../spikes/local-http-api/src/verified_use/application_scale.rs#L76)

The T01 changes reviewed were test-only. The Windows run passed eight walk cases and 13 folder cases with `cargo test --release --locked --offline -p pneuma-walks -p pneuma-similar --test foundation_audit --test folders`.


The three injected directory-cut unit tests passed locally with `cargo test --release --locked --offline -p pneuma-similar --lib adapter::disk::tests`. The independent finite enumeration reproduced 18,278 valid paths, the 74 outward routes before opening checks and the 371 lawful core prefixes with `python -I -B development/tools/foundation_audit.py`.

The T02 probe passed on the small Windows fixture with 64 requested rows and five fresh process restarts. Reproduce with `cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --lib verified_use::application_scale::durable_application_read_probe -- --exact --ignored`. The full scale series, cross-platform durability and independent holdout replay remain unmeasured here.

## Integration response

The adapter test file now identifies its own test range. The first build requires the durable vault parent, flushes it even on a retry and refuses a missing ancestor. A pending `index.next` now blocks open and swap on that generation. Excluding old readers and recovering the whole erasure remains the host's responsibility. Capture timings explicitly cover all writes so far. See the [holdout results and remaining checks](01-integration.md). These follow-up changes still require independent review at the final pin.
