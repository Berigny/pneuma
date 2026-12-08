# Epic 34 · Kinds and shared-kind links

**Status** Outline. Starts after acceptance of [E30-T99](../epic-30-categories/tickets/E30-T99-finalise.md). Scope to refine before starting.

Add kinds in their parent's dictionary, make the shared-kind rule live, add inline record cards, and optionally the model's own node judgement. Scope to refine before starting.

**Exit check** Kinds open in their parent's dictionary, and the shared-kind rule confirms links as a new links-set version.

**Entry** Accept [E30-T99](../epic-30-categories/tickets/E30-T99-finalise.md), and assert `epic-30-handoff-accepted` in this plan. E34-T01 is the root task inside it. E34-T02 and E34-T03 both follow it and can run side by side. E34-T04 is a stretch task after E34-T99.

**Handoff** Provide kinds in their parents' own dictionaries, the shared-kind rule live as a new links-set version, inline record cards, and the ticket Results at the checked revision.

## Demo

Open a kind under an open category and show a link it confirms, with its event.

1. On a synthetic vault, a model proposes a kind of an open category that has been open for 14 days, citing eight established records.
2. The person picks refinement in the app. The kind opens at a free slot of its parent's dictionary.
3. In the idle pass, the links set confirms a link between two records at that kind, on their shared-category depth of 2.
4. The link's event names the new version of the links set.

## Reuse from earlier work

| Earlier work | What Epic 34 reuses |
|---|---|
| [Epic 30](../epic-30-categories/README.md) ([E30-T01](../epic-30-categories/tickets/E30-T01-category-claims.md) and [E30-T02](../epic-30-categories/tickets/E30-T02-category-rule-sets.md)) | Category claims, their tools and the eligibility and distinctness sets, which kinds use with their own thresholds. |
| [E05-T05](../epic-05-rule-sets/tickets/E05-T05-links-set.md) | The links set, which ships the shared-kind rule dormant. |
| [E16-T02](../epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md) | Links end to end with relinking and a new rule version. |
| [E04-T01](../epic-04-place-and-match/tickets/E04-T01-place-crate.md) | Placement, which a kind extends one or two levels below its category. |
| [E27-T01](../epic-27-viewer/tickets/E27-T01-timeline-and-record-view.md) | The record view, with the why and what would overturn it, which inline cards draw on. |

## Planning artifacts

- [Contract](epic-34.contract.yaml)
- [Hence SPL plan](epic-34-kinds.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E34-T01 · Open kinds in their parent's dictionary](tickets/E34-T01-kinds-dictionaries.md) | engineer | [E30-T99](../epic-30-categories/tickets/E30-T99-finalise.md) | Outline |
| [E34-T02 · Make the shared-kind rule live](tickets/E34-T02-shared-kind-links.md) | engineer | [E34-T01](tickets/E34-T01-kinds-dictionaries.md) | Outline |
| [E34-T03 · Add inline record cards](tickets/E34-T03-record-cards.md) | engineer | [E34-T01](tickets/E34-T01-kinds-dictionaries.md) | Outline |
| [E34-T99 · Finalise and hand off](tickets/E34-T99-finalise.md) | reviewer | [E34-T02](tickets/E34-T02-shared-kind-links.md) and [E34-T03](tickets/E34-T03-record-cards.md) | Outline |

## Stretch

- [E34-T04 · Add the model's own node judgement](tickets/E34-T04-node-judgement.md) runs after [E34-T99](tickets/E34-T99-finalise.md), once the owner selects it and a reviewer asserts `stretch-node-judgement-selected`. It stays off unless the person turns it on.
