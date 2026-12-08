# E07-T05 · F4.4 pneuma-capture thin: hook events to one batch

## Summary

**Role** engineer. **Target** `crates/pneuma-capture` (thin) and `spikes/vectors/capture/turns.json`. **Depends on** [E07-T03](E07-T03-vault-reads.md), [E07-T04](E07-T04-secret-screen.md), [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md) and [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md).

## Tasks

1. Model hook events and `Capturer::on_event`, which returns `Written`.
2. Close a turn by the next prompt or session end, with the display-hook witness.
3. Run the screen on every stream the capture seals: the prompt, the reply, each tool input and output, pastes, display copies and card text.
4. Add the default place, grade inputs, a pure `build_batch` and idempotency keys through the vault's lookup.
5. Write the capture vectors for the spine's turns.
6. Capture two turns under a `ScriptClock` that repeats a reading, and two under one whose next reading falls in the same millisecond as the last batch's, and check that `pneuma-state` folds each pair as two write batches ([state crate contract](../../../../docs/contracts/state.md), reading 1; [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), question 28).

## Acceptance criteria

- [ ] RULE-07-04. Re-ingesting returns the original receipts and leaves the log head unchanged.
- [ ] RULE-07-04. The spine's capture checks (1-6) pass once F4.7 lands, check 5 as restated: re-ingesting creates no blob file.
- [ ] RULE-07-05. Each stream is screened before it is sealed.
- [ ] RULE-07-09. Two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to `pneuma-state`.
- [ ] RULE-07-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
cargo test --locked -p pneuma-capture
cargo test --locked -p pneuma-synth --test spine
cargo mutants -p pneuma-capture
```

The spine test exists from F4.7 ([E07-T08](E07-T08-three-turns-spine.md)). Run it then.

## Notes

Step F4.4 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-capture`](../../../../docs/foundation.md#pneuma-capture-f4-thin-f8), and checks 1 to 6 of [the spine](../../../../docs/foundation.md#61-the-spine-three-turns).

F4.4 needs F4.2b, F4.3, F3.6 ([E06-T04](../../epic-06-decide-and-state/tickets/E06-T04-state-replay.md)) and F3.2 ([E04-T03](../../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)). Handoffs are whole-epic, so the plan waits for E04-T99 and E06-T99.

Task 6 and its criterion take question 28's default, as F4.2a does ([E07-T02](E07-T02-vault-writes.md)). The question's alternative, a batch marker in the profile fixed at gate D, would remove them; the owner may still choose it before the profile freezes.

Capture in full, with siblings, lateness, cards and taint sources, is F8 ([E14-T01](../../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md)).

## Result

Pending. Ticket verification not run.
