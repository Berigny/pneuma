# E17-T04 · F11.2c The MVP suite

## Summary

**Role** engineer. **Target** the MVP matrix suite in `pneuma-synth`, every scenario on both log kinds, and the nightly 50,000-record run. **Depends on** [E17-T01](E17-T01-contract-freeze-gate-d.md).

## Tasks

1. Build the MVP matrix suite, with one entry per MVP check of foundation 8.2 and the step or scenario that shows it.
2. Run every scenario on MemLog and SqliteLog.
3. Run the nightly 50,000-record run, and read its `timings.json` against gate C's limits.
4. Check that no reading in any crate contract is open without a default.
5. Mark the app-side halves of (a), (f), (h) and (r) as waiting for the app, each with the first-slice ticket that runs it.

## Acceptance criteria

- [ ] RULE-17-06. Every MVP check CI can run passes on MemLog and SqliteLog.
- [ ] RULE-17-06. The nightly 50,000-record run is within gate C's limits.
- [ ] RULE-17-06. No reading is open without a default.
- [ ] RULE-17-01. CI is green, the `no-network` job included.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo build --locked --release -p pneuma-synth
python3 -B tools/check_vectors.py
```

The `no-network` job and the nightly 50,000-record run are on GitHub Actions; record both runs, and read `timings.json` from the `scale` job's artefact. Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete mvp-suite development/epics/epic-17-freeze-and-hardening/epic-17-freeze-and-hardening.spl --agent engineer`.

## Notes

Step F11.2c in [foundation-steps.json](../../../../docs/foundation-steps.json). The MVP checks in [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks), and question 23 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner): the 50,000-record run is nightly and on demand.

Four checks need the real app ([finding 02](../findings/02-mvp-suite-scope.md)): [E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md) for (a) and (h), [E29-T03](../../epic-29-first-slice-acceptance/tickets/E29-T03-app-no-network.md) for (f) and [E29-T04](../../epic-29-first-slice-acceptance/tickets/E29-T04-real-model-check.md) for (r).

MVP (y), shuffling rules and facts, comes from F1 and F3.3a to F3.3f, and the suite runs those shuffle tests too.

## Result

Pending. Ticket verification not run.
