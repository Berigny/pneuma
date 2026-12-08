# Finding 04 · The F0 review's fixes were checked and recorded

- **Kind** Fact from the crate contracts' records of the review's fixes.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E01-T99, CLAIM-01-01 and CLAIM-01-04.

## What was checked

- `git log 5ab41ff^..09fab93` in this worktree.
- [docs/contracts/ci.md](../../../../docs/contracts/ci.md), "For the F0 review's fixes, on 2026-12-06".
- [docs/contracts/scan.md](../../../../docs/contracts/scan.md), "cargo-mutants".

## What was found

| Area | The review's fixes as recorded |
|---|---|
| Scan | The commit scan skips only the attribution's trailer lines; model names across a line break; only code spans that name a file or an id are exempt; float types and literals in a pure crate; no attribute loosens what a crate root denies. |
| CI tools | `RUSTUP_TOOLCHAIN` in run text fails a pinned job (J34, J36); each guard's own tests are required (J45); the canary's verdict needs both attempts (J42); `offline.sh close` removes only its own record (J46); the runner's timeout (J25). Each new case failed on the code before its fix. |
| Hand mutants of the boundaries | Seven, each killed, among them the release line unanchored and releases compared as text. |
| cargo-mutants | Over the lines the fixes change: 259 mutants, 31 missed and 17 timed out, every one explained in scan.md; a rerun of the functions that held them caught all 85. |

## Consequence

The review record exists in the crate contracts, so E01-T99 is done. The fixes land before CI run 47652809240 at `09fab93`, which passed all ten jobs.
