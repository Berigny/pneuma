# Finding 01 · Kinds nest in an open category's own dictionary

- **Kind** Fact from the design's kinds, movement rules and phase list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E34-T01 to E34-T04, RULE-34-01 to RULE-34-03 and CLAIM-34-01.

## What was checked

- [Design 3, kinds](../../../../docs/design.md#kinds): slots, depth, dictionaries and profile ids.
- [Design 4](../../../../docs/design.md#4-movement-rules): the routes to kinds, and the read-path rules kept for later walks.
- [Design 5](../../../../docs/design.md#5-the-grade): a shared kind as one of three checked facts that confirm a link.
- [Design 8](../../../../docs/design.md#step-1-eligibility): what a kind needs to be eligible.
- [Design 10, later phases](../../../../docs/design.md#later-phases), [design 12, decided](../../../../docs/design.md#decided) and [foundation 11](../../../../docs/foundation.md#11-deferred).

## What was found

| Part | What the documents say |
|---|---|
| Slots and depth | An open category has 26 kind slots: 1 to 6 kinds, 7 to 18 two-kind blends and 19 to 26 three-kind blends. Kinds nest at most two levels below their category, so a path is at most three deep. |
| Dictionary | Each parent's slots form one dictionary, read only under its own profile id, such as `pneuma-kinds-b12/0` or `pneuma-kinds-b12-s3/0`. The id names the parent by position, never by display name. |
| Eligibility | A kind of X needs 8 established or durable records in X that the proposal cites, 4 sessions and 3 days, and X open for 14 days. |
| Routes | R9 routes run from a category to its kinds, to open categories only. |
| Shared-kind links | A shared-category depth of 2 or more confirms a link. The rule ships dormant until kinds exist (foundation question 19). |
| Record cards | Design 10 names inline record cards in phase 3 and gives no further detail. |
| Subject walks | [Finding 02](02-subject-walk.md) describes the Phase 3 reasoning trace over kind positions. |

The design says nothing about what an inline record card shows. This plan reads it as the grade, place and why that the record view already shows, and the owner confirms that reading before E34-T03 starts.

## Consequence

E34-T01 opens kinds in their parents' dictionaries. E34-T02 makes the shared-kind rule live as a new links-set version. E34-T04 adds subject transitions and rules. E34-T03 adds cards with a summary of the resulting trace. [E34-T01](../tickets/E34-T01-kinds-dictionaries.md) · [E34-T02](../tickets/E34-T02-shared-kind-links.md) · [E34-T04](../tickets/E34-T04-subject-rules.md) · [E34-T03](../tickets/E34-T03-record-cards.md)
