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
