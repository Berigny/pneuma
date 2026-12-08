# Finding 01 · F3.3a to F3.3f are committed in this worktree but not pushed

- **Kind** Fact from git, the rule sets and the decide crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E05-T01 to E05-T06, E05-T99 and CLAIM-05-01.

## What was checked

- `git log 73b4978^..6efd922` in this worktree. None of it is on origin/main.
- [docs/contracts/decide.md](../../../../docs/contracts/decide.md), "How this was checked".
- `rules/place.toml`, `evidence.toml`, `standing.toml`, `recall.toml`, `links.toml` and `decay.toml`.

## What was found

| Step | Committed and checked locally |
|---|---|
| F3.3a, reference, builders and place set | `73b4978`, `f85ee48`, `8f3fd4c`. The 37 hand-written place cases were rebuilt from batches through the builders and gave the same facts, held atoms and why-not queries; five cases were added. |
| F3.3b, evidence set | `fca478e`, `2b0047c`, `a5ab234`, `a6b0e8a`. The 28 hand-written evidence cases were rebuilt from batches, each under its name; fifteen cases were added. |
| F3.3c, standing set | `d769f50`, `19a55e0`. The 16 standing cases were rebuilt; nine cases were added. |
| F3.3d, recall set | `f854a58`, `4e58f58`. The 34 recall cases were rebuilt; thirteen were added. |
| F3.3e, links set | `6f809f1`, `44308da`. The 25 links cases were rebuilt; thirteen were added. |
| F3.3f, decay and the six together | `8e52404`, `ffed0d8`. The generator asserts U1 and U2; `pneuma-scan rules` passed on the six sets; `tools/hand_mutants.py` killed each of the list's 102 `rules/` entries. |
| Push and CI | Not pushed. No CI run on GitHub covers these commits. |

## Consequence

The six sets decide their named cases locally in Python and through `pneuma-rules`. RULE-05-01 asks for CI green too, so the tickets stay open until F3 is pushed and CI passes.
