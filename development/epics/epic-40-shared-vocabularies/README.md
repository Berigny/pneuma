# Epic 40 · Shared vocabularies across kinds

**Status** Outline. The synthetic case, profiles, entity contract and a reference-engine spike are done. The handoff waits for Epic 34's kinds and subject walk: see [finding 06](findings/06-handoff-readiness.md). Its four steps to close are now tickets: E40-T07 (profiles as data) and E40-T08 (snapshot D's missing entry) are done, E40-T09 (the design-system kind through the kind process) waits on Epic 34, and E40-T99 waits on all three. External ontologies join through [Epic 41](../epic-41-external-ontologies/README.md).

Use shared vocabulary and durable entity references to connect a reporting obligation, its software implementation and a design-system pattern. The case is fictional and draws on Clean Energy Regulator subject matter. Each kind has eight nodes and its own constraint and adaptation passes. A versioned profile supplies the questions, terms and rules discussed in those passes.

**Exit check** Given a synthetic change to a reporting evidence requirement, show which code and design patterns need review, which checked evidence supports each result, and why. Add the design-system kind after the obligation and software kinds are exercised. Reproduce the earlier and later results offline from their recorded profiles, mappings, rules and evidence.

**Entry** E40-T01 can start with synthetic inputs. Before E40-T02 starts, link the accepted E34-T99 Result from that ticket and assert `epic-34-handoff-accepted` in the Hence plan.

**Handoff** Provide the versioned profiles and mappings, identifier and relation contract, synthetic case, query output, verified exports and ticket Results at the checked revision.

The AIBU design-system repository keeps its package keyboard evidence pilot under `spikes/spike-05-assisted-handoff/keyboard-evidence/`. It uses synthetic admission and rule tests around `CerPagination`. See [the reuse note](../../../docs/reuse-for-a-design-system.md) for the boundary between the component pilot and this integration epic.

## Demo

1. On a synthetic reporting workflow, pin a requirement revision that permits saving and submitting without an evidence reference. Verify the version of the API and the upload pattern used in that snapshot.
2. Record a revised requirement. Drafts can still be saved without an evidence reference. Submission now requires a verified reference. The default uses an uploaded receipt. An explicit exception allows a verified existing reference from an approved source.
3. Run the obligation and software kinds. Show that the revised API passes the draft, submission and exception cases. The same-name record and evidence for the old API version contribute no support to the new version.
4. Add the design-system kind. Verify that the current upload pattern still presents evidence as optional at submission. Show a review finding for that pattern and show why the API meets the revised requirement. With the UI evidence omitted, show an unknown result instead.
5. Verify offline exports of the original and revised snapshots. Each result retains its own entity versions, profile, vocabulary mapping, rule set and evidence. Check that a subject walk reaching node 3 leaves the answer to “exactly at” correct.

## Reuse from earlier work

| Earlier work | What Epic 40 reuses |
|---|---|
| [E34-T01](../epic-34-kinds/tickets/E34-T01-kinds-dictionaries.md) | Kind addresses, opening rules and dictionaries. |
| [E34-T04](../epic-34-kinds/tickets/E34-T04-subject-rules.md), [E34-T05](../epic-34-kinds/tickets/E34-T05-subject-replay.md) and [E34-T06](../epic-34-kinds/tickets/E34-T06-subject-turn.md) | Subject transitions and statuses, portable evidence, offline replay and lineage. |
| [Subject walk contract](../../../docs/contracts/subject-walk.md) and [rule engine contract](../../../docs/contracts/reason.md) | Checked and inferred inputs, stages, explicit priorities and explanations. |

## Planning artifacts

- [Epic contract](epic-40.contract.yaml)
- [Hence SPL plan](epic-40-shared-vocabularies.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E40-T01 · Specify the synthetic reporting case](tickets/E40-T01-reporting-fixture.md) | Engineer | Root task | Complete |
| [E40-T02 · Define kind profiles and mappings](tickets/E40-T02-kind-profiles.md) | Engineer | E40-T01 and E34-T99 | Complete — design handoff accepted |
| [E40-T03 · Link entities across kinds](tickets/E40-T03-entity-links.md) | Engineer | E40-T02 | Complete — design handoff accepted |
| [E40-T04 · Answer the requirement-change question](tickets/E40-T04-requirement-query.md) | Engineer | E40-T03 | Complete |
| [E40-T05 · Add a design-system kind](tickets/E40-T05-design-system-kind.md) | Engineer | E40-T04 | Complete |
| [E40-T06 · Replay linked subject evidence](tickets/E40-T06-linked-replay.md) | Engineer | E40-T05 | Complete |
| [E40-T07 · Make the kind profiles versioned data](tickets/E40-T07-profile-data.md) | Engineer | [E40-T06](tickets/E40-T06-linked-replay.md) | Done |
| [E40-T08 · Record snapshot D's missing entry](tickets/E40-T08-missing-entry.md) | Engineer | [E40-T06](tickets/E40-T06-linked-replay.md) | Done |
| [E40-T09 · Open the design-system kind through the kind process](tickets/E40-T09-open-design-kind.md) | Engineer | [E40-T06](tickets/E40-T06-linked-replay.md) and Epic 34's kinds and subject walk | Waiting on Epic 34 |
| [E40-T99 · Finalise and hand off](tickets/E40-T99-finalise.md) | Reviewer | [E40-T07](tickets/E40-T07-profile-data.md), [E40-T08](tickets/E40-T08-missing-entry.md) and [E40-T09](tickets/E40-T09-open-design-kind.md) | Waiting on E40-T07 to E40-T09 |
