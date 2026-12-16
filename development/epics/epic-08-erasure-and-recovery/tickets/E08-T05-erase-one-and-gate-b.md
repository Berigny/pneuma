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

- [ ] RULE-08-07. Gate B is recorded in docs/decisions.md.
- [ ] RULE-08-07. Replay gives the written grades, with `erased` the only report.
- [ ] RULE-08-07. If gate B does not hold, the amendment to design 5 and 6 (question 4) is written for the owner before F6.
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and question 4's verifier part is recorded in `docs/decisions.md`.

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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:erase-one-and-gate-b"
context = "epic-08"
goal = "Erase a cited record with a paste copy in a scenario, interleave seeded erasures in every scripted session through SqliteLog, and show that replay gives the written grades with erased records only listed."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-07-recorded"
says = "Gate B is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Gate B: erasure replay holds" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test erasures", by = "local" }]
captured = []

[[claim]]
id = "rule-08-07-replay"
says = "Replay gives the written grades, with erased the only report."
artifacts = [{ path = "docs/contracts/synth.md", section = "8. Gate B: seeded erasures" }, { path = "docs/contracts/synth.md", section = "6.3 Erase one" }, { path = "crates/pneuma-synth/tests/erasures.rs" }, { path = "crates/pneuma-synth/tests/erase_one.rs" }, { path = "crates/pneuma-synth/scenarios/erase-one.json" }, { path = "crates/pneuma-state/src/log.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-synth", by = "local" }, { command = "cargo test --locked -p pneuma-state", by = "local" }, { command = "python3 -B tools/make_synth_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-08-07-amendment"
says = "Gate B holds, so no amendment to design 5 and 6 is needed before F6."
artifacts = [{ path = "docs/decisions.md", section = "Gate B: erasure replay holds" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test erasures", by = "local" }]
captured = []

[[claim]]
id = "rule-08-01"
says = "Zero unexplained mutants, CI is green, and question 4's verifier part is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Defaults taken: question 4's verifier part" }, { path = "docs/contracts/verify.md", section = "11.4 An erasure by the vault" }, { path = "crates/pneuma-verify/tests/erasure.rs" }, { path = "docs/contracts/synth.md", section = "cargo-mutants" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test erasure", by = "local" }, { command = "cargo mutants --in-diff", by = "local" }]
captured = []
```
