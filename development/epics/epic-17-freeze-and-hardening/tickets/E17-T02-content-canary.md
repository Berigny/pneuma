# E17-T02 · F11.2a Content canary over everything the vault produces

## Summary

**Role** engineer. **Target** a content canary test in `pneuma-synth` over the log, events, reasons, run reports, errors and exports of every scenario. **Depends on** [E17-T01](E17-T01-contract-freeze-gate-d.md).

## Tasks

1. Plant canary texts in prompts, replies, tool inputs and outputs, and pastes, in every scenario.
2. Search the log, events, reasons, run reports, errors and exports each scenario produces for every canary text.
3. Run every scenario on MemLog and SqliteLog.

## Acceptance criteria

- [ ] RULE-17-04. Zero canary hits in the log, events, reasons, run reports, errors and exports.
- [ ] RULE-17-04. Every scenario plants canary texts in prompts, replies, tool inputs and outputs, and pastes.
- [ ] RULE-17-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-synth
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete content-canary development/epics/epic-17-freeze-and-hardening/epic-17-freeze-and-hardening.spl --agent engineer`.

## Notes

Step F11.2a in [foundation-steps.json](../../../../docs/foundation-steps.json). Risk 7 of [foundation 7.3](../../../../docs/foundation.md#73-risk-register) lists F11.2a among the steps that retire it, with no amendment ([finding 03](../findings/03-content-canary.md)).

The erasure canary of F5.2 ([E08-T03](../../epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md)) searches the vault after an erasure. This canary searches what every scenario writes.

Canary texts are synthetic, like all scenario text, and never text from a real conversation ([foundation 3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward)).

## Result

Pending. Ticket verification not run.
