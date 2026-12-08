# Finding 03 · The F1 review's fixes missed no mutant

- **Kind** Fact from the reason crate contract and git.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E02-T99, CLAIM-02-02 and CLAIM-02-03.

## What was checked

- `git log 53f424a^..f29dd14` in this worktree (`53f424acf96c768054d20df1e7f30bd1c14372e9` to `f29dd14756fb38d9f1f2ccfcdc5c71d8dbc3638c`).
- [docs/contracts/reason.md](../../../../docs/contracts/reason.md#cargo-mutants), "cargo-mutants".
- [docs/contracts/scan.md](../../../../docs/contracts/scan.md#cargo-mutants), F1.5's row.

## What was found

| Run | Result |
|---|---|
| `pneuma-rules`, F1.2 | 591 mutants, 533 caught, 58 unviable, none missed |
| `pneuma-rules`, F1.3, the lines it changes | 163 mutants, 141 caught, 22 unviable, none missed |
| `pneuma-rules`, F1.4, the whole crate | 753 mutants, 674 caught, 79 unviable, none missed and none timed out |
| `pneuma-rules`, the F1 review's fixes | 54 mutants, 50 caught, 4 unviable, none missed |
| `pneuma-rules`, gate A audit's fixes | 7 mutants; the first run missed one, which L14-given-conflict-written now kills; the second missed none |
| `pneuma-scan`, F1.5, the lines it changes | 20 mutants, 18 caught, 2 unviable, none missed |

## Consequence

The review's fixes bound join work, made joins depth-first, and gave the generator checks of the crate contract's own tables. No mutant survives, so E02-T99 is done.
