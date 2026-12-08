# Finding 01 · The codes-and-walks spike is F0's starting point

- **Kind** Fact from the repository's records.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E01-T01, E01-T02 and RULE-01-03.

## What was checked

- [docs/spikes/codes-and-walks.md](../../../../docs/spikes/codes-and-walks.md), sections 8 and 9.
- The **Status** paragraph and section 2.5 of [docs/foundation.md](../../../../docs/foundation.md#25-removal-shuffle-properties-and-mutants).
- `git log 334d092^..8882a2d` in this worktree.

## What was found

| Item | Record |
|---|---|
| Commits | `334d0927b35dc580e395ba57b18324b6b56d46b3` to `8882a2dd4d7b06123b741905d6025bcb766e7a5b` |
| Crates | `pneuma-lattice`, `pneuma-walks`, `pneuma-codes` and `pneuma-depth` |
| Size | 2,264 lines of source and 2,773 of tests |
| Tests | 55 release tests pass |
| Vectors | `tools/make_codes_walks_vectors.py --check` reports 11 vector files matching a fresh run |
| Mutants | Foundation 2.5's baseline: 230, 88, 137 and 53 mutants for lattice, walks, codes and depth, three missed in walks |

## Consequence

F0 builds guards around these four crates and adds no library code (RULE-01-02). RULE-01-03 keeps the 55 release tests and 11 vector files as they were. F0.1 found more survivors than the baseline's three, and the spike note's section 9 records how each was killed or excluded.
