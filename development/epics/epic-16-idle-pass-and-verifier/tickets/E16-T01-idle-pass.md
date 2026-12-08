# E16-T01 · F10.1 pneuma-idle pass

## Summary

**Role** engineer. **Target** `crates/pneuma-idle`, with `IdleStep::ALL` and `run_without`, and the idle expectations for small logs from `tools/ref/`. **Depends on** [E15-T99](../../epic-15-recall-in-full/tickets/E15-T99-finalise.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md); inside this plan it is a root task (`no-deps-idle-pass`).

## Tasks

1. Derive the run key from the start seq, the period, the rule-set hashes and the model version, as the profile's 32-hex `run` key.
2. Write `pneuma/idle-run@1` events for started, stopped (with the reason and what was left) and finished. Resume from the latest unfinished run in the log, reading as of its start seq.
3. Run the steps in log order: fold siblings, propose links from shared use, recount and write due events, update uncovered counts, and rebuild the similarity index beside the old one.
4. Take `Steps(n)`, `Writes(n)` and the batch size as settings that decide where a run stops, never what an event says.
5. Write one checkpoint at the end of a finished run.
6. Add `IdleStep::ALL` and `run_without` with a removal test, and the idle expectations from `tools/ref/` for small logs.

## Acceptance criteria

- [ ] RULE-16-02. MVP (t): a second run on the same log, rules and model appends nothing.
- [ ] RULE-16-02. A run stopped after k writes and resumed gives the same events as one run, for every k.
- [ ] RULE-16-04. Each finished run writes exactly one checkpoint, at its end.
- [ ] RULE-16-02. Removing any `IdleStep` fails a test.
- [ ] RULE-16-01. Zero unexplained mutants, CI is green, and the idle generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_idle_vectors.py --check
cargo test --locked -p pneuma-idle
cargo run --locked -p pneuma-scan -- deletes
cargo mutants -p pneuma-idle
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete idle-pass development/epics/epic-16-idle-pass-and-verifier/epic-16-idle-pass-and-verifier.spl --agent engineer`.

## Notes

Step F10.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-idle`](../../../../docs/foundation.md#pneuma-idle-f10), "Idle" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify), and the idle pass in [design 5](../../../../docs/design.md#5-the-grade).

F10.1 needs F9.1b ([E15-T02](../../epic-15-recall-in-full/tickets/E15-T02-similarity-half.md)) and F5.3 ([E08-T04](../../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)). Handoffs are whole-epic, so the plan waits for E08-T99 and E15-T99.

The [state crate contract](../../../../docs/contracts/state.md), reading 40: `due_events` lists a relink's recount itself, in the same list, so a relink and its recount are read at one seq and written in one write batch. Once a pass's list is written, a second `due_events` at the new head, in the same period under the same sets, lists nothing, as foundation 5.5 says. So the pass writes one list per pass; a pass that stops after a link event leaves the recount due at the new head, where the next pass lists it.

[profile.md](../../../../docs/contracts/profile.md#readings), reading 19: an `idle-run` event's subject is a 32-hex run key that F10.1 derives. Question 24's default has each finished run write a checkpoint, which bounds the unsigned tail the verifier counts ([E16-T03](E16-T03-full-verifier.md)).

The pass never opens a category, counts a model-written record's citation toward the cited record, counts a tainted record or deletes content. Scheduling by OS idle time waits for the app ([E23-T03](../../epic-23-app-and-ingester/tickets/E23-T03-idle-scheduling.md)), and the settings are measured on a Mac ([E20-T03](../../epic-20-mac-timings-and-idle/tickets/E20-T03-idle-pass-spike.md)).

## Result

Pending. Ticket verification not run.
