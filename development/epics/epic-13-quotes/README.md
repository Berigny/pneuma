# Epic 13 · Quotes

**Status** Planned. Starts after acceptance of [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md). Milestone F7 has not started.

Build the quote check in pneuma-match and time it inside gate C, then build the quote-pair labelling harness. The labelling itself needs a person and belongs to Epic 21.

**Exit check** The quote check passes its vectors in Rust and Python and is timed within gate C's limit, and the labelling harness reports its bound.

**Entry** Accept [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md), and assert both handoffs in this plan. E13-T01 (F7.1) is the root task inside it.

**Handoff** Provide `pneuma-match` part 2 (quotes, `ScopeCounter`, the mirror rule and `QuoteCheck`), the match crate contract's part 2 and the quote vectors, the quote-check timing binary in the `scale` job, the labelling harness, gate C's quote-check re-check, the `docs/decisions.md` entry for question 9 and the ticket Results at the checked revision to Epics 14 and 21. Continue with [Epic 14](../epic-14-capture-and-verified-use/README.md) and [Epic 21](../epic-21-model-and-quote-limits/README.md) after review.

## Demo

Time the quote check at turn close in the scale job and run the harness on a 300-pair fixture.

1. `python3 -B tools/make_match_vectors.py --check` and `cargo test --locked -p pneuma-match` run the quote cases: 11 and 12 words, a span in two returned records, 2 and 3 other records in scope, siblings, the mirror rule, CRLF against LF and the first qualifying span.
2. The `scale` job times the quote check at turn close, a 2,000-word reply against 20 returned records, and its p95 is at most 100 ms.
3. The harness samples (reply, record) pairs near both limits from a synthetic vault and writes them with the rule's verdict.
4. Reading back a fixture of 300 labelled pairs with no false use gives a bound below 1% at 95% confidence. A fixture with one false use reports it.

## Reuse from earlier work

| Earlier work | What Epic 13 reuses |
|---|---|
| [E04-T03](../epic-04-place-and-match/tickets/E04-T03-match-part-one.md) | `pneuma-match` part 1: the compare normalisation, words and the text view, which quote spans read (match.md section 7). |
| [E05-T02](../epic-05-rule-sets/tickets/E05-T02-evidence-set.md) | The evidence set's parameters `min_words` (12) and `max_other` (3), which the quote finder and `ScopeCounter` apply. |
| [E09-T02](../epic-09-scale-and-gate-c/tickets/E09-T02-record-generator.md) and [E09-T03](../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) | The 50,000-record generator, the timing binaries, the `scale` job and gate C's record, to which F7.1 adds the quote check. |
| [E07-T08](../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md) | The scenario format and seeded pseudo-words, for the harness's synthetic vault. |

## Planning artifacts

- [Contract](epic-13.contract.yaml)
- [Hence SPL plan](epic-13-quotes.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E13-T01 · F7.1 pneuma-match quotes and the quote-check timing](tickets/E13-T01-quote-check.md) | engineer | [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) | Planned |
| [E13-T02 · F7.2 Quote-pair labelling harness](tickets/E13-T02-labelling-harness.md) | engineer | [E13-T01](tickets/E13-T01-quote-check.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) | Planned |
| [E13-T99 · Finalise and hand off](tickets/E13-T99-finalise.md) | reviewer | [E13-T02](tickets/E13-T02-labelling-harness.md) | Planned |

Handoffs are whole-epic. F7.1 needs only F3.2 and F6.3, and F7.2 needs F7.1 and F6.2, so both wait for E04-T99 and E09-T99.
