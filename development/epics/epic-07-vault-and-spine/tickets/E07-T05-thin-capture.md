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

- [x] RULE-07-04. Re-ingesting returns the original receipts and leaves the log head unchanged.
- [x] RULE-07-04. The spine's capture checks (1-6) pass once F4.7 lands, check 5 as restated: re-ingesting creates no blob file.
- [x] RULE-07-05. Each stream is screened before it is sealed.
- [x] RULE-07-09. Two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to `pneuma-state`.
- [x] RULE-07-01. Zero unexplained mutants, and CI is green.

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

Done on 2026-12-14. Built `crates/pneuma-capture` (thin) and its contract, `docs/contracts/capture.md`: the hook-event model and `Capturer::on_event`, which returns the vault's `Written`; each session's open turn, closed by the next prompt of another turn id or the session's end; the display-hook witness, a differing display copy kept as its own `display-hook` turn with a `display-differs` check, and a display copy with no stop taken as the reply; the screen on every stream it seals (the prompt, the reply, each tool's input and output, a display copy, the closing prompt), each part redacted, scanned for leftovers and counted in the record's profile data; the stored parts layout of a blob; the stored default place and the grade inputs; a pure `build_batch` over a `ClosedTurn`; and keys through the vault's lookup, with three new vault reads (`holder`, `idem_key`, `witness_hash`). Each batch is folded into a `pneuma-state` fold as it lands, so each capture's grade is read at once. Pastes, cards, acts, taint sources' tools, siblings and late deliveries are refused with `later-step` until F8. The Python reference `tools/ref/capture.py` and `tools/make_capture_vectors.py` write `spikes/vectors/capture/turns.json` (W1-W10, R1-R8, P1-P6, S1-S2, T1-T5), which the crate reproduces record for record on `MemLog` and `SqliteLog`; the generator asserts the spine's A Thin 60, B Established 120 at `b1` also `b6`, C Thin 48, A's next prompt in A's batch, B's tool tokens redacted with zero leftovers, and a second delivery returning the first receipts. Task 6 is tested in `tests/capture.rs` under a vault clock that repeats a reading and one in the same millisecond, on both logs. Question 28's default and twenty readings are recorded, among them three departures from foundation 3.3's sketch (a tool's content carried and stored, `build_batch` returning records, no grade record in the batch) and a fold numbered from 1 over the vault's fact log; `docs/decisions.md` lists them under 2026-12-14. A local `cargo mutants -p pneuma-capture` tested 121 mutants: 76 caught, 45 unviable, none missed and no timeouts, with no exclusion, and a third run over `capturer.rs` after a rename found none missed in its 64; the first run's four misses are explained in the contract's "cargo-mutants" section. All four hand mutants of the capture are killed.

**Closed on 2026-12-14.** Merged in `0739726` from [pull request #10](https://github.com/Berigny/pneuma/pull/10), with E07-T06's in `94049c6`; CI run 49178351610 passed 10 of 10 jobs at `94049c6`. The record is pinned at that commit, and each claim cites the capture tests from the `rust` job's report and the reference's from the `vectors` job's, with each report's sha256 pinned; `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49173576216 at `cbbe1b0`, passed. The second criterion stays open: the scripted spine sessions pass checks 1 to 6 now, and its claim says only that, but the criterion asks for the spine test itself, `pneuma-synth --test spine`, which arrives with [E07-T08](E07-T08-three-turns-spine.md) and checks them again under its own RULE-07-08.

**Spine criterion met on 2026-12-14.** The spine test arrived with [E07-T08](E07-T08-three-turns-spine.md) and passes checks 1 to 6 on `MemLog` and `SqliteLog` (`pneuma-synth::spine::{mem,sqlite}::` `check_01` to `check_06`) in CI run 49217772565 at `fee28c3`, in the `rust` and `macos` jobs. Its evidence is E07-T08's record; this ticket's Result and record stand as written.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-capture"
context = "epic-07"
goal = "Turn hook events into one screened write batch per closed turn, through the vault's idempotency lookup, so a second delivery writes nothing and each capture's grade is known at once."
commit = "94049c60e5f0516fcc2ea3c988d321bb08e8048f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-04-reingest"
says = "Re-ingesting returns the original receipts and leaves the log head unchanged."
artifacts = [{ path = "docs/contracts/capture.md", section = "4. The capturer", sha256 = "3f7f4fdcbb379a8a1ae63200eb0393406bbfd8ee3f1e02c7313394e079fc11a8" }, { path = "crates/pneuma-capture/src/capturer.rs", sha256 = "c7be7c382cab653a2dbdfea1abc0f4f508566abae2e0ce3f299f11e119bad5b8" }, { path = "crates/pneuma-vault/src/reads.rs", sha256 = "7d9e9f6370c3c058ce3a36850c3da5d01548be3f32df1a2c340bfb836047018b" }, { path = "crates/pneuma-capture/tests/capture.rs", sha256 = "b9242dc29d7fad74d60da5104e04f447236315459db0f3ca7ee4d230327ff8a9" }, { path = "crates/pneuma-capture/tests/vectors.rs", sha256 = "67ad1d97658fc6646a3d3d2ded40b8dd1d980e7756d428edacac51babc99ea59" }, { path = "spikes/vectors/capture/turns.json", sha256 = "d1c0ab2886f9460c3ea573cdcf4b3fc679d25e5b01bdbeb1a5aab41268ea4b17" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture reingest", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors scripted_sessions", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-capture::capture::reingest_returns_the_original_receipts_on_mem_log", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::capture::reingest_returns_the_original_receipts_on_sqlite_log", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" }]

[[claim]]
id = "rule-07-04-spine-capture"
says = "The spine's capture checks (1-6) pass on the scripted spine sessions, check 5 as restated: re-ingesting creates no blob file. E07-T08's spine test runs them again."
artifacts = [{ path = "docs/contracts/capture.md", section = "5. The batch", sha256 = "83d993608c28d8bf37d9952d76cf6392f244d18cfed6477f37bd5240bf1c98a4" }, { path = "crates/pneuma-capture/src/batch.rs", sha256 = "6c5a2aafce61171416dae5994eda1c15d0f87b99c502e044e6cbd87d7336720f" }, { path = "tools/ref/capture.py", sha256 = "fee5947c239b9f1d2ad54e09804930605bcb333b08bff2b748fb0e6ae9920fae" }, { path = "tools/make_capture_vectors.py", sha256 = "511d8a282d5c827ed1b41d136ecfb4c9deb6bc44e00acb707ff61ad627b14a65" }, { path = "spikes/vectors/capture/turns.json", sha256 = "d1c0ab2886f9460c3ea573cdcf4b3fc679d25e5b01bdbeb1a5aab41268ea4b17" }, { path = "crates/pneuma-capture/tests/vectors.rs", sha256 = "67ad1d97658fc6646a3d3d2ded40b8dd1d980e7756d428edacac51babc99ea59" }]
checks = [{ command = "python3 -B tools/make_capture_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-capture", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::vectors::pure_batches", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::vectors::every_case_is_read", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "vectors", test = "ref.tests.test_capture.Capturer.test_the_spine", report = "6751bebd7e502af6aee19df6e45f2012b78c6d93b2d186d47712afa98b1165e0" }]

[[claim]]
id = "rule-07-05-streams"
says = "Each stream is screened before it is sealed."
artifacts = [{ path = "docs/contracts/capture.md", section = "3. The screen on every stream", sha256 = "de78f18ee67257975ae51b01d745cf53fc2f094f5908fb3bbf0f47eb7056090d" }, { path = "crates/pneuma-capture/src/streams.rs", sha256 = "0b9e61b7f4bbcf371ccd1a2867789eb918d91da4a45679e8c25c32f65f38cc11" }, { path = "crates/pneuma-capture/src/body.rs", sha256 = "9f597fe5ec1465b6572f046760de1f616944ffcb9965d7598cf720e7a381f861" }, { path = "crates/pneuma-capture/tests/capture.rs", sha256 = "b9242dc29d7fad74d60da5104e04f447236315459db0f3ca7ee4d230327ff8a9" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture every_stream_is_screened", by = "local" }, { command = "cargo test --locked -p pneuma-capture --test vectors screened_streams", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-capture::capture::every_stream_is_screened_before_it_is_sealed", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::vectors::screened_streams", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "vectors", test = "ref.tests.test_capture.Screen.test_each_stream_is_redacted_and_counted", report = "6751bebd7e502af6aee19df6e45f2012b78c6d93b2d186d47712afa98b1165e0" }]

[[claim]]
id = "rule-07-09-write-batches"
says = "Two captures under a ScriptClock that repeats a reading (and one within the same millisecond) are two write batches to pneuma-state."
artifacts = [{ path = "docs/contracts/capture.md", section = "6. Two write batches", sha256 = "2ddeede749275dba4e99a186cdb9d05fe9488eb6679cd33f1e09c4d622aa3ae9" }, { path = "docs/decisions.md", section = "2026-12-14", sha256 = "9a19f05897e9fd33d13001c37b20b40e6165489c84c5e55251d7d2fe7009c273" }, { path = "crates/pneuma-capture/src/capturer.rs", sha256 = "c7be7c382cab653a2dbdfea1abc0f4f508566abae2e0ce3f299f11e119bad5b8" }, { path = "crates/pneuma-capture/tests/capture.rs", sha256 = "b9242dc29d7fad74d60da5104e04f447236315459db0f3ca7ee4d230327ff8a9" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture two_write_batches", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-capture::capture::a_repeated_reading_gives_two_write_batches", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-capture::capture::a_reading_in_the_same_millisecond_gives_two_write_batches", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants", sha256 = "f31a8983a467453e9f0d991852a127bfa7937e9a08b67d16de06e15dbb3eda72" }, { path = "docs/contracts/capture.md", section = "Readings", sha256 = "32ef8f83641f26f90c00b73bc462b0dab1013d762318ca037adde5e20fbd8af5" }, { path = "docs/decisions.md", section = "2026-12-14", sha256 = "9a19f05897e9fd33d13001c37b20b40e6165489c84c5e55251d7d2fe7009c273" }, { path = ".cargo/mutants.toml", sha256 = "baffd17337ab7c3d3e095de880748406b2d338ff204e595ae81411fd2a8ac8f7" }, { path = "tools/hand_mutants.toml", sha256 = "9c64ef34853a051b38b4c164d88b7fc3fc3aeeac9d28ffae07dd43069aa6d0e1" }]
checks = [{ command = "cargo mutants -p pneuma-capture", by = "local" }, { command = "python3 -B tools/hand_mutants.py capture:", by = "local" }]
captured = [{ run = "49178351610", job = "rust" },
            { run = "49178351610", job = "vectors" },
            { run = "49178351610", job = "macos" },
            { run = "49178351610", job = "no-network" }]
```
