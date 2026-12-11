# Findings synthesis

The ontology, subject-walk flow rules and defeasible logic are front-loaded from
Phase 3 into the current design. The record-walk centre halves previously called
Truth and Care are renamed Constraint and Adaptation in `docs/design.md` and
`docs/contracts/subject-walk.md`; the code, rule sets and vectors follow in a
controlled migration.

| Finding | Status | Consequence |
|---|---|---|
| [01 · Kinds nest in an open category's own dictionary](01-kinds.md) | Checked against the design and the plan | Kinds and shared-kind links are well specified. Record cards are named only. |
| [02 · Subject walks need replayable assertion support](02-subject-walk.md) | Contract and synthetic spike | Epic 34 closes on a revised subject trace with offline replay. |

## Resolution order

1. Open kinds in their parents' dictionaries. [E34-T01](../tickets/E34-T01-kinds-dictionaries.md)
2. Make the shared-kind rule live and begin the subject transitions and rules. [E34-T02](../tickets/E34-T02-shared-kind-links.md) · [E34-T04](../tickets/E34-T04-subject-rules.md)
3. Seal and replay subject evidence, then connect the harness to turn close and lineage. [E34-T05](../tickets/E34-T05-subject-replay.md) · [E34-T06](../tickets/E34-T06-subject-turn.md)
4. Show the subject result on the card and review the replay and link claims. [E34-T03](../tickets/E34-T03-record-cards.md) · [E34-T99](../tickets/E34-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Portable schema version | Engineer | The choice and profile verification in E34-T05's Result |
