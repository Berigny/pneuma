# Finding 03 · The F2 review's fixes and verify round are in the history

- **Kind** Fact from git. The F2 review has no record in the crate contracts.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`; origin/main at `7da99aa15c57859246785294f5f32b70bf6aadee`.
- **Bears on** E03-T99, CLAIM-03-01 and CLAIM-03-02.

## What was checked

- `git log fb8c6cd^..fb6806b` in this worktree (`fb8c6cd67f42ad1f2b53bb36cdfbb27004dd25cd` to `fb6806b636bb1aeb1a78630da6fb69488a901fa8`).
- Commit `40f663d` (`40f663db8113bda6157f4c0bcb92069728548ed1`).
- [docs/contracts/profile.md](../../../../docs/contracts/profile.md) and [grades.md](../../../../docs/contracts/grades.md), which hold no review record.
- GitHub Actions run 47816222469 at `7da99aa`.

## What was found

| Commits | What they change |
|---|---|
| `fb8c6cd` to `1b92b67` | The review's fixes: a setting written by the service only; a real removal seam; unknown-field at the enclosing object; new B and K vectors; `profile.mjs --vectors` and planted faults; `--check` over the schema tables; the schema files' bytes kept by git; the fact log's instant order. |
| `68fabab`, `1728c75` | The merge of the node job's fetch of CER's private repository, and its crate contract note. |
| `cc3cebf` to `fb6806b` | The verify round: B26 pair cases, B vectors for 100 and 1e2 and for 5,000-digit runs, `--check` refusing an undescribed field, the grades 4.4 list, and the `--cer` check sealing each refused object. |
| `40f663d` | serde_json 1.0.157, for two advisories. |
| Run 47816222469 | 10 of 10 jobs green at `7da99aa`, which holds all of the above. |

## Consequence

The review happened and its fixes are in the history, so E03-T99 is done. Unlike F0 and F1, no crate contract records how the fixes were checked; the commit messages and CI are the only record.
