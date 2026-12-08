# Finding 02 · The review's fixes for F3.1, F3.7 and F3.2 are recorded in the place and match contracts

- **Kind** Fact from the crate contracts' records of the review's fixes.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E04-T01 to E04-T03, CLAIM-04-01 and CLAIM-04-02.

## What was checked

- `git log 69f6201^..8069dc8` in this worktree. The place and match commits interleave there: the place fixes are `69f6201`, `6ddd521`, `20dcb2c`, `56a3180` and `af88422`; the match fixes are `3475f75`, `7b5c110`, `e88eb98` and `1ae8ad4`, and the recheck's `1d8d4d5` and `d22dffe`.
- [docs/contracts/place.md](../../../../docs/contracts/place.md), "How this was checked", the review's fixes on 2026-12-07 (recorded in `963d13e`).
- [docs/contracts/match.md](../../../../docs/contracts/match.md), "How this was checked", the review's fixes and the recheck (recorded in `0e13e02` and `8069dc8`).

## What was found

| Fix | How it was checked |
|---|---|
| Place: the shipped guard reads the rest of `Open`'s file and refuses its other names; clippy refuses `Open::new` and `Open::parse` outside `pneuma-walks` | `tests/shipped.rs` over planted text with each other name and a planted copy of `check.rs`; a planted module tried each other way to build an open set. |
| Place: P11 cases for repeated entries; order checks follow foundation 2.5 | Two more `placement: ...` hand mutants, killed. |
| Match: U20 cases for the JSON walk; U9 and U13 cases; `citations` keeps an ordered set | Each new case fails a change the review planted and passes without it; `many_distinct_citations_each_once` fell from over 45 seconds to under one. |
| Match recheck: the many-ids test bounds the wall clock | With the old `cite.rs` put back, it failed at 76 seconds in a test build and 43 in a release build; with the fix it passes. |

## Consequence

The review of F3.1, F3.7 and F3.2 and its recheck are recorded in the crate contracts. The F3 milestone review is separate and still pending.
