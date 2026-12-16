# E08-T08 · Withdraw and restore a record

## Summary

**Role** engineer. **Target** the act schema, the fold's `withdrawn` view, the recall set's skip, capture's withdrawal and restore, the spike's `recall` and `get`, and the verifier's replay. **Depends on** [E08-T02](E08-T02-erasure-steps.md).

The person's everyday way to take a record out of use is to withdraw it: an appended event naming the record, which recall, `get` and the brief skip, saying `withdrawn`, until a later restore (design 6, "Withdrawal and erasure"; [decisions](../../../../docs/decisions.md), 2026-12-16). Nothing is changed or removed, and the record's grade and the counts it gave stay as they were. Erasure ([E08-T02](E08-T02-erasure-steps.md)) stays the rare act for content that must not remain.

## Tasks

1. Add `withdraw` and `restore` to the act schema's kinds, so each is an `act` by the person naming the record, with none `with` it ([profile.md](../../../../docs/contracts/profile.md), reading 38).
2. Give a record's view `withdrawn`, true when the latest `withdraw` or `restore` act naming it, by seq, is a `withdraw`; count neither act ([state.md](../../../../docs/contracts/state.md), reading 58).
3. Add the state `withdrawn` and its overturn condition on `eligible` to the recall set, the batch record's `withdrawn` member, and the candidate's in `pneuma-recall` ([decide.md](../../../../docs/contracts/decide.md), reading 91; [recall.md](../../../../docs/contracts/recall.md), reading 19).
4. Take `ActKind::Withdraw` and `ActKind::Restore` in capture: the person's alone, written alone, refused for an unknown, erased, already withdrawn or not withdrawn record ([capture.md](../../../../docs/contracts/capture.md), section 8.4 and reading 51).
5. Have the spike's `recall` skip a withdrawn record and its `get` refuse it, both with the code `withdrawn`; list no tool that withdraws or restores.
6. Check that the verifier replays both acts with no finding ([verify.md](../../../../docs/contracts/verify.md), reading 20).
7. Add the vectors and the Python reference for each: profile B7, state H61, decide L12, recall Q10, capture W38, W39, R11 and R12.

## Acceptance criteria

- [x] A withdrawal is an appended event, and no earlier byte changes: the log, the blobs and the map before it are unchanged.
- [x] Recall and `get` skip a withdrawn record with its code, and a restore brings it back from the next read.
- [x] The record's grade and the counts it gave are unchanged.
- [x] A model cannot withdraw or restore: its attempt is refused.
- [x] A withdrawal of an unknown or erased record is refused.
- [x] Replay of the log gives the same served set.
- [x] The verifier reports no finding.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-capture --test capture withdraw
cargo test --locked -p pneuma-recall --test withdrawal
cargo test --locked -p pneuma-verify --test withdrawal
cargo test --locked -p pneuma-state
cargo test --locked -p pneuma-rules
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test stdio withdrawn
python3 -B tools/check_vectors.py
python3 -B -m unittest discover -s tools/ref/tests -t tools
```

Record the revision and the CI run in the Result, then `HENCE_AGENT=engineer hence task complete withdrawal development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl --agent engineer`.

| Criterion | Tests |
|---|---|
| Appended, no earlier byte changes | `capture::a_withdrawal_is_appended_and_changes_no_earlier_byte_in_memory` and `_on_disk`; W38; the spike's `a_withdrawn_record_is_skipped_by_recall_and_get_until_the_person_restores_it` (blobs) |
| Recall and `get` skip it, a restore brings it back | `withdrawal::recall_skips_a_withdrawn_record_from_the_next_read_and_serves_it_again_once_restored` (`pneuma-recall`); the spike's test above; L12, L12-erased, Q10-withdrawn-beside-hit, Q10-withdrawn-alone |
| Grade and counts unchanged | `withdrawal::a_withdrawal_leaves_every_grade_and_count_as_it_was` (`pneuma-recall`); H61; W38's check; the capture test above |
| A model cannot | `capture::a_withdrawal_or_restore_is_the_person_s_alone_and_of_a_live_record`; R11; B7-withdraw-by-agent; the spike's test above, which finds no such tool |
| Unknown or erased refused | `capture::a_withdrawal_or_restore_is_the_person_s_alone_and_of_a_live_record`; R12 |
| Replay serves the same | `withdrawal::replay_of_the_log_serves_the_same` (`pneuma-recall`); the spike's test above, a second server folding the log again |
| No finding | `withdrawal::a_withdrawal_and_a_restore_give_no_finding_and_change_no_grade` (`pneuma-verify`); the spike's `verify` calls |

## Notes

Design 6, "Withdrawal and erasure", and its recall step 6; the owner's decision of 2026-12-16 in [decisions](../../../../docs/decisions.md). Not a foundation step: it comes from that decision.

An act, not a 24th kind: the act schema already carries the person's other acts on a record, a clearing among them (profile reading 36), and a kind of its own would add a schema, a hash and a fold path for the same shape. The act schema's hash changes, so every act's record id in the vectors changes with it; no shipped vault holds an act yet.

The viewer's withdraw and restore controls, and lineage shown beside a withdrawal, are [Epic 27](../../epic-27-viewer/README.md)'s; the brief arrives with F9 and reads the recall set's skip. Uses of a withdrawn record are still counted, since a withdrawal is not evidence against it (state reading 58).

## Result

Done on 2026-12-16. The act schema takes `withdraw` and `restore`, the fold gives `withdrawn`, the recall set skips it, capture writes both as the person's acts alone, the spike's `recall` and `get` say `withdrawn`, and the verifier replays both with no finding.

**Closed on 2026-12-16.** Pull request 30's CI and mutants runs passed. Merged to main as `01dcf7f`, whose CI run 49731146466 passed 10 of 10 jobs; the record is pinned at that commit. Each claim cites its tests in the `rust` job's `test-report-rust` by name; the spike's `recall`, `get` and tool-list tests are cited through the `macos` job whole, and the vectors through the `vectors` job. The plan's task `withdrawal` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:withdrawal"
context = "epic-08"
goal = "The person withdraws a record by an appended act that recall and get skip until a restore, and nothing written changes."
commit = "01dcf7f8df6ed87a80d7f2637a63609cb138e117"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "withdrawal-appended"
says = "A withdrawal is an appended event, and the log, blobs and map before it are unchanged."
artifacts = [{ path = "docs/contracts/capture.md", section = "8.4 Acts", sha256 = "044e540140beab64f0c37255b0fe82658708f34b1d3ad72de0a038a03ba3a350" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture withdraw", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-capture::capture::a_withdrawal_is_appended_and_changes_no_earlier_byte_in_memory", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "rust", test = "pneuma-capture::capture::a_withdrawal_is_appended_and_changes_no_earlier_byte_on_disk", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "vectors" },
]

[[claim]]
id = "withdrawal-skipped"
says = "Recall and get skip a withdrawn record with the code withdrawn, and a restore brings it back from the next read."
artifacts = [{ path = "rules/recall.toml", sha256 = "00e7dc4b45f415c2181452a5c67b5e81ebecdfa60a6ae6984d5944851cccffc5" }, { path = "spikes/mcp-thin/src/held.rs", sha256 = "19627a1dbba583efeb0f96aa3997db62921793eb234d91bbd7d0f02cf2171805" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test withdrawal", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-recall::withdrawal::recall_skips_a_withdrawn_record_from_the_next_read_and_serves_it_again_once_restored", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "macos" },
  { run = "49731146466", job = "vectors" },
]

[[claim]]
id = "withdrawal-grades-unchanged"
says = "The withdrawn record's grade and the counts it gave are unchanged."
artifacts = [{ path = "crates/pneuma-state/src/fold.rs", sha256 = "b66032c6cc4fe6f29725e3c6f4bfae5b8413865b16f3632cef4c09397fb2d125" }]
checks = [{ command = "cargo test --locked -p pneuma-state", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-recall::withdrawal::a_withdrawal_leaves_every_grade_and_count_as_it_was", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "vectors" },
]

[[claim]]
id = "withdrawal-person-only"
says = "A model cannot withdraw or restore: its attempt is refused."
artifacts = [{ path = "crates/pneuma-capture/src/capturer/adapt.rs", sha256 = "ac2cdbdf1cec374289c157f26e22788250563c31590facbfd857c515ad4cc167" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture withdraw", by = "local" }, { command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-capture::capture::a_withdrawal_or_restore_is_the_person_s_alone_and_of_a_live_record", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "macos" },
  { run = "49731146466", job = "vectors" },
]

[[claim]]
id = "withdrawal-live-record-only"
says = "A withdrawal of an unknown or erased record is refused."
artifacts = [{ path = "crates/pneuma-capture/src/capturer/adapt.rs", sha256 = "ac2cdbdf1cec374289c157f26e22788250563c31590facbfd857c515ad4cc167" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture withdraw", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-capture::capture::a_withdrawal_or_restore_is_the_person_s_alone_and_of_a_live_record", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "vectors" },
]

[[claim]]
id = "withdrawal-replay"
says = "Replay of the log gives the same served set."
artifacts = [{ path = "crates/pneuma-recall/tests/withdrawal.rs", sha256 = "a3184a648bb171b8e754a39ee3fc2aaf4b314cd1de4d9347f02439bf6eb0d633" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test withdrawal", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-recall::withdrawal::replay_of_the_log_serves_the_same", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
  { run = "49731146466", job = "macos" },
]

[[claim]]
id = "withdrawal-verifies"
says = "The verifier reports no finding over a vault with a withdrawal and a restore."
artifacts = [{ path = "docs/contracts/verify.md", section = "11.5 A withdrawal and a restore", sha256 = "3e1ac663c4f9678a0e22f1dca39b7f927bb7bb7cd5c4973f9e51e886063328b9" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test withdrawal", by = "local" }]
captured = [
  { run = "49731146466", job = "rust", test = "pneuma-verify::withdrawal::a_withdrawal_and_a_restore_give_no_finding_and_change_no_grade", report = "91b59372204581bda9c67ca82cc3428548ac6fe58fd96c6f7a321e951af16613" },
]
```
