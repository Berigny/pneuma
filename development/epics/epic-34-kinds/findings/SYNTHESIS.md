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
| [03 · The ontology is integrated in the design, not yet in the code](03-ontology-integration.md) | Checked against the code at `0f87cbc` | The defeasible logic runs; subjects, statuses, passes and revision are a spike. E34-T07 to E34-T10 close the gaps that need not wait for Epic 30. |

## Resolution order

0. Now, without Epic 30: settle constraint and adaptation, write the status reference and vectors, derive the passes, and add status built-ins. [E34-T07](../tickets/E34-T07-constraint-adaptation-meaning.md) · [E34-T08](../tickets/E34-T08-subject-status-reference.md) · [E34-T09](../tickets/E34-T09-derive-passes.md) · [E34-T10](../tickets/E34-T10-status-built-ins.md)
1. Open kinds in their parents' dictionaries. [E34-T01](../tickets/E34-T01-kinds-dictionaries.md)
2. Make the shared-kind rule live and begin the subject transitions and rules. [E34-T02](../tickets/E34-T02-shared-kind-links.md) · [E34-T04](../tickets/E34-T04-subject-rules.md)
3. Seal and replay subject evidence, then connect the harness to turn close and lineage. [E34-T05](../tickets/E34-T05-subject-replay.md) · [E34-T06](../tickets/E34-T06-subject-turn.md)
4. Show the subject result on the card and review the replay and link claims. [E34-T03](../tickets/E34-T03-record-cards.md) · [E34-T99](../tickets/E34-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Portable schema version | Engineer | The choice and profile verification in E34-T05's Result |
| How constraint and adaptation in the logic relate to the grade's centre halves | Owner | Decided 2026-12-12: choice A, two roles, one name. E34-T07's Result |
| A new engine id for status built-ins | Owner | The confirmation in E34-T10's Result |
