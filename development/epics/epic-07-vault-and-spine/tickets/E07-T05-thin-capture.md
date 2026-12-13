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

In progress, on 2026-12-14. Built `crates/pneuma-capture` (thin) and its contract, `docs/contracts/capture.md`: the hook-event model and `Capturer::on_event`, which returns the vault's `Written`; each session's open turn, closed by the next prompt of another turn id or the session's end; the display-hook witness, a differing display copy kept as its own `display-hook` turn with a `display-differs` check, and a display copy with no stop taken as the reply; the screen on every stream it seals (the prompt, the reply, each tool's input and output, a display copy, the closing prompt), each part redacted, scanned for leftovers and counted in the record's profile data; the stored parts layout of a blob; the stored default place and the grade inputs; a pure `build_batch` over a `ClosedTurn`; and keys through the vault's lookup, with three new vault reads (`holder`, `idem_key`, `witness_hash`). Each batch is folded into a `pneuma-state` fold as it lands, so each capture's grade is read at once. Pastes, cards, acts, taint sources' tools, siblings and late deliveries are refused with `later-step` until F8. The Python reference `tools/ref/capture.py` and `tools/make_capture_vectors.py` write `spikes/vectors/capture/turns.json` (W1-W10, R1-R8, P1-P6, S1-S2, T1-T5), which the crate reproduces record for record on `MemLog` and `SqliteLog`; the generator asserts the spine's A Thin 60, B Established 120 at `b1` also `b6`, C Thin 48, A's next prompt in A's batch, B's tool tokens redacted with zero leftovers, and a second delivery returning the first receipts. Task 6 is tested in `tests/capture.rs` under a vault clock that repeats a reading and one in the same millisecond, on both logs. Question 28's default and twenty readings are recorded, among them three departures from foundation 3.3's sketch (a tool's content carried and stored, `build_batch` returning records, no grade record in the batch) and a fold numbered from 1 over the vault's fact log; `docs/decisions.md` lists them under 2026-12-14. A local `cargo mutants -p pneuma-capture` tested 121 mutants: 76 caught, 45 unviable, none missed and no timeouts, with no exclusion, and a third run over `capturer.rs` after a rename found none missed in its 64; the first run's four misses are explained in the contract's "cargo-mutants" section. All four hand mutants of the capture are killed. The second criterion, the spine's checks 1 to 6, waits for `pneuma-synth --test spine` (F4.7, E07-T08). Not yet closed: no CI run has passed on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-capture"
context = "epic-07"
goal = "Turn hook events into one screened write batch per closed turn, through the vault's idempotency lookup, so a second delivery writes nothing and each capture's grade is known at once."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-04-reingest"
says = "Re-ingesting returns the original receipts and leaves the log head unchanged."
artifacts = [{ path = "docs/contracts/capture.md", section = "4. The capturer" }, { path = "crates/pneuma-capture/src/capturer.rs" }, { path = "crates/pneuma-vault/src/reads.rs" }, { path = "crates/pneuma-capture/tests/capture.rs" }, { path = "crates/pneuma-capture/tests/vectors.rs" }, { path = "spikes/vectors/capture/turns.json" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture reingest", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors scripted_sessions", by = "local" }]
captured = []

[[claim]]
id = "rule-07-04-spine-capture"
says = "The spine's capture checks (1-6) pass once F4.7 lands, check 5 as restated: re-ingesting creates no blob file."
artifacts = [{ path = "docs/contracts/capture.md", section = "5. The batch" }, { path = "crates/pneuma-capture/src/batch.rs" }, { path = "tools/ref/capture.py" }, { path = "tools/make_capture_vectors.py" }, { path = "spikes/vectors/capture/turns.json" }, { path = "crates/pneuma-capture/tests/vectors.rs" }]
checks = [{ command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-capture", by = "local" }]
captured = []

[[claim]]
id = "rule-07-05-streams"
says = "Each stream is screened before it is sealed."
artifacts = [{ path = "docs/contracts/capture.md", section = "3. The screen on every stream" }, { path = "crates/pneuma-capture/src/streams.rs" }, { path = "crates/pneuma-capture/src/body.rs" }, { path = "crates/pneuma-capture/tests/capture.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture every_stream_is_screened", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors screened_streams", by = "local" }]
captured = []

[[claim]]
id = "rule-07-09-write-batches"
says = "Two captures under a ScriptClock that repeats a reading (and one within the same millisecond) are two write batches to pneuma-state."
artifacts = [{ path = "docs/contracts/capture.md", section = "6. Two write batches" }, { path = "docs/decisions.md", section = "2026-12-14" }, { path = "crates/pneuma-capture/src/capturer.rs" }, { path = "crates/pneuma-capture/tests/capture.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture two_write_batches", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants" }, { path = "docs/contracts/capture.md", section = "Readings" }, { path = "docs/decisions.md", section = "2026-12-14" }, { path = ".cargo/mutants.toml" }, { path = "tools/hand_mutants.toml" }]
checks = [{ command = "cargo mutants -p pneuma-capture", by = "local" }, { command = "python3 -B tools/hand_mutants.py capture:", by = "local" }]
captured = []
```
