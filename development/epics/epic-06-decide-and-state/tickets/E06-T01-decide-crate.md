# E06-T01 · F3.4 pneuma-decide crate: fact inputs, Decision API and shipped sets

## Summary

**Role** engineer. **Target** `crates/pneuma-decide`: `shipped()` with the six sets and hashes compiled in, the builders and their typed facts, the decisions with their stamps and each shipped set's rule-set record; and the hash half of `pneuma-scan rules`. **Depends on** [E05-T99](../../epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E03-T99](../../epic-03-profile-and-grades/tickets/E03-T99-finalise.md); inside this plan it is a root task (`no-deps-decide-crate`).

## Tasks

1. Write section 9 of the decide crate contract.
2. Build `shipped()` over the six sets, compiled in with `include_str!`, refusing the whole on a changed text, id or hash, or a checker finding.
3. Build the five builders and the decisions over a run, and each shipped set's rule-set record.
4. Compare every shipped and vector hash with CER's `canon::digest`, CER being a pinned dependency.
5. Make `pneuma-scan rules` compare each set's hash with the compiled-in one, and add the step to the `scan` job.
6. Add hand-list entries, and run cargo-mutants over the crate.

## Acceptance criteria

- [ ] RULE-06-02. Each shipped hash equals CER's canon::digest, and a changed rule file refuses to load.
- [ ] RULE-06-02. `pneuma-scan rules` runs in CI.
- [ ] RULE-06-01. Rust agrees on every named case, the hand mutants fail, zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-decide
cargo test --locked --release -p pneuma-decide
cargo run --locked -p pneuma-scan -- rules
python3 -B tools/hand_mutants.py decide:
cargo mutants -p pneuma-decide
```

## Notes

Step F3.4 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [decide crate contract](../../../../docs/contracts/decide.md#9-the-crate), section 9, gives the crate; the [scan crate contract](../../../../docs/contracts/scan.md#13-the-rule-set-check), section 13, the hash check.

Handoffs are whole-epic: this step needs F3.3f ([E05-T06](../../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md)), F2.2 ([E03-T02](../../epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md)) and F2.5 ([E03-T05](../../epic-03-profile-and-grades/tickets/E03-T05-grade-crate.md)), but the plan waits for E03-T99 and E05-T99.

## Result

Open. Committed at `943d46c` to `b8635ee`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The state review's second round of fixes changed the crate's tests: D27 runs each decided batch in the orders the state crate's every-order seam (`Order::Every`) tries, every combination of its lists' orders up to 8! of them (`4df831e`), and D39 and D40 are proptest properties over seeded orders and cut batches (`ada4f57`, `679679c`). Those fixes were rechecked and pushed to main at `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). It is the first review of F3.4. Its fixes to this step refuse an evidence set whose `day_secs` is not the profile's day (`5c1e5cc`), read D28's near misses at 2^53 - 1 (`152b594`) and call question 5's sixth reading the owner's decision in `thin_fact`'s doc comment (`02bdead`). They are committed on main but not yet pushed.

decide.md records the F3.4 run of 2026-12-07: D26 to D38 and X19 agree with every case of the five files, 198 decided and 152 refused; every hash, 2,158 of the engine's vectors and the 21 changed sets of V12, L11 and U2 beside the six shipped, equals CER's `canon::digest`; `tools/hand_mutants.py` killed the ten entries. cargo-mutants over `pneuma-decide`: 634 mutants, 7 excluded, 484 caught, 143 unviable, none missed or timed out. The first run missed 20: thirteen are killed by new tests, and seven are excluded as equivalent, each with its reason. The scan crate contract records the `--in-diff` run over F3.4's lines in `pneuma-scan`: 6 mutants, none missed. decide.md also records the run after those fixes, on 2026-12-08: D27 runs the 198 decided batches in 55,197 orders, and every one decides alike; and D39 and D40 pass their 256 generated cases each. After the milestone review's fixes, D26 agrees with 204 decided and 152 refused cases, D27 runs 55,210 orders, and the crate's 14 hand entries are killed.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:decide-crate"
context = "epic-06"
goal = "pneuma-decide loads only the shipped rule sets whose hashes equal CER's canon::digest, and decides every named case as Python does."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-06-02-hashes"
says = "Each shipped hash equals CER's canon::digest, and a changed rule file refuses to load."
artifacts = [{ path = "crates/pneuma-decide/src/shipped.rs", sha256 = "751ffd05702f8416df1e30cac41c60712e61c28e38ca32b47d46ec68c0096667" }, { path = "crates/pneuma-decide/tests/shipped.rs", sha256 = "0f28e93cad5319ec895d3ac422bd2d002dcd1037ac3081edbd2b602515af0b42" }, { path = "docs/contracts/decide.md", section = "9.1 The shipped sets", sha256 = "d1b338aac86f553bf50a673ac87729de91219896dd047306a5e16b1a8dad59c2" }]
checks = [{ command = "cargo test --locked -p pneuma-decide", by = "local" }, { command = "cargo test --locked --release -p pneuma-decide", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-06-02-scan-rules"
says = "pneuma-scan rules runs in CI."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "e2f45d7811975b4521fcf054bef460ad07c9a306dba1f3eedbeceaefb7da129d" }, { path = "crates/pneuma-scan/tests/rules.rs", sha256 = "ad5caf478efe3d04f147f6603d268a1b24ba08cdf6d27136490c34d63b1760aa" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- rules", by = "local" }]
captured = [{ run = "48942257594", job = "scan" }]

[[claim]]
id = "rule-06-01-agree-and-mutants"
says = "Rust agrees on every named case, the hand mutants fail, zero unexplained mutants, and CI is green."
artifacts = [{ path = "crates/pneuma-decide/tests/vectors.rs", sha256 = "3e2e90a74383e030367fcd5061225370781f4ad84f4c66ddfdaf138cb774f4c8" }, { path = "docs/contracts/decide.md", section = "cargo-mutants", sha256 = "18d871688bd68c092b4aa079a8f046c4e0d210fd64de7af9bd6fda92a2a34db4" }]
checks = [{ command = "cargo test --locked -p pneuma-decide", by = "local" }, { command = "cargo test --locked --release -p pneuma-decide", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- rules", by = "local" }, { command = "python3 -B tools/hand_mutants.py decide:", by = "local" }, { command = "cargo mutants -p pneuma-decide", by = "local" }]
captured = []
```
