# E21-T02 · Label at least 300 reply and record pairs

## Summary

**Role** engineer. **Target** at least 300 (reply, record) pairs written by the F7.2 harness from the approved text, labelled by a person, with the false-use count and its bound. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E13-T99](../../epic-13-quotes/tickets/E13-T99-finalise.md); inside this plan it is a root task (`no-deps-quote-labelling`).

## Tasks

1. Check that `test-text-approved` holds, and keep the approved text in a folder outside the repository.
2. Run the F7.2 harness to write pairs near both limits: 10 to 14 words, and 2 to 4 other records.
3. A person labels at least 300 pairs, each as a true or a false use.
4. Read the labels back, and record the false-use count and its bound at 95% confidence.
5. Calibrate the 12-word limit and the three-record skip from the labels, and record any proposed change.

## Acceptance criteria

- [ ] RULE-21-03. At least 300 labelled pairs and the bound recorded.
- [ ] RULE-21-03. Zero false uses in 300 or more pairs report a bound below 1% at 95% confidence. A false use is reported with its pair id.
- [ ] RULE-21-01. Only pair ids, counts and labels with no content are committed.

## Verification

On the owner's Mac, from the repository root:

```sh
git status --porcelain
cargo test --locked -p pneuma-synth
```

Run the harness as F7.2 builds it ([E13-T02](../../epic-13-quotes/tickets/E13-T02-labelling-harness.md)), and keep its report in the Result. Then `HENCE_AGENT=engineer hence task complete quote-labelling development/epics/epic-21-model-and-quote-limits/epic-21-model-and-quote-limits.spl --agent engineer`.

## Notes

Item 8 in [design 12](../../../../docs/design.md#still-to-decide), "Quote limits" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and "Quote-limit labelling" in [foundation 11](../../../../docs/foundation.md#11-deferred).

The harness and its bound are F7.2's ([E13-T02](../../epic-13-quotes/tickets/E13-T02-labelling-harness.md)). The limits are parameters of the evidence set ([E05-T02](../../epic-05-rule-sets/tickets/E05-T02-evidence-set.md)), so a change is a new version of the set.

If a false use is found, the reviewer asserts `quote-limit-unproven`, and the change goes to the owner at [E21-T04](E21-T04-model-and-limits-record.md).

## Result

Pending. Ticket verification not run.
