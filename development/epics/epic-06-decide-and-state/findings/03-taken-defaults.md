# Finding 03 · The fold part of question 4 took its default at F3.5a

- **Kind** Fact from the decision record and the state crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E06-T02 and RULE-06-01.

## What was checked

- [docs/decisions.md](../../../../docs/decisions.md#defaults-taken), "Defaults taken" of 2026-12-07.
- [docs/contracts/state.md](../../../../docs/contracts/state.md#readings), reading 30.
- Commit `8c4deee`.

## What was found

| Question | Default taken |
|---|---|
| 4, a cited record later erased: the fold part (for F3.5a) | Taken on 2026-12-07 in `8c4deee`: items counted while it verified stay counted, and a recount after erasure adds no new item from it. The fold reads "while it verified" as up to the erasure's seq. Reading 30 records it. |
| 4, the rest (for gate B) | Not taken here. The verifier's listing of the erased record, and the tombstone's list of the events about it, are F5's. |

## Consequence

The fold part is the plan's default, not the owner's decision. Gate B takes the rest of question 4.
