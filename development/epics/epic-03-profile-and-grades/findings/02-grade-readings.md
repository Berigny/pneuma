# Finding 02 · Readings 1 to 8 are recorded and reading 6 is the owner's decision

- **Kind** Fact from the grades crate contract, the decision record and git.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`; origin/main at `7da99aa15c57859246785294f5f32b70bf6aadee`.
- **Bears on** E03-T04, E03-T05, RULE-03-06 and CLAIM-03-02.

## What was checked

- [docs/contracts/grades.md](../../../../docs/contracts/grades.md#readings), "Readings" 1 to 8, and section 4.4.
- [docs/decisions.md](../../../../docs/decisions.md#defaults-taken), 2026-12-07, "Defaults taken".
- Commits `71efc6f` and `7da99aa` on origin/main, not in `665f331`.

## What was found

| Reading | Record |
|---|---|
| 1, the final grade in order | Default taken at F1.5: counted grade, then the cap, then one step down if a supersession stands, else a contradiction marks Thin as Disputed. |
| 2 to 5, 7 and 8 | Defaults taken on 2026-12-07 at F2.4, where the grades contract and its vectors rely on them. |
| 6, the cap before the mark | Default taken at F1.5. At `665f331`, grades.md says the question is still with the owner. On origin/main, `71efc6f` records it as the owner's decision of 2026-12-07, with no rule set, vector or code change, and `7da99aa` adjusts its wording. |
| DSS's truth table | Compared once, as grades.md section 8 records, with its missing Disputed rows and the DSS case not imported. |

## Consequence

Readings 1 to 8 are recorded, so RULE-03-06 holds. Reading 6 was the owner's decision on origin/main, to reach the F3 work when origin/main was merged into it. No grade changes either way.

## Since then

The merge `7af4f68` brought `71efc6f` and `7da99aa` into the F3 work. It calls reading 6 the owner's choice in the decide contract, marks it chosen in the state contract and drops the decide contract's open question on it. For reading 6, no rule set, vector or code changes. It was pushed to main on 2026-12-08, and CI run 48001745889 at `7af4f68` passed 10 of 10 jobs. Reading 6 is the owner's decision in main.
