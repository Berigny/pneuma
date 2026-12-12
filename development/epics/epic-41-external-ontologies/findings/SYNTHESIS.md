# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · External ontologies as pinned modules](01-federation-review.md) | Design review at `0f87cbc` | The federation approach fits once nine conditions hold: no outside tool in the app, admission by provenance, entailments as facts, direction-bound traversal, no similarity-made mappings, scoped absence, refusal of inconsistent modules, node projections without primes, and replay from pinned bytes. |

## Resolution order

1. Decide when a tool's report is checked, and write the contract. [E41-T01](../tickets/E41-T01-admit-tool-reports.md) · [E41-T02](../tickets/E41-T02-ontology-contract.md)
2. Write mapping traversal and report admission in the reference, with vectors. [E41-T03](../tickets/E41-T03-mapping-traversal.md) · [E41-T04](../tickets/E41-T04-validator-reasoner-reports.md)
3. After the Epic 40 handoff, run its case with a pinned module and review. [E41-T05](../tickets/E41-T05-pinned-module-case.md) · [E41-T99](../tickets/E41-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| When a tool's report counts as checked | Owner | Decided 2026-12-12: captured runs only. E41-T01's Result |
