# E20-T03 · Measure the idle pass on a Mac

## Summary

**Role** engineer. **Target** the idle pass on a synthetic 50,000-record vault on the Mac: a batch, a checkpoint, the index rebuild rate, a full recount after a rule-version change, and a day's run with a capture every second. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E16-T99](../../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md); inside this plan it is a root task (`no-deps-idle-pass-spike`).

## Tasks

1. Generate the 50,000-record synthetic vault on the Mac.
2. Time one idle-pass batch, the end-of-run checkpoint and the similarity index rebuild rate.
3. Change the rule version and time a full recount, resumable by batch.
4. Run a day with a synthetic capture every second while the pass runs. Record the capture wait at p95 and whether the pass finished.
5. Record each measure with the batch size and budgets used, the macOS version and the revision.

## Acceptance criteria

- [ ] RULE-20-03. Each idle-pass measure recorded on the Mac.
- [ ] RULE-20-03. The capture wait during a batch is recorded at p95 against 250 ms.
- [ ] RULE-20-03. The day's run records whether the pass finished under steady capture.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
cargo test --locked --release -p pneuma-idle
cargo build --locked --release -p pneuma-synth
```

Run the idle-pass timings as the `scale` job runs them ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)), then the day's run. Keep the outputs in the Result. Then `HENCE_AGENT=engineer hence task complete idle-pass-spike development/epics/epic-20-mac-timings-and-idle/epic-20-mac-timings-and-idle.spl --agent engineer`.

## Notes

The idle-pass spike in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and the idle-pass risk in [design 11](../../../../docs/design.md#11-risks).

The pass is F10.1's ([E16-T01](../../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md)), with budgets as settings and resume. The capture wait's limit is from [foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c).

The day's run takes a day of wall time. Keep the Mac awake and on power, and record any interruption with the run.

## Result

Pending. Ticket verification not run.
