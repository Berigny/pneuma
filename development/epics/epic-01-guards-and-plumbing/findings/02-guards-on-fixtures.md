# Finding 02 · Every F0 guard fails its planted fixture

- **Kind** Fact from the crate contracts and tests.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E01-T02 to E01-T05, RULE-01-02 and RULE-01-04 to RULE-01-07, and CLAIM-01-01 to CLAIM-01-03.

## What was checked

- [docs/contracts/scan.md](../../../../docs/contracts/scan.md), "Cases" and "How this was checked".
- [docs/contracts/ci.md](../../../../docs/contracts/ci.md), "Cases" and "How this was checked".
- [docs/contracts/README.md](../../../../docs/contracts/README.md), "The vectors job".
- `git log 7d21d4b^..0154387` in this worktree.

## What was found

| Guard | Planted fixture that fails |
|---|---|
| Leak scan (F0.3) | A generated fixture per lexicon term in prose, a Rust comment and a file name (S6); each ordinary word as a declared name (S14); an entry without a reason (S18, S19); a file that is not UTF-8 (S27) |
| Model names and commits (F0.3) | A hashed model name in text and in a path (S21, S23); a term in a commit message (S24) |
| Dependencies and purity (F0.4) | Fixture workspaces for each dependency rule and each impure use in a pure crate (S33 to S46, S56, S57) |
| Word-to-prime and removals (F0.4) | Word tables in JSON, TOML and CSV (S47); each removal without its mark (S52, S53) |
| Vectors (F0.2) | A stray folder that no generator claims, and a contract case id with no vector |
| No network (F0.5) | The `canary` step removed (J9) or moved after the tests (J10); each rule removed against its planted fault (J17) |
| Hand mutants (F0.5) | The list's sample entry killed (J20); a mutant the named test does not notice reported as survived (J21) |

## Consequence

Each guard is proven by a fixture that fails while the repository passes, so CLAIM-01-01 to CLAIM-01-03 are supported. Later epics add their own fixtures to the same checks, as S58 does for the rule sets.
