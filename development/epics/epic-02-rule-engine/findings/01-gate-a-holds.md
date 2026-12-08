# Finding 01 · Gate A holds after five independent audits

- **Kind** Fact from the decision record and git.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E02-T06, E02-T99, RULE-02-08 and CLAIM-02-01.

## What was checked

- [docs/decisions.md](../../../../docs/decisions.md#gate-a), "Gate A", and its five rechecks.
- [docs/contracts/reason.md](../../../../docs/contracts/reason.md#94-gate-a), section 9.4.
- Commits `0b5ac5d` (`0b5ac5db56cb8ee98e70a7b57f7969aabe6cda2a`), which records the gate, and `8d08b5b`, `17acde2`, `9d91b6d`, `a797927` and `2eb0ba7` (`2eb0ba7e8be4366bcaa0d8edce484b7d6e23a4ed`), which record each recheck.

## What was found

| Record | What it says |
|---|---|
| Gate A, 2026-12-06 (`0b5ac5d`) | It holds. Each first-slice decision of design 9's table is a set under `rules/` that passes the checker, removal and shuffle; no set has a loop; no status is set by plain code beside a set; design 9's table needs no amendment. |
| First recheck (`8d08b5b`) | After an audit found three sets deciding against the design and a weak removal test: fixed, and it still holds. |
| Second recheck (`17acde2`), 2026-12-07 | Retractions name one target; cases with several records in one batch; 39 hand mutants of the sets killed. It still holds. |
| Third recheck (`9d91b6d`) | The evidence set states its normalisations as parameters; 42 hand mutants killed. It still holds. |
| Fourth recheck (`a797927`) | The place set decides the person's "also" entries; 51 hand mutants killed. It still holds. |
| Fifth recheck (`2eb0ba7`) | One act per record in the place set; two new lint fixtures; 52 hand mutants killed. No set needs recursion and design 9 needs no amendment. |

## Consequence

Gate A holds, so no first-slice decision moves to plain code and design 9 is not amended before F3.3a. CLAIM-02-01 is supported. Gate A is a check of the plan, not an owner's decision.
