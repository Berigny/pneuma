# Epic 41 · External ontology modules

**Status** In progress. E41-T01 to E41-T04 are done: the admission decision, the [ontology contract](../../../docs/contracts/ontology.md), and the reference with vectors checked in Rust. E41-T05 waits for `epic-40-handoff-accepted`, which [Epic 40 finding 06](../epic-40-shared-vocabularies/findings/06-handoff-readiness.md) says should not be recorded until Epic 34 builds kinds and the subject walk.

Let traditional ontologies (OWL 2, SHACL, SKOS and RDFS, and upper ontologies such as BFO) take part in subject walks without becoming a rival class hierarchy. They stay native, pinned modules. Outside tools reason over them and validate against them in the person's project or CI. The app admits the tools' reports as checked facts at O, and keeps defaults, exceptions and outranking at X. S1 and S2 remain the frame for asking questions, and kind profiles project external predicates onto node positions.

**Exit check** Epic 40's reporting case runs with a pinned synthetic module, a curated mapping set and admitted reports. Traversals respect mapping direction and status, an absence violation stays scoped to its inventory, an inconsistent module is refused at admission, and both a changed fact and a revised module replay offline and are told apart from pinned hashes alone.

**Entry** E41-T01 and E41-T02 need no entry fact. E41-T05 needs `epic-40-handoff-accepted`, recorded after accepting [E40-T99](../epic-40-shared-vocabularies/tickets/E40-T99-finalise.md).

**Handoff** Provide the ontology contract, the admission rule, the reference and vectors for traversal and reports, the extended case and ticket Results.

## Reuse from earlier work

| Earlier work | What Epic 41 reuses |
|---|---|
| [Epic 40](../epic-40-shared-vocabularies/README.md) | Kind profiles with mappings, the mapping register, durable entity keys, the reporting case and offline replay. |
| [E34-T08](../epic-34-kinds/tickets/E34-T08-subject-status-reference.md) and [E34-T09](../epic-34-kinds/tickets/E34-T09-derive-passes.md) | Assertion statuses and derived O and X passes. |
| [Rule engine](../../../docs/design.md#9-how-decisions-are-made-the-rule-engine) | Fixed and default rules, overturn conditions and the checker. |

## Planning artifacts

- [Contract](epic-41.contract.yaml)
- [Hence SPL plan](epic-41-external-ontologies.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E41-T01 · Decide when a tool's report counts as checked](tickets/E41-T01-admit-tool-reports.md) | reviewer | None (owner's decision) | Done |
| [E41-T02 · Write the external ontology contract](tickets/E41-T02-ontology-contract.md) | engineer | None | Done |
| [E41-T03 · Write mapping traversal and projection in the reference](tickets/E41-T03-mapping-traversal.md) | engineer | [E41-T02](tickets/E41-T02-ontology-contract.md) | Done |
| [E41-T04 · Admit validator and reasoner reports](tickets/E41-T04-validator-reasoner-reports.md) | engineer | [E41-T01](tickets/E41-T01-admit-tool-reports.md) and [E41-T02](tickets/E41-T02-ontology-contract.md) | Done |
| [E41-T05 · Run Epic 40's case with a pinned module](tickets/E41-T05-pinned-module-case.md) | engineer | [E41-T03](tickets/E41-T03-mapping-traversal.md), [E41-T04](tickets/E41-T04-validator-reasoner-reports.md) and the Epic 40 handoff | Blocked on the Epic 40 handoff |
| [E41-T99 · Finalise and hand off](tickets/E41-T99-finalise.md) | reviewer | [E41-T05](tickets/E41-T05-pinned-module-case.md) | Outline |
