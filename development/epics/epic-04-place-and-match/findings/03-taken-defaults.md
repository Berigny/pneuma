# Finding 03 · Question 21 took its default at F3.1

- **Kind** Fact from the decision record and the place crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E04-T01, RULE-04-02 and CLAIM-04-02.

## What was checked

- [docs/decisions.md](../../../../docs/decisions.md#defaults-taken), 2026-12-07, "Defaults taken".
- [docs/contracts/place.md](../../../../docs/contracts/place.md#readings), "Readings", 1.
- Commit `adb9dd0`.

## What was found

| Question | Default taken |
|---|---|
| 21, default place for several modes | The smallest open pair or trio covering every mode of the turn, then the lowest block; else the first mode in block order, with the rest in "also". This is the lowest open block holding every mode. |

## Consequence

It is the plan's default, not the owner's decision, and the owner may change it before the first vault. Shipped calls pass `Open::none()`, so in the foundation only the modes are open and the first-mode branch decides.
