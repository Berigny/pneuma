# Finding 02 · The harness is built here, and the labelling needs a person

- **Kind** Fact from the design and the plan's deferred items.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E13-T02, RULE-13-04 and CLAIM-13-02.

## What was checked

- Design 12 item 8 ([design](../../../../docs/design.md#still-to-decide)), and the last paragraph of the quote rule in [design 5](../../../../docs/design.md#5-the-grade).
- "Quote limits" in [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items), and "Quote-limit labelling" in [11](../../../../docs/foundation.md#11-deferred).
- "Quote-pair harness" in [foundation 3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward).

## What was found

| Part | Where it is done |
|---|---|
| The harness: sample pairs near both limits (10 to 14 words; 2 to 4 other records), write them with the rule's verdict, read labels back, report false uses and the bound | F7.2, here, on synthetic vaults only |
| Hand-labelling at least 300 reply and record pairs | [E21-T02](../../epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md), once the owner approves the test text. It needs a person. |
| Calibrating the 12 words and the three-record skip from the labels, and the 0.01 similarity step (design 12 item 8) | [E21-T02](../../epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md) for the limits and [E21-T03](../../epic-21-model-and-quote-limits/tickets/E21-T03-floor-and-step.md) for the step |
| The bound | Zero false uses in n pairs bounds the rate below 1% at 95% confidence for n of 300 or more (design 12 item 8, foundation 3.3). |

## Consequence

E13-T02 proves the harness on fixtures: 300 labelled pairs with no false use report a bound below 1%, and one with a false use reports it. No real text enters this epic, as AGENTS.md requires.
