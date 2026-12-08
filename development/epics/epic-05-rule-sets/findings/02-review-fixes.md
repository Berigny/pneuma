# Finding 02 · The review of F3.3a to F3.3f is recorded in the decide contract

- **Kind** Fact from the decide crate contract's record of the review.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E05-T01 to E05-T06 and CLAIM-05-01.

## What was checked

- `git log a1369a6^..6efd922` in this worktree, with `f8e8d4c`, which records the fixes as checked.
- [docs/contracts/decide.md](../../../../docs/contracts/decide.md), "How this was checked": the review of F3.3a to F3.3f (2026-12-07) and the recheck of those fixes.

## What was found

| Fix | How it was checked |
|---|---|
| The batch orders follow foundation 2.5's counts (`a1369a6`) | `test_batch_orders_follow_foundation_2_5`, which fails with the fix undone. |
| Cases a builder or decision could drop: W1-durable-maker, L7-unknown-place-includes-kind, N3-model-written-beside-joint-use and N3-model-written-kinds | Each fails on a builder or decision that drops what it shows. |
| A seq is at most 2^53 - 1 (reading 72) | `SeqRangeTest` and five out-of-range cases. |
| D1's split: the run tests compare only what a set decides (`a13857d`) | The two another-session hand mutants, each now killed by P7-after-claim's run, and `a_limit_raised_leaves_every_case_running_as_its_vector_says`, which fails if a run test compares the hash again. |
| One record per place run, and at most 256 model claims a record (reading 73) | `ModelClaimsTest` and P11-bad-input-model-claims. |
| Joint uses and shared kinds of the proposed pairs only (readings 59 and 60) | Three `LinksFactsTest` tests, with all 19 links hand mutants still killed. |
| The recheck: a copy group's size (reading 74) | `CopyGroupTest` and V11-bad-input-copy-many fail on a builder without the bound. The vectors were unchanged by the builder's new pair and repeat search. |

## Consequence

Each fix was checked by undoing it, and the recheck closed the copy-group bound. The F3 milestone review is separate and still pending.
