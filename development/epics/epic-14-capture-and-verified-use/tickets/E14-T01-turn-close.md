# E14-T01 · F8.1a Turn close in full: siblings, display copies, idle timeout and lateness

## Summary

**Role** engineer. **Target** turn close in full in `pneuma-capture`, with `CloseCause::ALL`, and the capture vectors for close, siblings, copies and lateness in `spikes/vectors/capture/turns.json`. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md); inside this plan it is a root task (`no-deps-turn-close`).

## Tasks

1. Close a turn by a new prompt, by session end or by an idle timeout, which is a setting and never a rule input. Put a closing prompt in the same batch as the turn's `next-prompt` event.
2. Write every version from repeated stops, rewinds and edits as its own record, linked as a sibling. Carry forward the last version before the next prompt, and write a person's edit as a new record with a `human` actor.
3. Keep a display copy that matches the stopped reply as a witness. Keep one that differs as its own capture, named in a `check` fact.
4. Keep, per session, the prompts that arrived before the stop they close. Close a stop that arrives after its next prompt at once, with that prompt's `next-prompt` event in its batch.
5. Write a delivery for an ended session, or for a turn already closed by idle timeout, as its own capture flagged `late`, with `received_at` taken at ingest. Never reopen a written batch.
6. List each batch's copy groups from the log, and cut a group past 128 turns as the reference's `copy_group` does.
7. Add `CloseCause::ALL` with a removal test, and event scripts mapped to batches in `turns.json`.

## Acceptance criteria

- [ ] RULE-14-02. MVP (p): every capture is in the signed log at its grade with no person action.
- [ ] RULE-14-02. The capture vectors for close, siblings, copies and lateness pass, and every event delivered twice writes once.
- [ ] RULE-14-02. Removing any `CloseCause` fails a test.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the copy-group cut is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
cargo test --locked -p pneuma-capture
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-capture
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete turn-close development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Step F8.1a in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-capture`](../../../../docs/foundation.md#pneuma-capture-f4-thin-f8), "Turn close", "Late and out-of-order deliveries", "Siblings" and "Witness", and [5.9](../../../../docs/foundation.md#59-pneuma-capture).

F8.1a needs only F4.7 ([E07-T08](../../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md)), the spine and not gate C. Handoffs are whole-epic, so the plan waits for E07-T99.

Readings 74 and 80 of the [decide crate contract](../../../../docs/contracts/decide.md#readings) leave the cut of a copy group past 128 turns to F8.1a, and [state.md](../../../../docs/contracts/state.md#readings), reading 32, cuts it the same way in `pneuma-state` ([finding 03](../findings/03-handed-on-questions.md)).

Whether the hook side spools deliveries while the app is down is the app's question ([foundation 11](../../../../docs/foundation.md#11-deferred)). [E23-T02](../../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md) builds the spool.

## Result

Pending. Ticket verification not run.
