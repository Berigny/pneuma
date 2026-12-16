# E14-T07 · Capture settings and recorded gaps

## Summary

**Role** engineer. **Target** the `capture-on`, `capture-off` and `not-captured` events in `pneuma-capture`, with the gap vectors. **Depends on** [E14-T01](E14-T01-turn-close.md).

## Tasks

1. Write `capture-on` and `capture-off` events when a project's hooks or a chat's capture mode is turned on or off.
2. At turn close, find a gap from the client's turn or prompt ids, or its transcript, where the hook gives them, and write `not-captured` with the session, the span and a cause: `capture-off`, `app-not-running`, `hook-lost` or `unknown`.
3. Treat turns written late from the hook spool ([E23-T02](../../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md)) as captured, not as a gap.
4. A gap counts nothing, changes no grade and is never read as an abstention.
5. Write the gap vectors: off then on writes both events and a `capture-off` gap; a skipped turn id writes a `hook-lost` or `unknown` gap; spooled turns make no gap; a client with no ids makes no gap and says gaps cannot be seen.

## Acceptance criteria

- [x] RULE-14-08. The gap vectors pass on MemLog and SqliteLog.
- [x] RULE-14-08. A gap changes no grade, count or recall result.
- [x] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the gap causes are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
cargo test --locked -p pneuma-capture
cargo mutants -p pneuma-capture
```

Record the revision and the CI run in the Result, then `HENCE_AGENT=engineer hence task complete capture-gaps development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Design 6, "Gaps are recorded"; [decisions](../../../../docs/decisions.md), 2026-12-12. Not a foundation step: it comes from the review of the BCP-2026 draft (section 3.1, capture at occurrence; section 7.1, an absent process is not proof of anything).

[E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)'s `session` view shows each gap. Which clients give turn ids is [E19-T01](../../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md)'s finding.

## Result

Done on 2026-12-16. The person's switch of capture is a new event, `HookEvent::CaptureSwitched`, for the project's hooks of a client or one chat. `capture-on` and `capture-off` are `setting` records with `capture` `on` or `off`, so no new kind: the project's replaces the scope's latest project setting, a chat's off replaces the setting that minted its key, and a chat's on is its capture mode; a switch to the state in force writes nothing. While the project's capture is off, a turn's hook events write nothing and are not met, and a card of an off chat writes nothing (`docs/contracts/capture.md`, section 11, readings 52 and 53). A turn event carries `Turn::prior`, what the client gives of the turn before; at a turn's first close, a turn before it that the capturer never met writes a new 25th profile kind, `not-captured`, first in the turn's batch: the session's key as subject, `{client, cause, after, before}` naming turn keys only, the cause `capture-off`, `hook-lost`, `app-not-running` or `unknown` (`schemas/pneuma/not-captured@1.json`; `docs/contracts/profile.md`, reading 39; capture readings 54 and 55). A turn written late, from the hook spool or after its turn closed, is met when it arrives and shows no gap. The session record gains `gaps`, `hidden` when the client gives no turn before, so a client with no ids says gaps cannot be seen; `session@1`'s hash changes, and the profile, capture, state and synth vectors are written again. `CaptureRule::ALL` adds `gap` and `capture-off`. The state fold reads no `not-captured` record (`docs/contracts/state.md`, reading 59; capture reading 56). `docs/decisions.md` records the readings and the gap causes ("Readings of capture settings and recorded gaps", 2026-12-16); E19-T01 has not run, and the thin MCP spike gives no turn before yet, so its sessions say `gaps: hidden`. The tests by criterion: the gap vectors W40 to W44, T18 and T19 through `vectors::scripted_sessions_on_mem_log`, `vectors::scripted_sessions_on_sqlite_log` and `vectors::pure_batches`, with `capture::a_restarted_capturer_writes_an_unknown_gap`, `capture::a_switch_to_the_state_in_force_writes_nothing`, `capture::without_the_gap_rules_nothing_is_dropped_or_recorded` and `capture::gap_cause_names_round_trip`; a gap counts nothing, `capture::a_gap_changes_no_grade_or_count`, `gaps::a_gap_changes_no_recall_result_on_mem_log` and `..._on_sqlite_log` in `pneuma-synth`, and the generator's check that W40 to W43 without their priors write no gap and the same turns, grades, scores and counts; `capture::the_first_event_that_gives_the_turn_before_decides_it` and `capture::a_gap_met_after_an_off_says_capture_off`; two hand mutants in `tools/hand_mutants.toml`. `cargo mutants --in-diff` over the change to the crates' sources tested 80 mutants: 50 caught, 26 unviable and 4 missed, three test gaps and one guard split in two, each closed; a second run over the three functions tested 30, 29 caught and 1 unviable, none missed (`docs/contracts/capture.md`, Mutants). No CI run had passed when it was built.

**Closed on 2026-12-16.** Pull request 32's CI and mutants runs passed 29 of 29 checks, after a merge of main that made `not-captured` the 25th kind, after `erasure-reapplied`, and renumbered its capture cases to W40-W44 and its readings to capture 52-56, state 59 and profile 39. Merged to main as `d569da3`, whose CI run 49761905233 passed 10 of 10 jobs; the record is pinned at that commit. The record held two claims for three criteria, so the close adds `rule-14-01`, citing the `rust`, `vectors`, `scan`, `macos` and `no-network` jobs whole; the other claims cite the `rust` job's `test-report-rust` by name. The plan's task `capture-gaps` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:capture-gaps"
context = "epic-14"
goal = "Capture going on and off, and turns the app missed, are events that change no grade."
commit = "d569da3ddc2c3f2caf2cca3c0dbeef037d7c9d03"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-08-events"
says = "On, off and missed turns are written as events with a cause."
artifacts = [{ path = "docs/design.md", section = "Writing", sha256 = "60fd324ee270682e097090cebaf2d28d12be6632322e0199e07d44c9ae9d6f1e" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test vectors --test capture", by = "local" }]
captured = [
  { run = "49761905233", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::vectors::pure_batches", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::vectors::leaving_out_any_capture_rule_fails_a_vector", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::capture::a_restarted_capturer_writes_an_unknown_gap", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::capture::a_gap_met_after_an_off_says_capture_off", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::capture::a_switch_to_the_state_in_force_writes_nothing", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-capture::capture::the_first_event_that_gives_the_turn_before_decides_it", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "vectors" },
]

[[claim]]
id = "rule-14-08-inert"
says = "A gap changes no grade, count or recall result."
artifacts = [{ path = "docs/design.md", section = "Writing", sha256 = "60fd324ee270682e097090cebaf2d28d12be6632322e0199e07d44c9ae9d6f1e" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test gaps", by = "local" }]
captured = [
  { run = "49761905233", job = "rust", test = "pneuma-capture::capture::a_gap_changes_no_grade_or_count", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-synth::gaps::a_gap_changes_no_recall_result_on_mem_log", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
  { run = "49761905233", job = "rust", test = "pneuma-synth::gaps::a_gap_changes_no_recall_result_on_sqlite_log", report = "765ee5a2b05f68f3766e320d49376cef835ca9ed598cbebf067aeb7b7fbae448" },
]

[[claim]]
id = "rule-14-01"
says = "Zero unexplained mutants, CI is green, the capture generator's --check passes, and the gap causes are recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants", sha256 = "f49f48d197cddf5214fdfbcd072bdd2a8c1225c6a384bfea11ed27db4a2f135a" }, { path = "docs/decisions.md", sha256 = "c7dd759b83bdf778a67ab8d80bf6780f151d41d37a4f5343ebab40411c730ca8" }]
checks = [{ command = "cargo mutants --in-diff", by = "local" }, { command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }]
captured = [
  { run = "49761905233", job = "rust" },
  { run = "49761905233", job = "vectors" },
  { run = "49761905233", job = "scan" },
  { run = "49761905233", job = "macos" },
  { run = "49761905233", job = "no-network" },
]
```
