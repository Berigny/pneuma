# E13-T02 · F7.2 Quote-pair labelling harness

## Summary

**Role** engineer. **Target** a binary in `pneuma-synth` that writes (reply, record) pairs for labelling and reads the labels back. **Depends on** [E13-T01](E13-T01-quote-check.md) and [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md).

## Tasks

1. Sample (reply, record) pairs from a synthetic vault whose quote check sits near its limits: 10 to 14 words, and 2 to 4 other records.
2. Write the pairs with the rule's verdict to a JSON file for a person to label.
3. Read the labels back, and report false uses with the bound that zero false uses in n pairs gives.
4. Add two fixtures: 300 labelled pairs with no false use, and the same with one false use.

## Acceptance criteria

- [ ] RULE-13-04. The 300-pair fixture with no false use reports a bound below 1% at 95% confidence.
- [ ] RULE-13-04. On a synthetic vault the harness writes pairs near both limits with the rule's verdict, and reads labels back.
- [ ] RULE-13-04. The fixture with a false use reports it.
- [ ] RULE-13-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-synth
```

## Notes

Step F7.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). "Quote-pair harness" in [foundation 3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward), and design 12 item 8 ([design](../../../../docs/design.md#still-to-decide)).

F7.2 needs F7.1 and F6.2 ([E09-T02](../../epic-09-scale-and-gate-c/tickets/E09-T02-record-generator.md)). Handoffs are whole-epic, so the plan waits for E09-T99.

Labelling at least 300 pairs needs a person and is [E21-T02](../../epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md)'s, run only with the owner's approval of the test text ([finding 02](../findings/02-labelling-needs-a-person.md)).

The fixtures' labels are synthetic, written for the test ([AGENTS.md](../../../../AGENTS.md)).

## Result

Pending. Ticket verification not run.
