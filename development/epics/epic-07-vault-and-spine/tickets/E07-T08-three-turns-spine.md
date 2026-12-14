# E07-T08 · F4.7 pneuma-synth scenario format and the three-turns spine

## Summary

**Role** engineer. **Target** `crates/pneuma-synth`: the `pneuma-scenario/0` format, the seeded pseudo-word generator, the runner, `scenarios/three-turns.json` and `tests/spine.rs`. **Depends on** [E07-T05](E07-T05-thin-capture.md), [E07-T06](E07-T06-thin-recall.md) and [E07-T07](E07-T07-thin-verify.md).

## Tasks

1. Define `pneuma-scenario/0` and the seeded pseudo-word generator (xorshift64*), stated so Python reproduces it.
2. Build the runner on MemLog and SqliteLog.
3. Write `scenarios/three-turns.json`, with expectations from the Python references, never from the Rust under test.
4. Add `rusqlite` as a dev-dependency at CER's exact version, for check 11's hand-edited log.
5. Write `tests/spine.rs` with the twelve checks of foundation 6.1.

## Acceptance criteria

- [x] RULE-07-08. Checks 1-12 pass on MemLog and SqliteLog.
- [x] RULE-07-08. A is Thin 60 `"2/9"`, B Established 120 `"4/9"` and C Thin 48 `"2/9"`, with place code `"18340530"` for all three and B's `also-b6` `"9927891870"`.
- [x] RULE-07-08. With the clock in period 5199, A and C roll off and B does not.
- [x] RULE-07-06. One changed byte of B's blob gives `none-verified` and `blob-altered` for B only, and a hand-edited log gives `log-invalid` for B only.
- [x] RULE-07-05. B's planted tool tokens are redacted with zero leftovers.
- [x] RULE-07-06. The export verifies offline.
- [x] RULE-07-01. CI is green, with the spine in the `rust` and `macos` jobs.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth --test spine
cargo run --locked -p pneuma-scan -- deps
cargo mutants -p pneuma-synth
```

`pneuma-scan deps` allows `rusqlite` only as `pneuma-synth`'s dev-dependency, at CER's version with `bundled`.

## Notes

Step F4.7 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 6.1](../../../../docs/foundation.md#61-the-spine-three-turns) gives the turns and the twelve checks, and [3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward) the format.

The spine stays green from F4.7 on (RULE-07-08). MVP (c), (d) and (p) rest on it in part ([foundation 8.2](../../../../docs/foundation.md#82-mvp-checks)).

CLAIM-07-01 is tested here.

Check 7's place at the core was settled at F4.5 ([E07-T06](E07-T06-thin-recall.md); [recall.md](../../../../docs/contracts/recall.md), reading 1): the query is not refused, it abstains `unknown-place` with no hit and nothing checked. The spine test checks that through the tool, beside `cites: "17"` refused with `cites-above-16`. `crates/pneuma-recall/tests/spine.rs` asks checks 7 to 9 of the state contract's scripted spine log through `recall`, with a stub verifier for check 9; this ticket asks them of the real vault.

## Result

Done on 2026-12-14. Built `docs/contracts/synth.md` and `crates/pneuma-synth`: the format `pneuma-scenario/0` (every count, seed and code a decimal string; text as printable ASCII, `utf8_hex` or seeded pseudo-words), the pseudo-word generator (xorshift64* over a table of 32 syllables whose consonants are no hex digit), and a runner that plays a scenario's capture, idle, recall, clock, export, verify and expect steps through the vault, capture, the fold, the exact index, recall and the verifier on a watched `MemLog` or `SqliteLog`, giving each step's outcome as JSON. The Python reference `tools/ref/synth.py` is the first implementation: `tools/make_synth_vectors.py` writes `spikes/vectors/synth/` (cases W1-W7, X1-X8, F1-F10) and `scenarios/three-turns.json`, every step's expectation and both plants from the reference's own modelled vault, never from the Rust; `--check` fails if either differs from a fresh run. `tests/spine.rs` runs foundation 6.1's twelve checks, one test each on `MemLog` and `SqliteLog` (24 tests), each first comparing every outcome it plays with the reference's: A Thin 60 `2/9`, B Established 120 `4/9`, C Thin 48 `2/9`; place code `18340530` for all three and B's `also-b6` `9927891870`, in no log line; A and C rolled off in period 5199 and B returned; one byte of B's blob gives `none-verified` and only `blob-altered` for B; a `log.db` edited through rusqlite with CER's six triggers dropped and created again gives `log-invalid` naming B and no other record, `none-verified` for B's word and verified hits for A's and C's; B's planted tool tokens redacted with no leftovers; and the export checked by `pneuma-verify-export` in a fresh process with an empty environment and HOME and no keys. rusqlite is a dev-dependency at `=0.43` with `bundled`, which `pneuma-scan deps` already allowed for this crate only; CI's `macos` job runs the spine in a step of its own, and the `rust` job with the workspace. No crate already on main needed a change. The contract's 15 readings are in `docs/decisions.md` (2026-12-14, "Readings of the spine"); one reads "`log-invalid` for B only" as "names B and no other record", since the verifier also reports what follows from B leaving the fact log: `profile-invalid` for the four records whose subject is B, `grade-mismatch` for C, and a projection `log-invalid` naming no record. A local `cargo mutants -p pneuma-synth` tested 335 mutants: 259 caught, 76 unviable, none missed and no timeouts, with two exclusions in `.cargo/mutants.toml` that can only time out; the first run's 25 misses and six timeouts are explained in the contract's "cargo-mutants" section.

**Closed on 2026-12-14.** Merged in `fee28c3` from [pull request #14](https://github.com/Berigny/pneuma/pull/14); CI run 49217772565 passed 10 of 10 jobs at `fee28c3`. The record is pinned at that commit. Each claim cites the spine's tests on `MemLog` and `SqliteLog` from the `rust` job's report, and the reference's from the `vectors` job's, with each report's sha256 pinned; the first and last claims cite the `macos` job, which runs the spine in a step of its own, and the last the `rust` job whole. `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49215731732 at `d30070f`, passed. The spine criteria that [E07-T05](E07-T05-thin-capture.md) (checks 1-6), [E07-T06](E07-T06-thin-recall.md) (checks 7-9) and [E07-T07](E07-T07-thin-verify.md) (check 10) left open are met by this run; each of those tickets says so in a note after its Result.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:three-turns-spine"
context = "epic-07"
goal = "Play one scripted session of three turns through capture, recall, the vault and the verifier on both logs, against expectations the Python reference wrote, and pass foundation 6.1's twelve checks."
commit = "fee28c342786743bc1fba5ad8e35913b559e8070"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-08-checks-1-12"
says = "Checks 1-12 of foundation 6.1 pass on MemLog and SqliteLog, each step's outcome equal to the Python reference's."
artifacts = [{ path = "docs/contracts/synth.md", section = "6. The spine", sha256 = "6ffa983ccbb9649ac74fb34edbb8e6964bcaaadebae39761692bc2d952459755" }, { path = "crates/pneuma-synth/src/runner.rs", sha256 = "f7f660f634ef1de15b0b3b724931d29c15ec1a63b48394597506281ddb42bfc5" }, { path = "crates/pneuma-synth/scenarios/three-turns.json", sha256 = "c4b56cbc5aa637cd4bcb0f9799436b0a4bf6e26ff07c7ee1128dea150860d1fe" }, { path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }, { path = "crates/pneuma-synth/tests/common/mod.rs", sha256 = "43c7455e9c458838a684806fc6206af34cddc7efc0347b45ea50735d33cd8f18" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine", by = "local" }, { command = "python3 -B tools/make_synth_vectors.py --check", by = "local" }]
captured = [{ run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_01_three_batches_one_commit_each", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_01_three_batches_one_commit_each", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_02_grades_as_of_the_last_seq", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_02_grades_as_of_the_last_seq", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_03_codes_from_the_walk_rule_never_in_the_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_03_codes_from_the_walk_rule_never_in_the_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_04_every_record_passes_the_profile_checker", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_04_every_record_passes_the_profile_checker", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_05_a_second_delivery_returns_the_first_receipts", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_05_a_second_delivery_returns_the_first_receipts", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_06_nothing_waits", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_06_nothing_waits", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_07_recall_and_its_use_facts", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_07_recall_and_its_use_facts", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_08_a_and_c_roll_off_in_5199", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_08_a_and_c_roll_off_in_5199", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_09_one_byte_of_b_s_blob", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_09_one_byte_of_b_s_blob", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_10_the_export_in_a_fresh_process", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_10_the_export_in_a_fresh_process", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_11_a_hand_edited_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_11_a_hand_edited_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_12_b_s_tool_tokens_are_redacted", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_12_b_s_tool_tokens_are_redacted", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "macos" },
            { run = "49217772565", job = "vectors", test = "ref.tests.test_synth.Spine.test_the_scenario_file_is_a_fresh_run", report = "379d86a29c671ea75e6150e201478097240ad1b72b96f59a7509186322c52b3f" }]

[[claim]]
id = "rule-07-08-grades-and-codes"
says = "A is Thin 60 2/9, B Established 120 4/9 and C Thin 48 2/9, with place code 18340530 for all three and B's also-b6 9927891870, from the walk rule and never in the log."
artifacts = [{ path = "docs/contracts/synth.md", section = "6. The spine", sha256 = "6ffa983ccbb9649ac74fb34edbb8e6964bcaaadebae39761692bc2d952459755" }, { path = "tools/make_synth_vectors.py", sha256 = "14a2a005fd742dcefff31f2fede59f080f02223ae0e5faf22f3d40abc3bc9dc8" }, { path = "crates/pneuma-synth/scenarios/three-turns.json", sha256 = "c4b56cbc5aa637cd4bcb0f9799436b0a4bf6e26ff07c7ee1128dea150860d1fe" }, { path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine check_02", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test spine check_03", by = "local" }]
captured = [{ run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_02_grades_as_of_the_last_seq", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_02_grades_as_of_the_last_seq", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_03_codes_from_the_walk_rule_never_in_the_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_03_codes_from_the_walk_rule_never_in_the_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" }]

[[claim]]
id = "rule-07-08-period-5199"
says = "With the caller's clock in period 5199, A's and C's words return nothing with rolled-off, and B's returns B."
artifacts = [{ path = "docs/contracts/synth.md", section = "4.5 The caller's clock", sha256 = "9e1b26ac499a97f21fbe2c28e193740337a6be74f45390396a997656144dfd7a" }, { path = "crates/pneuma-synth/scenarios/three-turns.json", sha256 = "c4b56cbc5aa637cd4bcb0f9799436b0a4bf6e26ff07c7ee1128dea150860d1fe" }, { path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine check_08", by = "local" }]
captured = [{ run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_08_a_and_c_roll_off_in_5199", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_08_a_and_c_roll_off_in_5199", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" }]

[[claim]]
id = "rule-07-06-blob-and-log"
says = "One changed byte of B's blob gives none-verified for B's word and blob-altered for B and nothing else; a hand-edited log.db, triggers dropped and created again through rusqlite, gives log-invalid naming B and no other record, none-verified for B's word, and verified hits for A's and C's."
artifacts = [{ path = "docs/contracts/synth.md", section = "5. Plants", sha256 = "0841a0347939e66eb0e096a5a3c891a3084b7bdb4f3c096eaf6aa2926756996a" }, { path = "crates/pneuma-synth/src/watched.rs", sha256 = "8ed39e417b7946b29ab47e8542425787ace47e5e309dc16bc40484b6ce42e481" }, { path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }, { path = "crates/pneuma-synth/tests/common/mod.rs", sha256 = "43c7455e9c458838a684806fc6206af34cddc7efc0347b45ea50735d33cd8f18" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine check_09", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test spine check_11", by = "local" }]
captured = [{ run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_09_one_byte_of_b_s_blob", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_09_one_byte_of_b_s_blob", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_11_a_hand_edited_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_11_a_hand_edited_log", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "vectors", test = "ref.tests.test_synth.Spine.test_the_plants_name_b_only", report = "379d86a29c671ea75e6150e201478097240ad1b72b96f59a7509186322c52b3f" }]

[[claim]]
id = "rule-07-05-tool-tokens"
says = "B's planted tool tokens are redacted before sealing, counted with zero leftovers, absent from the index, and leave B's grade and codes as they are without them."
artifacts = [{ path = "docs/contracts/synth.md", section = "6. The spine", sha256 = "6ffa983ccbb9649ac74fb34edbb8e6964bcaaadebae39761692bc2d952459755" }, { path = "crates/pneuma-synth/src/texts.rs", sha256 = "cb774e1f30d153809b3c6c93f9b6d8119560e046bead4c1dce5b4705b37a2cef" }, { path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine check_12", by = "local" }]
captured = [{ run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_12_b_s_tool_tokens_are_redacted", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_12_b_s_tool_tokens_are_redacted", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" }]

[[claim]]
id = "rule-07-06-export-offline"
says = "The export verifies offline: pneuma-verify-export over a copy of it, in a fresh process with an empty environment and HOME and no keys, passes and gives A's, B's and C's grades; a forged grade event and a hand-edited line fail; the canary search finds no captured text."
artifacts = [{ path = "docs/contracts/synth.md", section = "6. The spine", sha256 = "6ffa983ccbb9649ac74fb34edbb8e6964bcaaadebae39761692bc2d952459755" }, { path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }, { path = "crates/pneuma-synth/tests/common/mod.rs", sha256 = "43c7455e9c458838a684806fc6206af34cddc7efc0347b45ea50735d33cd8f18" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine check_10", by = "local" }]
captured = [{ run = "49217772565", job = "rust", test = "pneuma-synth::spine::mem::check_10_the_export_in_a_fresh_process", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" },
            { run = "49217772565", job = "rust", test = "pneuma-synth::spine::sqlite::check_10_the_export_in_a_fresh_process", report = "fc80d31b3c18f40856c2626d6b2d7b230aefac8f36e46d82b9a919930a4bc754" }]

[[claim]]
id = "rule-07-01-ci"
says = "CI runs the spine in the rust job with the workspace, in debug and release, and in the macos job through the test report's prefix."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "048963d4c3e2a2bba12b16695379c5372cbe71a5f6e3f8a352b3b17b0a389497" }, { path = "docs/contracts/ci.md", section = "9.1 Its steps", sha256 = "6b5c5bdb978f82e415f510ec7b9dafb5c86d68aca0e91958951db625ec57a755" }, { path = "crates/pneuma-synth/Cargo.toml", sha256 = "c9248cc7df42d07f2acc27406577163f58e3a669fe82d6ec79b4871795fba37a" }]
checks = [{ command = "python3 -I tools/check_workflow.py", by = "local" }, { command = "python3 -B tools/toolchain.py jobs", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- deps", by = "local" }]
captured = [{ run = "49217772565", job = "rust" },
            { run = "49217772565", job = "macos" }]
```
