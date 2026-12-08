# Finding 01 · F3.1, F3.7 and F3.2 are committed in this worktree but not pushed

- **Kind** Fact from git and the crate contracts.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E04-T01 to E04-T03, E04-T99, CLAIM-04-01 and CLAIM-04-02.

## What was checked

- `git log 596bbad^..8069dc8` in this worktree, and `git merge-base --is-ancestor 596bbad 7da99aa`, which fails: F3 is not on origin/main.
- [docs/contracts/place.md](../../../../docs/contracts/place.md) and [match.md](../../../../docs/contracts/match.md), "Mutants" and "How this was checked".

## What was found

| Step | Committed and checked locally |
|---|---|
| F3.1, `pneuma-place` | `596bbad`, `adb9dd0`, `174802e`, `a0e8d4c`. The crate reads every case of the three files; `tools/hand_mutants.py placement` killed the first five entries. |
| F3.7, overlap bands | `c1104a8`, `8fd9e96`. The crate reads all 69 band cases and recounts the "same as" pair; three more hand mutants killed. cargo-mutants over `pneuma-place`: 152 mutants, 134 caught, 18 unviable, none missed. |
| F3.2, `pneuma-match` part 1 | `30043cb`, `eec7b3a`, `cc5c358`. The generator writes 2,144 cases in six files; the crate reads them all; seven hand mutants killed. cargo-mutants over `pneuma-match`: 180 mutants, 176 caught, 4 unviable, none missed. |
| Push and CI | Not pushed. No CI run on GitHub covers these commits. |

## Consequence

The three steps meet their acceptance locally, but RULE-04-01 asks for CI green too. The tickets stay open until F3 is pushed and CI passes, and E04-T99 waits for the F3 milestone review.
