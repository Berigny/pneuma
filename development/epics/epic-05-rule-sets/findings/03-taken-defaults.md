# Finding 03 · Questions 15 and 17 took their defaults in F3.3

- **Kind** Fact from the decision record and the decide crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E05-T02, E05-T04 and RULE-05-02.

## What was checked

- [docs/decisions.md](../../../../docs/decisions.md), "Defaults taken" of 2026-12-06 and 2026-12-07.
- [docs/contracts/decide.md](../../../../docs/contracts/decide.md#readings), reading 17, and section 6.5.
- Commit `a6b0e8a`.

## What was found

| Question | Default taken |
|---|---|
| 15, abstain order (for F3.3d) | Taken on 2026-12-06: design 7's order, out-of-scope, unknown-place, unknown-terms, none-verified, no-match, as outranking data in `pneuma-rules-recall/0`. |
| 17, clearing taint (for F3.3b) | Taken on 2026-12-07 in `a6b0e8a`: not in the foundation. A record is tainted from its session's first taint event to the session's end, and nothing clears it. Reading 17 records it. |

## Consequence

Both are the plan's defaults, not the owner's decisions. If clearing taint is allowed later, the person's act becomes an overturn condition in a new version of the evidence set.
