# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The codes-and-walks spike is F0's starting point](01-spike-baseline.md) | Recorded | F0 starts from four tested crates and adds guards, not library code. |
| [02 · Every F0 guard fails its planted fixture](02-guards-on-fixtures.md) | Supported by fixtures | Every guard fails its planted fixture while the repository passes. |
| [03 · CI ran its ten jobs green at 09fab93 and at 7da99aa](03-ci-runs.md) | Run on GitHub Actions | Ten jobs green at `09fab93` and at `7da99aa`; a failing stable job leaves the run passing. |
| [04 · The F0 review's fixes were checked and recorded](04-f0-review.md) | Recorded in the crate contracts | The review's fixes were checked case by case and by cargo-mutants. |
| [05 · Questions 12, 13 and 22 took their defaults, and the licence is Apache-2.0](05-defaults-and-licence.md) | Defaults taken; licence on origin/main only | Questions 12, 13 and 22 took defaults. The Apache-2.0 licence is not yet in this worktree. |

## Resolution order

1. Merge origin/main into the F3 work so that the licence, `bff6b91` and `7da99aa` reach the worktree. This is outside this plan.
2. On the owner's Mac, install Hence, record `hence --version` and run the Epic 01 part of [backfill.md](../../../backfill.md).
3. Validate the plan with `hence plan validate --strict` and check `hence query explain epic-01-closure-ready`.

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of questions 12, 13 and 22 | The owner | An entry in `docs/decisions.md` |
