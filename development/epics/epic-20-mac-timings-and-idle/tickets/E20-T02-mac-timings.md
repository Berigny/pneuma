# E20-T02 · Run the timing binaries on a Mac

## Summary

**Role** engineer. **Target** every measure the `scale` job times, run in release builds on the Mac, with median and p95 beside the Linux runner's `timings.json`. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md); inside this plan it is a root task (`no-deps-mac-timings`).

## Tasks

1. Build the timing binaries in release mode on the Mac at the revision of the latest green `scale` run.
2. Generate the 50,000-record synthetic vault with the generator, as the `scale` job does.
3. Run every measure of foundation 5.11, the quote check included, and write the Mac `timings.json`.
4. Put each median and p95 beside the Linux runner's, and mark each limit met or not.
5. For a limit not met, record the gap and put the amendment to the owner beside gate C's record.

## Acceptance criteria

- [ ] RULE-20-01. Mac timings recorded beside the Linux runner's.
- [ ] RULE-20-01. Each limit of foundation 5.11 is marked met or not on the Mac.
- [ ] RULE-20-01. The Mac run and the Linux run name the same revision.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
git rev-parse HEAD
cargo build --locked --release -p pneuma-synth
```

Run each timing binary as the `scale` job runs it ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)), and keep the Mac `timings.json` with the Linux one from that job's artefact in the Result. Then `HENCE_AGENT=engineer hence task complete mac-timings development/epics/epic-20-mac-timings-and-idle/epic-20-mac-timings-and-idle.spl --agent engineer`.

## Notes

[Foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c) sets the measures and limits for the Linux runner, and "Mac timings" waits in [foundation 11](../../../../docs/foundation.md#11-deferred).

The binaries are F6.3's ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)), with the quote check from F7.1 ([E13-T01](../../epic-13-quotes/tickets/E13-T01-quote-check.md)). Their names are as F6.3 builds them.

Gate C's rule for a missed limit is the Linux one: within 3 times, an amendment is recorded; beyond, wider work stops until the owner picks one. A Mac miss is recorded the same way ([finding 01](../findings/01-mac-timings.md)).

## Result

Pending. Ticket verification not run.
