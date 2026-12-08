# Finding 02 · Foundation 5.2's outranking-pair property is stated too broadly

- **Kind** Fact from the decision record and the reason crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E02-T05, RULE-02-03 and CLAIM-02-02.

## What was checked

- [docs/decisions.md](../../../../docs/decisions.md#a-property-the-plan-states-too-broadly), "A property the plan states too broadly".
- [docs/contracts/reason.md](../../../../docs/contracts/reason.md#48-properties), section 4.8 and reading 17.
- `crates/pneuma-rules/tests/props.rs`.

## What was found

| Item | Record |
|---|---|
| Foundation 5.2's property | "Adding an outranking pair never turns a held atom undecided." |
| Counterexamples | With `x` and `y` undecided, a pair that holds `x` can give a later stage a new candidate that leaves a held atom undecided; a pair that removes an undecided key can stop an overturn condition that read it. |
| Narrowed property | Reading 17 keeps the property at the stages whose candidates, and the overturn conditions that match them, the pair leaves as they were. |
| Test | `props.rs` tests the narrowed property and runs both counterexamples. |

## Consequence

The engine is not wrong; the plan states the property too broadly. Conclusions still do not depend on order, so CLAIM-02-02 stands. The foundation plan's wording of 5.2 is the owner's to amend.
