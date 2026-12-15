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

- [x] RULE-14-02. MVP (p): every capture is in the signed log at its grade with no person action.
- [x] RULE-14-02. The capture vectors for close, siblings, copies and lateness pass, and every event delivered twice writes once.
- [x] RULE-14-02. Removing any `CloseCause` fails a test.
- [x] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the copy-group cut is recorded in `docs/decisions.md`.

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

Done on 2026-12-15.

Built turn close in full in `crates/pneuma-capture`, from the Python reference `tools/ref/capture.py` first: a turn closes by the next prompt (or another event of a new turn id), the session's end or the idle timeout, a setting in milliseconds read from the ticks' own times and never a rule input, and each delivery for a turn already closed is written at once as its own capture, flagged `late` when the end or the timeout closed the turn; a written batch is never reopened. Every version from repeated stops, rewinds and edits is its own record with the turn's key and prompt, the last before the close carried forward, a version equal to an earlier one witnessed by it, and the person's edit, a new `ReplyEdited` event, written with the person's id from the capturer's settings as a `human` actor. A display copy matching a version is its witness, and one that differs is its own `display-hook` capture named in a `display-differs` check. A prompt that closed a turn with no reply is kept with it, so a stop that arrives after its next prompt is closed at once with that prompt's `next-prompt` in its batch. `copy_groups` lists each batch's copy groups from the log and cuts a group past 128 turns as the decide reference's `copy_group` does, refusing with `copy-group` when the batch's own turns and the two earliest of each path pass it. `CloseCause::ALL` has a `without` seam, and `vectors::leaving_out_any_close_cause_fails_a_vector`, like the generator, shows that leaving out each cause changes a vector. `spikes/vectors/capture/turns.json` gains W13-W22 (W22 delivers every event of six scripts twice), T6-T13 and N1-N9; the thin refusals of siblings and other turn ids (R6-R8) are replaced by R6, an edit with no person set. The contract `docs/contracts/capture.md` and `docs/decisions.md` ("Readings of turn close in full", 2026-12-14) record the readings, among them the copy-group cut. A local `cargo mutants --in-diff` over the change tested 169 mutants: 119 caught, 38 unviable and 12 missed; seven of the misses were test gaps, now tested, four were equivalent code, now removed, and one is excluded as equivalent, and a second run over those functions caught all 40 of its mutants (contract, "cargo-mutants"). The capture's five hand mutants are killed. The three-turns spine is unchanged, and the thin capture's result is [E07-T05](../../epic-07-vault-and-spine/tickets/E07-T05-thin-capture.md), handed on by [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md).

**Closed on 2026-12-15.** Merged in `cccad36` from [pull request #18](https://github.com/Berigny/pneuma/pull/18), after main was merged into it in `81c5322`. CI run 49482625419 at `cccad36` passed 10 of 10 jobs, and the pull request's mutants run 49318284639 passed. The record is pinned at that commit. The first three claims cite the capture and vector tests from the `rust` job's report, with the report's sha256 pinned, and the vectors claim also cites the `vectors` job; the fourth cites the `rust`, `vectors` and `scan` jobs whole.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:turn-close"
context = "epic-14"
goal = "Every turn closes by the next prompt, the session's end or the idle timeout, with every version, display copy and late delivery written once as its own capture at its grade."
commit = "cccad365e6677fd9243c65fdcc583ea37812f61a"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-02-mvp-p"
says = "Every capture is in the signed log at its grade with no person action."
artifacts = [{ path = "docs/contracts/capture.md", section = "4. The capturer", sha256 = "2e9209f7df4bbcf7098c35de447a4de6adfe1754d7a114277573d6976b87e6e7" }, { path = "crates/pneuma-capture/src/capturer.rs", sha256 = "843bdee1827365a9cb59bde01cf12ce84b2fa810d075d678460a5cef4e835dda" }, { path = "crates/pneuma-capture/tests/capture.rs", sha256 = "c0da7c45f7ae74331d7a0f648ae11091632b82908d80d91b62834d1d4e57a98b" }]
checks = [{ command = "cargo test --locked -p pneuma-capture", by = "local" }]
captured = [{ run = "49482625419", job = "rust", test = "pneuma-capture::capture::each_capture_returns_its_record_ids_and_grade", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }]

[[claim]]
id = "rule-14-02-vectors"
says = "The capture vectors for close, siblings, copies and lateness pass, and every event delivered twice writes once."
artifacts = [{ path = "spikes/vectors/capture/turns.json", sha256 = "3a7718c374bf88bd703ca1f274a31dcd5b601ead10fb74b078bc076101490fca" }, { path = "tools/ref/capture.py", sha256 = "a8faeac8c0c322ab5d1de847bd8c0ec6ad69a72814a27eae2d3c8c1a980cf714" }, { path = "tools/make_capture_vectors.py", sha256 = "2a92aa2ce41f255307de7185d15221144607c76ccd65a281c91fc252be193ab5" }, { path = "crates/pneuma-capture/tests/vectors.rs", sha256 = "b57867722d36a778f4a1a96f8420438b0ba046400295b5a9acc58a6c3129bb89" }]
checks = [{ command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors", by = "local" }]
captured = [{ run = "49482625419", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "rust", test = "pneuma-capture::vectors::pure_batches", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "rust", test = "pneuma-capture::vectors::copy_groups_of_a_batch", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "vectors" }]

[[claim]]
id = "rule-14-02-removal"
says = "Removing any CloseCause fails a test."
artifacts = [{ path = "docs/contracts/capture.md", section = "4.7 Close causes", sha256 = "2370f3bb52564af2e2cde64353d64a8cbdc87140b893a17c2559d3162621f533" }, { path = "crates/pneuma-capture/tests/vectors.rs", sha256 = "b57867722d36a778f4a1a96f8420438b0ba046400295b5a9acc58a6c3129bb89" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test vectors leaving_out_any_close_cause_fails_a_vector", by = "local" }]
captured = [{ run = "49482625419", job = "rust", test = "pneuma-capture::vectors::leaving_out_any_close_cause_fails_a_vector", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }, { run = "49482625419", job = "rust", test = "pneuma-capture::capture::close_cause_names_round_trip", report = "a57db19afaf8f0677a09479ba521c003facee5c4ff76fbdb4ab5d6e54d410b62" }]

[[claim]]
id = "rule-14-01-mutants-and-cut"
says = "Zero unexplained mutants, CI is green, the capture generator's --check passes, and the copy-group cut is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Readings of turn close in full", sha256 = "649135719729b6ff3ffdfb5d78edbc6665314f482fe950b762949e98784d5f8f" }, { path = "docs/contracts/capture.md", section = "Mutants", sha256 = "a19fa7a38fc9210917a8d5c22faf475866a16f5fe5021aba32c8142cee05d7cd" }, { path = "tools/hand_mutants.toml", sha256 = "cd94212c8c86624693f0493aa4241b1a1c22726c3bc7b6448845e431f6524ad4" }]
checks = []
captured = [{ run = "49482625419", job = "rust" }, { run = "49482625419", job = "vectors" }, { run = "49482625419", job = "scan" }]
```
