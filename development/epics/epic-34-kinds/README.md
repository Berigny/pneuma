# Epic 34 · Kinds and subject walks

**Status** Front-loaded. The ontology, walk flow rules and defeasible logic are integrated into the design and contracts now rather than deferred to Phase 3. In code, the rule engine's defeasible logic is built and in use; subjects, assertion statuses, O/X passes and revision exist only in the Python [synthetic subject walk](../../../docs/spikes/subject-walk.md) ([finding 03](findings/03-ontology-integration.md)). E34-T07 to E34-T10 can run now, before Epic 30's handoff, and give E34-T04 a reference to match.

Add kinds in their parents' dictionaries, shared-kind links, subject walks with replay and revision, and inline record cards. The record-walk centre halves previously called Truth and Care are now Constraint and Adaptation throughout the design and contracts.

**Exit check** Kinds open in their parents' dictionaries, the shared-kind rule confirms links in a new set version, and offline export verification reproduces a warranted subject result and its later defeat.

**Entry** Accept [E30-T99](../epic-30-categories/tickets/E30-T99-finalise.md) and record `epic-30-handoff-accepted`. E34-T07 to E34-T10 need no entry fact. E34-T01 provides kinds to E34-T02 and E34-T04. E34-T04, E34-T05 and E34-T06 lead to the subject summary on the record card.

**Handoff** Provide kinds, versioned shared-kind links, a subject trace and its revision, the verified export, inline record cards and ticket Results. [Epic 40](../epic-40-shared-vocabularies/README.md) uses the accepted handoff for shared vocabulary and replay across kinds.

## Demo

Open a kind under an open category and show a link it confirms, with its event.

1. On a synthetic vault, a model proposes a kind of an open category that has been open for 14 days, citing eight established records.
2. The person picks refinement in the app. The kind opens at a free slot of its parent's dictionary.
3. In the idle pass, the links set confirms a link between two records at that kind, on their shared-category depth of 2.
4. The link's event names the new version of the links set.
5. Run the [timeout case](../../../docs/spikes/subject-walk.md). Show a descriptive turn ending at node 3 and a transition turn reaching node 7. Show the recommendation at node 5 and its later defeat, retaining the earlier result.
6. Replay both versions from a sealed export offline, show the card's current reason and check that “exactly at” still returns the turn's place.

## Reuse from earlier work

| Earlier work | What Epic 34 reuses |
|---|---|
| [Epic 30](../epic-30-categories/README.md) ([E30-T01](../epic-30-categories/tickets/E30-T01-category-claims.md) and [E30-T02](../epic-30-categories/tickets/E30-T02-category-rule-sets.md)) | Category claims, their tools and the eligibility and distinctness sets, which kinds use with their own thresholds. |
| [E05-T05](../epic-05-rule-sets/tickets/E05-T05-links-set.md) | The links set, which ships the shared-kind rule dormant. |
| [E16-T02](../epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md) | Links end to end with relinking and a new rule version. |
| [E04-T01](../epic-04-place-and-match/tickets/E04-T01-place-crate.md) | Placement, which a kind extends one or two levels below its category. |
| [E27-T01](../epic-27-viewer/tickets/E27-T01-timeline-and-record-view.md) | The record view, with the why and what would overturn it, which inline cards draw on. |
| [Epic 16](../epic-16-idle-pass-and-verifier/README.md) and [Epic 24](../epic-24-mcp-server/README.md) | Offline verification, lineage and the tools the harness uses. |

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
| [E34-T03 · Add inline record cards](tickets/E34-T03-record-cards.md) | engineer | [E34-T06](tickets/E34-T06-subject-turn.md) | Planned |
| [E34-T04 · Add subject transitions and rules](tickets/E34-T04-subject-rules.md) | engineer | [E34-T01](tickets/E34-T01-kinds-dictionaries.md), [E34-T08](tickets/E34-T08-subject-status-reference.md) and [E34-T09](tickets/E34-T09-derive-passes.md) | Planned |
| [E34-T05 · Seal and replay subject evidence](tickets/E34-T05-subject-replay.md) | engineer | [E34-T04](tickets/E34-T04-subject-rules.md) | Planned |
| [E34-T06 · Run the subject walk during a turn](tickets/E34-T06-subject-turn.md) | engineer | [E34-T05](tickets/E34-T05-subject-replay.md) | Planned |
| [E34-T07 · Settle what constraint and adaptation mean in the logic](tickets/E34-T07-constraint-adaptation-meaning.md) | reviewer | None (owner's decision) | Done |
| [E34-T08 · Write the subject status reference and its vectors](tickets/E34-T08-subject-status-reference.md) | engineer | None | Planned |
| [E34-T09 · Derive the O and X passes from the rule run](tickets/E34-T09-derive-passes.md) | engineer | [E34-T08](tickets/E34-T08-subject-status-reference.md) | Planned |
| [E34-T10 · Let a rule read a claim's status from an earlier stage](tickets/E34-T10-status-built-ins.md) | engineer | [E34-T08](tickets/E34-T08-subject-status-reference.md) | Planned |
| [E34-T99 · Finalise and hand off](tickets/E34-T99-finalise.md) | reviewer | [E34-T02](tickets/E34-T02-shared-kind-links.md), [E34-T03](tickets/E34-T03-record-cards.md), [E34-T07](tickets/E34-T07-constraint-adaptation-meaning.md) and [E34-T10](tickets/E34-T10-status-built-ins.md) | Outline |
