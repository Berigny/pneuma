# Finding 01 · F3.4 to F3.6: built and checked locally, then pushed

- **Kind** Fact from git and the decide, state and scan crate contracts.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`, and the commits past it to `cce1f56`.
- **Bears on** E06-T01 to E06-T04, E06-T99, CLAIM-06-01 and CLAIM-06-02.

## What was checked

- `git log 943d46c^..665f331`, and `git merge-base --is-ancestor 943d46c origin/main`, which failed: none of it was then on origin/main, at `7da99aa`.
- `git log 665f331..cce1f56`.
- [docs/contracts/decide.md](../../../../docs/contracts/decide.md), "Mutants" and "How this was checked".
- [docs/contracts/state.md](../../../../docs/contracts/state.md), "Mutants", "How this was checked" and "Done when".
- [docs/contracts/scan.md](../../../../docs/contracts/scan.md), "Mutants".

## What was found

| Step | Committed and checked locally |
|---|---|
| F3.4, `pneuma-decide` | `943d46c` to `b8635ee`. decide.md's F3.4 run (2026-12-07): D26 to D38 and X19 agree with every case of the five files, 198 decided and 152 refused; every hash, 2,158 of the engine's vectors and the 21 changed sets of V12, L11 and U2 beside the six shipped, equals CER's `canon::digest`; the ten hand entries were killed; cargo-mutants gave 634 mutants, 7 excluded, 484 caught, 143 unviable, none missed or timed out. |
| F3.4, `pneuma-scan rules` | `cb179c5`. The scan compares each set's hash with the one `pneuma-decide` compiles in. Its `--in-diff` run over those lines: 6 mutants, none missed. |
| F3.5a, the reference fold | `3f03077`, `1fade8f`, `8c4deee`, `3367fac`. state.md's run of 2026-12-07: the generator writes the three files after every assertion, `--check` then matches, and the reference's unit tests pass. |
| F3.5b, `pneuma-state` | `e296117`, `5c8630b`, `db8dbc1`, `665f331`. state.md's run of 2026-12-08: T13 to T16 and the 45 sessions and 10 random logs pass at every seq, debug and release; the ten hand entries fail their cases; cargo-mutants gave 394 mutants, 4 excluded, 338 caught, 52 unviable, none missed or timed out. |
| F3.6, replay | Committed past `665f331`: `42a5e35` to `490c97a`, with `a5f2d75` and `cce1f56` after them when checked on 2026-12-08. state.md at `cce1f56` records an F3.6 run of 2026-12-08. |
| Push and CI | Not pushed when checked; no CI run on GitHub covered these commits then. |

## Consequence

F3.4 to F3.5b pass locally. RULE-06-01 asks for CI green too, so the tickets stay open until F3 is pushed and CI passes, and E06-T04 waits for F3.6 to be pushed with them.

## Since then

The review of the state work, F3.5a to F3.6, led to eleven commits of fixes, `024c855` to `c98010e`. Their recheck is pending. They leave the state crate contract's readings 1, 29 and 40 as open questions for the owner, and reading 52, the fold's cost, to F6.3 and gate C. The merge `7af4f68` brought in the owner's Apache-2.0 licence (`493f83c`), which `pneuma-decide` and `pneuma-state` now take from the workspace, and the owner's choice of question 5's sixth reading (`71efc6f`), which the decide and state contracts now record. It was pushed to main on 2026-12-08, and GitHub Actions CI run 48001745889 passed 10 of 10 jobs at `7af4f68`. The tickets stay open until the recheck and the F3 milestone review are recorded and [backfill.md](../../../backfill.md)'s block for Epics 04 to 06 records them in Hence.
