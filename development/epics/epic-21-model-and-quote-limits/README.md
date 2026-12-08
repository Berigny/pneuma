# Epic 21 · Similarity model and quote limits

**Status** Planned. Starts after acceptance of [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md), so it waits until the owner's Mac is set up. The model comparison also waits for [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md), the labelling for [E13-T99](../epic-13-quotes/tickets/E13-T99-finalise.md), and both for the owner's approval of the test text. Nothing has started.

Choose the similarity model on the Mac, label at least 300 reply and record pairs, and set the inferred floor, the similarity step and the quote limits. Real text needs the owner's approval first.

**Exit check** The similarity model, the inferred floor and step, and the quote limits are chosen from recorded comparisons and at least 300 labelled pairs.

**Entry** Accept [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and assert `epic-18-handoff-accepted` in this plan. E21-T01 also needs [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) and E21-T02 needs [E13-T99](../epic-13-quotes/tickets/E13-T99-finalise.md), each asserted as its handoff. Both need `test-text-approved`, asserted once the owner's approval of the test text is in `docs/decisions.md`. E21-T01 and E21-T02 are root tasks inside it.

**Handoff** Provide the recorded comparison of the candidate models on the Mac, at least 300 labelled pairs with the false-use count and its bound, the owner's choice of model, form, inferred floor, similarity step and quote limits in `docs/decisions.md` as a setting or a new rule version, and the ticket Results at the checked revision to Epic 28. Continue with [Epic 28](../epic-28-similarity-runtime/README.md) after review.

## Demo

Show two runs of the chosen model giving identical inferred lists, and the labelled-pairs bound.

1. The F6.4 spike runs the chosen model twice on one Mac over the approved text. The two inferred lists are identical, by record id and hundredths.
2. The labelling harness reads back at least 300 labels and reports the false-use count with its bound at 95% confidence.
3. Zero false uses in 300 or more pairs gives a bound below 1%.
4. `docs/decisions.md` names the model, its form, the floor, the step and the quote limits, each as a setting or a rule version.

## Reuse from earlier work

| Earlier work | What Epic 21 reuses |
|---|---|
| [E09-T04](../epic-09-scale-and-gate-c/tickets/E09-T04-model-comparison-spike.md) | The F6.4 spike in `spikes/similarity/`, its manual `similarity-models` job and the comparison of the two candidates on synthetic text. |
| [E09-T01](../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md) | `pneuma-similar`: scores as hundredths, the floor and the limit as parameters, and rebuild and swap. |
| [E13-T02](../epic-13-quotes/tickets/E13-T02-labelling-harness.md) | The labelling harness: pairs near both limits with the rule's verdict, labels read back, and the bound. |
| [E05-T02](../epic-05-rule-sets/tickets/E05-T02-evidence-set.md) | `min_words` (12) and `max_other` (3) as parameters of the evidence set, so a changed limit is a new version of the set. |

## Planning artifacts

- [Contract](epic-21.contract.yaml)
- [Hence SPL plan](epic-21-model-and-quote-limits.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E21-T01 · Compare the candidate similarity models on the Mac](tickets/E21-T01-model-comparison.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) | Planned |
| [E21-T02 · Label at least 300 reply and record pairs](tickets/E21-T02-quote-labelling.md) | engineer | [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E13-T99](../epic-13-quotes/tickets/E13-T99-finalise.md) | Planned |
| [E21-T03 · Set the inferred floor and the similarity step](tickets/E21-T03-floor-and-step.md) | engineer | [E21-T01](tickets/E21-T01-model-comparison.md) and [E21-T02](tickets/E21-T02-quote-labelling.md) | Planned |
| [E21-T04 · Record the model and limits decision](tickets/E21-T04-model-and-limits-record.md) | reviewer | [E21-T03](tickets/E21-T03-floor-and-step.md) | Planned |
| [E21-T99 · Finalise and hand off](tickets/E21-T99-finalise.md) | reviewer | [E21-T04](tickets/E21-T04-model-and-limits-record.md) | Planned |

Handoffs are whole-epic. E21-T01 and E21-T02 can start once their own foundation epic is accepted and the test text is approved. E21-T03 needs both, and E21-T04 records the owner's decision.
