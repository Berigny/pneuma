# E08-T05 · F5.4 erase-one scenario, seeded erasures and gate B

## Summary

**Role** engineer. **Target** `crates/pneuma-synth/scenarios/erase-one.json`, seeded erasures in every scripted session through SqliteLog, and gate B's note in `docs/decisions.md`. **Depends on** [E08-T03](E08-T03-erasure-canary.md) and [E08-T04](E08-T04-checkpoint-and-export.md).

## Tasks

1. Write the `erase-one` scenario: erasure of a cited record with a paste copy, the canary, the listed traces, the copy named in the result and the verifier's `erased`.
2. Interleave seeded erasures at random points in every scripted session, through SqliteLog.
3. Replay from logged check facts, compare with the written grades, and run the byte re-checks.
4. Take question 4's verifier part: list a cited erased record as erased, and the tombstone's events with ids only.
5. Record gate B in `docs/decisions.md`, or write the amendment to design 5 and 6 for the owner.

## Acceptance criteria

- [x] RULE-08-07. Gate B is recorded in docs/decisions.md.
- [x] RULE-08-07. Replay gives the written grades, with `erased` the only report.
- [x] RULE-08-07. If gate B does not hold, the amendment to design 5 and 6 (question 4) is written for the owner before F6.
- [x] RULE-08-01. Zero unexplained mutants, CI is green, and question 4's verifier part is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo test --locked -p pneuma-state
cargo test --locked -p pneuma-verify
```

Once gate B's result is in `docs/decisions.md`, the reviewer records it on the owner's Mac with `hence task assert '(given gate-b-recorded)' "$P" --agent reviewer --task erase-one-and-gate-b`, where `P=development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl`. If gate B does not hold, the reviewer asserts `erasure-replay-unproven` instead, and CLAIM-08-01 waits for the owner's amendment.

## Notes

Step F5.4 in [foundation-steps.json](../../../../docs/foundation-steps.json). Gate B is in [foundation 7.2](../../../../docs/foundation.md#72-gates), and the scenario in [6.2](../../../../docs/foundation.md#62-later-scenarios).

Question 4's fold part was taken at F3.5a ([decisions](../../../../docs/decisions.md#defaults-taken), 2026-12-07, and [state.md](../../../../docs/contracts/state.md#readings), reading 30). This step takes the verifier's part.

Gate B's result is recorded before Epic 09's F6.3 starts ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)).

## Result

Done on 2026-12-16. The runner takes two new steps, `checkpoint` and `erase` (`Vault::erase` with no kept key), and a `verify` outcome lists `erased`; the Python reference models both, its capture vault now keeping the last batch's time, a reading past it and checkpoints. `crates/pneuma-synth/scenarios/erase-one.json` pastes a canary, captures turn t1 with the canary as its reply, so t1 joins the paste, and turn t2 naming t1 as its previous turn; recalls t1, writes a checkpoint and an export, erases t1, recalls again and verifies a second export and the vault. Its tombstone names the paste as its one copy and lists `checkpoints`, `copies`, `entry`, `events`, `exports` and `object`; `tests/erase_one.rs` plays it on both logs, finds no canary text, hex or word in any file or path name under the run's folder, and gets `erased` `[t1]` and no finding from the verifier. `tests/erasures.rs` is gate B: the state contract's 55 scripted sessions written through a vault on `SqliteLog` with seeded erasures among their batches, 83 erasures in all, 10 of turns a verified use cites; and every scenario played twice with seeded erasures. The verifier's replay gives the written grades with no finding and nothing deferred, each erased record listed; every erased record keeps the items it counted and counts none after; and the byte re-checks give `blob-altered` and `blob-missing` for a live blob alone. Gate B found that the fold refused a vault's erasure of a prompt, so a vault holding one could not be verified; the fold and its reference now take an erasure of a prompt (state reading 56). `pneuma-verify`'s `tests/erasure.rs` takes question 4's verifier part over a record a quote cites. `docs/decisions.md` (2026-12-16) records gate B as holding, question 4's verifier part and the readings; the synth contract's section 8 and readings 31 to 34, verify reading 19 and state reading 56 hold them in full. Gate B holds, so no amendment to design 5 and 6 is written. No CI run has passed yet.

**Closed on 2026-12-16.** Pull request 28's CI and mutants runs passed. Merged to main as `92773f8`, whose CI run 49693632861 passed 10 of 10 jobs; the record is pinned at that commit. The claims cite the `rust` job's `test-report-rust` for the seeded-erasure, erase-one and verifier tests by name, and the `vectors`, `rust`, `scan`, `macos` and `no-network` jobs whole. Gate B holds. The fold's acceptance of a prompt's erasure (state reading 56) went in with this ticket and is open for the owner. The plan's task `erase-one-and-gate-b` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erase-one-and-gate-b"
context = "epic-08"
goal = "Erase a cited record with a paste copy in a scenario, interleave seeded erasures in every scripted session through SqliteLog, and show that replay gives the written grades with erased records only listed."
commit = "92773f817f645208a9d49c3bb1f4260e20d04ad9"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-07-recorded"
says = "Gate B is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Gate B: erasure replay holds", sha256 = "ef31dd4d9a0584e1fb0d800281b7c1c153e90474fe68dbdf5b64782465945839" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test erasures", by = "local" }]
captured = [
  { run = "49693632861", job = "rust", test = "pneuma-synth::erasures::seeded_erasures_in_every_scripted_session_replay_to_the_written_grades", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "rust", test = "pneuma-synth::erasures::seeded_erasures_in_every_scenario_replay_to_the_written_grades", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
]

[[claim]]
id = "rule-08-07-replay"
says = "Replay gives the written grades, with erased the only report."
artifacts = [{ path = "docs/contracts/synth.md", section = "8. Gate B: seeded erasures", sha256 = "51d30e1ff5d3e8e2d39226c9426b7ef87e50eda83287631255ec17aa1d4f5573" }, { path = "docs/contracts/synth.md", section = "6.3 Erase one", sha256 = "27685789ee8afe9e2a25f7114eb321d9bacc812125704646996237f9f8c147b5" }, { path = "crates/pneuma-synth/tests/erasures.rs", sha256 = "0a04004b2f2ee5e32cc1234a0621084430d831c81872aa046ac33e9ecd58d71c" }, { path = "crates/pneuma-synth/tests/erase_one.rs", sha256 = "f23f4a7d1830005c1b63507d1dc10bf74851c2bc6f9aea3ee0dc719b8446c188" }, { path = "crates/pneuma-synth/scenarios/erase-one.json", sha256 = "e3bee3aea12c00d464a91ef07a5b3246cb3ad3071e12f374da447af46533be12" }, { path = "crates/pneuma-state/src/log.rs", sha256 = "1419331ddba46f9df7f28852824dec925e4219da32b55ce7cfc720b4caaa54d4" }]
checks = [{ command = "cargo test --locked -p pneuma-synth", by = "local" }, { command = "cargo test --locked -p pneuma-state", by = "local" }, { command = "python3 -B tools/make_synth_vectors.py --check", by = "local" }]
captured = [
  { run = "49693632861", job = "rust", test = "pneuma-synth::erasures::seeded_erasures_in_every_scripted_session_replay_to_the_written_grades", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "rust", test = "pneuma-synth::erasures::seeded_erasures_in_every_scenario_replay_to_the_written_grades", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "rust", test = "pneuma-synth::erase_one::erase_one_on_mem_log", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "rust", test = "pneuma-synth::erase_one::erase_one_on_sqlite_log", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "vectors" },
]

[[claim]]
id = "rule-08-07-amendment"
says = "Gate B holds, so no amendment to design 5 and 6 is needed before F6."
artifacts = [{ path = "docs/decisions.md", section = "Gate B: erasure replay holds", sha256 = "ef31dd4d9a0584e1fb0d800281b7c1c153e90474fe68dbdf5b64782465945839" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test erasures", by = "local" }]
captured = [
  { run = "49693632861", job = "rust", test = "pneuma-synth::erasures::seeded_erasures_in_every_scripted_session_replay_to_the_written_grades", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "rust", test = "pneuma-synth::erasures::seeded_erasures_in_every_scenario_replay_to_the_written_grades", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
]

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and question 4's verifier part is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Defaults taken: question 4's verifier part", sha256 = "993ab4313693ef06d4751d740c1a4b4bfd70dd22551fbfffae2c7ddca2629fae" }, { path = "docs/contracts/verify.md", section = "11.4 An erasure by the vault", sha256 = "573a60072eea5a8fc2e87f184607a266f0cbc4e003a50d7766d8ff92687dc36b" }, { path = "crates/pneuma-verify/tests/erasure.rs", sha256 = "ee389a3a9ac9f2dbea2c0fee09847b489d2278c544f7d7f1bcf5fe5a48418b8a" }, { path = "docs/contracts/synth.md", section = "cargo-mutants", sha256 = "62531f7fb4a42e69ed8cc38f5acbd23303875c447f122741a871c3af61cf09f6" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test erasure", by = "local" }, { command = "cargo mutants --in-diff", by = "local" }]
captured = [
  { run = "49693632861", job = "rust", test = "pneuma-verify::erasure::a_cited_record_erased_is_listed_as_erased_and_its_events_hold_ids_only", report = "7abddb04a0b2f206f0effbe94f54c8bfe2185dbc5a523b496f65012f57fd41c9" },
  { run = "49693632861", job = "rust" },
  { run = "49693632861", job = "vectors" },
  { run = "49693632861", job = "scan" },
  { run = "49693632861", job = "macos" },
  { run = "49693632861", job = "no-network" },
]
```
