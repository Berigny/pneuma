# E04-T03 · F3.2 pneuma-match part 1: normalisation, witness, citations, words and text view

## Summary

**Role** engineer. **Target** `docs/contracts/match.md` part 1, `tools/ref/match.py`, `tools/ref/unicode/WordBreakTest.txt`, `spikes/vectors/match/` and `crates/pneuma-match`. **Depends on** [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md); inside this plan it is a root task (`no-deps-match-part-one`).

## Tasks

1. Keep Unicode's `WordBreakTest.txt` for 17.0.0 byte for byte, and convert it to `word-break.json`.
2. Write the normalisation, witness, citation and text-view references and vectors: `words.json`, `normalise.json`, `witness.json`, `citations.json` and `text-view.json`.
3. Write `pneuma-match` with `unicode-segmentation` at `=1.13.3`, `enum Form { Text, Json }` and `text_view`, which takes JSON string values only, unescaped, in document order.
4. Assert `UNICODE_VERSION`, and refuse std's Unicode predicates through `clippy.toml`.
5. Add the golden counts (9, 4, 5, 8, 9, 1, 2 for the seven phrases of foundation 5.6) and the properties: normalise is idempotent, and word counts add across a boundary split.

## Acceptance criteria

- [ ] RULE-04-03. Every WordBreakTest case passes. The golden counts and text-view vectors hold.
- [ ] RULE-04-03. The Unicode version is asserted. std's Unicode predicates are refused by lint.
- [ ] RULE-04-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_match_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_match.py
cargo test --locked -p pneuma-match
python3 -B tools/hand_mutants.py matching
cargo mutants -p pneuma-match
```

## Notes

Step F3.2 in [foundation-steps.json](../../../../docs/foundation-steps.json) and foundation [5.6](../../../../docs/foundation.md#56-pneuma-match). The [match crate contract](../../../../docs/contracts/match.md), sections 1 to 6, gives part 1.

The crate's Unicode version is 17.0.0, the segmenter's; std's tables on the pinned toolchain are 18.0.0's and play no part ([match.md 1.1](../../../../docs/contracts/match.md#11-the-unicode-version)).

Question 8's quote and witness normalisation is the default taken at F1.5 ([decisions](../../../../docs/decisions.md#defaults-taken-1)).

## Result

Open. Committed at `30043cb`, `eec7b3a` and `cc5c358`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to this step, `6975414`, `b7570b6` and `5399a6c`, recorded in match.md by `10b6869`, are committed on main but not yet pushed.

The review's fixes, `3475f75`, `7b5c110`, `e88eb98` and `1ae8ad4`, are recorded in the match crate contract by `0e13e02`, and the recheck's fix, `1d8d4d5` and `d22dffe`, by `8069dc8`. match.md records the local checks of F3.2 and the review: the generator wrote 2,144 cases in six files and the crate read them all; `tools/hand_mutants.py matching` killed all eight entries; cargo-mutants over `pneuma-match` found 180 mutants, 176 caught, 4 unviable and none missed; the vector, contract and property tests also passed under Rust 1.89.0. The milestone review's fixes added three U13 cases and three hand mutants, so match.md now records 2,147 cases and eleven hand mutants, the last three killed on 2026-12-08.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:match-part-one"
context = "epic-04"
goal = "pneuma-match part 1 passes every WordBreakTest case at the pinned Unicode version."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-04-03-word-break"
says = "Every WordBreakTest case passes. The golden counts and text-view vectors hold."
artifacts = [{ path = "crates/pneuma-match/tests/vectors.rs", sha256 = "120ca7b65a0d8a9f592f2950aabf3b3da7a5aa46868a39356a634203ff82165c" }, { path = "tools/make_match_vectors.py", sha256 = "dc087d4e6a75d8a0551bed2156bec4da57b860ab12d321793d5259991f6707d0" }, { path = "docs/contracts/match.md", section = "1. Words", sha256 = "c445788928e168a8b6b0c57d7d9edced0905ce2ab3f78a9176b5080e00663a72" }]
checks = [{ command = "python3 -B tools/make_match_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_match.py", by = "local" }, { command = "cargo test --locked -p pneuma-match", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-04-03-unicode-version"
says = "The Unicode version is asserted. std's Unicode predicates are refused by lint."
artifacts = [{ path = "crates/pneuma-match/tests/contract.rs", sha256 = "405b003cb85252e02ffe17aad5879a76a297c7d4027f17573718718c6d91f198" }, { path = "crates/pneuma-match/tests/lint.rs", sha256 = "a8ebd72f2b3d4f96f710c583ecc70f745d12b0ae206f1c59897a0c00e5f9218e" }, { path = "docs/contracts/match.md", section = "6. std's Unicode predicates and the version", sha256 = "62c2fa4e5b7a9811d4a20bd44633614075016198cf4f5eff6bc68f923fcb3cdb" }]
checks = [{ command = "cargo test --locked -p pneuma-match", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-04-01-mutants"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/match.md", section = "cargo-mutants", sha256 = "b1bd6e17a3482c90bcf34c6ef72f8654e4ab5cb9ce3b2007520679670c38bfb2" }]
checks = [{ command = "python3 -B tools/hand_mutants.py matching", by = "local" }, { command = "cargo mutants -p pneuma-match", by = "local" }]
captured = []
```
