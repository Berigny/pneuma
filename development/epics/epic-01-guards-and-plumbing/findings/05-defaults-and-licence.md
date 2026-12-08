# Finding 05 · Questions 12, 13 and 22 took their defaults, and the licence is Apache-2.0

- **Kind** Fact from the decision record and git.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`; origin/main at `7da99aa15c57859246785294f5f32b70bf6aadee`.
- **Bears on** E01-T01, E01-T02, E01-T05 and RULE-01-01.

## What was checked

- [docs/decisions.md](../../../../docs/decisions.md#defaults-taken-1), 2026-12-06, "Defaults taken".
- Commits `493f83c`, `bff6b91` and `7da99aa` on origin/main, not in `665f331`.

## What was found

| Question | Record |
|---|---|
| 22, mutation policy | Default taken: its per-crate part at F0.1 (`c5266fc`), the rest at F0.5. |
| 12, Python reference depth | Default taken at F0.2: foundation 2.2's table, standard-library Python in `tools/ref/`. |
| 13, vector layout | Default taken at F0.2: one folder per generator, the manifest `tools/vectors.toml`, the spike's `--check` narrowed. |
| 1, licence | Not taken at `665f331`: `docs/decisions.md` there says it waits for the owner. The owner chose Apache-2.0 on 2026-12-07; `493f83c` adds it, `bff6b91` makes `deps` fail a crate whose licence is not Apache-2.0, and `7da99aa` words the notices. All three were on origin/main only. |

## Consequence

The defaults are the plan's, not the owner's decisions, and the owner may change them before the first vault. The licence was to reach the F3 work when origin/main was merged into it; until then E01-T01's licence field was the one open part of F0.1.

## Since then

The merge `7af4f68` brought `493f83c`, `bff6b91` and `7da99aa` into the F3 work, and gave pneuma-place, pneuma-match, pneuma-decide and pneuma-state `license.workspace = true`. It was pushed to main on 2026-12-08, and CI run 48001745889 at `7af4f68` passed 10 of 10 jobs. The licence is in main, so E01-T01's licence field is no longer open.
