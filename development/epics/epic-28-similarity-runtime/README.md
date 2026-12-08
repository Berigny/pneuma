# Epic 28 · Similarity runtime

**Status** Planned. Starts after acceptance of [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E21-T99](../epic-21-model-and-quote-limits/tickets/E21-T99-finalise.md). Nothing has started.

Run the similarity model the owner chose through the foundation's seam, with its floor and step, and check inferred lists on one machine.

**Exit check** The chosen similarity model runs on the Mac with its floor and step, and returns the same inferred list for the same query, index and model.

**Entry** Accept [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E21-T99](../epic-21-model-and-quote-limits/tickets/E21-T99-finalise.md), and assert both handoffs in this plan. E28-T01 is the root task inside it.

**Handoff** Provide the model runtime with the owner's chosen similarity model behind `SimilarityModel`, its floor and step applied, the index rebuilt with it, MVP (r) and (o) with the real model, and the ticket Results at the checked revision to Epic 29. Continue with [Epic 29](../epic-29-first-slice-acceptance/README.md) after review.

## Demo

Run the same recall twice on one Mac: identical inferred lists.

1. The app loads the chosen model through the similarity seam, and its version is in the run stamp.
2. The idle pass rebuilds the index beside the old one and swaps it.
3. The same recall on a synthetic vault runs twice. The two inferred lists are identical, by record id and hundredths.
4. The runs change no record, place or grade.

## Reuse from earlier work

| Earlier work | What Epic 28 reuses |
|---|---|
| [E21-T04](../epic-21-model-and-quote-limits/tickets/E21-T04-model-and-limits-record.md) | The owner's choice of model and form, the inferred floor and the step. |
| [E09-T01](../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md) | `pneuma-similar`: `SimilarityModel`, hundredths, search, and rebuild beside the old index with one rename. |
| [E15-T02](../epic-15-recall-in-full/tickets/E15-T02-similarity-half.md) | `inferred[]` labelled similar with the notice, tainted records kept out, and an empty list when the model cannot run. |
| [E16-T01](../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) | The idle pass, which rebuilds the similarity index. |
| [E23-T04](../epic-23-app-and-ingester/tickets/E23-T04-licence-notices.md) | Licence notices shipped with the binary, to which the model's notice is added. |

## Planning artifacts

- [Contract](epic-28.contract.yaml)
- [Hence SPL plan](epic-28-similarity-runtime.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E28-T01 · Add the model runtime and the chosen model](tickets/E28-T01-model-runtime.md) | engineer | [E23-T99](../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E21-T99](../epic-21-model-and-quote-limits/tickets/E21-T99-finalise.md) | Planned |
| [E28-T02 · Apply the floor and step and rebuild the index](tickets/E28-T02-floor-step-and-index.md) | engineer | [E28-T01](tickets/E28-T01-model-runtime.md) | Planned |
| [E28-T03 · Check inferred lists with the real model](tickets/E28-T03-inferred-list-check.md) | engineer | [E28-T02](tickets/E28-T02-floor-step-and-index.md) | Planned |
| [E28-T99 · Finalise and hand off](tickets/E28-T99-finalise.md) | reviewer | [E28-T03](tickets/E28-T03-inferred-list-check.md) | Planned |

Handoffs are whole-epic. The three tickets run in order.
