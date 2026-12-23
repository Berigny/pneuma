# E55-T02 · Count the steps between two places

## Record

```record
trace = "ticket-walk/0"
subject = "task:steps-between"
context = "epic-55"
goal = "Third audit section 4.2 and design section 7. Tell a place's own kind from its cousins."
commit = "1e07b4281294cd64ec21b189a7e5f82a619645cb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-02"
says = "`pneuma-depth` gives the steps between two paths through the place they share: length(a) + length(b) − 2 × shared depth. It tells a place's own kind, 1 step, from its cousins, 4 steps, where shared depth gives 1 for both. Tests check the vectors, that it is a distance on every pair of one block's 703 paths, and the four-point rule of a tree on sampled paths, and the Python reference agrees."
artifacts = [
  { path = "crates/pneuma-depth/src/lib.rs", sha256 = "471a483ec6a3985bf95a18fc48aab3f60047a6ff473b8c86f59d5df256a01308" },
  { path = "crates/pneuma-depth/tests/depth.rs", sha256 = "7b12a59613198a191ec844ac80f1da3899c89b8c84f8dfb17c55736a60e3e853" },
  { path = "tools/make_codes_walks_vectors.py", sha256 = "5d0e7f7d01b2dab8bf368370ad760d49d88c93efca87c1d868130e23f7876635" },
  { path = "spikes/vectors/shared-depth.json", sha256 = "00c27b153bf3d418a6551396d78665e7bd5f5f983a4d455515402d4e70a31c16" },
  { path = "docs/spikes/codes-and-walks.md", section = "4.2 Steps between two paths", sha256 = "fe8ce1716a83c10a6ce69a7767ec91aa0f501eabae7cd151d99fdeab72c68f2d" }
]
checks = [
  { command = "cargo test --locked -p pneuma-depth", by = "local" },
  { command = "cargo test --locked --release -p pneuma-depth", by = "local" },
  { command = "python3 tools/check_vectors.py", by = "local" }
]
captured = [
  { run = "51448184441", job = "rust", test = "pneuma-depth::depth::t17_steps_vectors", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::depth::t17_steps_is_a_distance_on_every_pair_of_one_block", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::depth::t17_no_way_round_is_shorter_on_every_three_paths_of_one_block", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::depth::t17_steps_tell_apart_pairs_that_shared_depth_ties", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::depth::t17_the_four_point_rule_on_sampled_paths", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::depth::t17_steps_say_nothing_of_which_blocks_are_alike", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "vectors" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.2 and design section 7. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Add the function beside `shared_depth`, which stays as it is.
2. Add the vectors, recomputed on 2026-12-23: (1,0,0) and (1,3,0) are 1 step apart; (1,0,0) and (1,3,7), 2; (1,3,0) and (1,5,2), 3; (1,3,7) and (1,5,2), 4; (1,0,0) and (12,0,0), 2.
3. Count, in one block, the pairs shared depth leaves tied and steps tells apart. Of 237,627 pairs at shared depth 1, 26 are 1 step apart and 219,700 are 4.
4. Two blocks share no slot, so steps says nothing about which blocks are alike. Which modes two blocks share is the lattice's to say, in E55-T05.

## Acceptance criteria

- [x] RULE-55-02. `pneuma-depth` gives the steps between two paths through the place they share: length(a) + length(b) − 2 × shared depth. It tells a place's own kind, 1 step, from its cousins, 4 steps, where shared depth gives 1 for both. Tests check the vectors, that it is a distance on every pair of one block's 703 paths, and the four-point rule of a tree on sampled paths, and the Python reference agrees.

## Verification

```sh
hence query explain ready-steps-between development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-depth
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `1e07b42`**, the merge commit on main that holds this work. CI run [51448184441](https://github.com/Berigny/pneuma/actions/runs/51448184441) at that commit passed in every job, the macOS job among them. Its `rust` job ran the six T17 tests the record cites by name; the one over every three paths of a block is skipped by the unoptimised build and passed in the release build of the same job. Its `vectors` job found the vectors equal to a fresh run. What was run by hand, below, is as it was and supports nothing.

**Built, not closed (2026-12-23).** `steps(a, b)` in `pneuma-depth` gives length(a) + length(b) − 2 × shared depth, beside `shared_depth`, which is as it was. The Python reference has the same function and writes its vectors under `steps` in `spikes/vectors/shared-depth.json`: the ticket's five pairs, the 377 sample pairs of shared depth, one block's table of steps as a SHA-256, and that block's pairs counted by shared depth and steps. The spike's note has it as section 4.2, with the tests as T17. The work began on 2026-12-23 and the checks below ran on the 24th.

Run by hand on one Mac, which supports nothing until a CI run passes:

- `cargo test --locked -p pneuma-depth`: 16 passed, 2 ignored, the two that an unoptimised build skips. `cargo test --locked --release -p pneuma-depth`: 18 passed, none ignored. The new tests are in `tests/depth.rs`: `t17_steps_vectors`, `t17_steps_is_a_distance_on_every_pair_of_one_block`, `t17_no_way_round_is_shorter_on_every_three_paths_of_one_block`, `t17_steps_tell_apart_pairs_that_shared_depth_ties`, `t17_the_four_point_rule_on_sampled_paths`, `t17_steps_say_nothing_of_which_blocks_are_alike`, and two generated ones, `steps_count_the_places_not_shared` and `no_way_round_is_shorter`.
- The vectors: all 382 cases give their steps, the ticket's five among them, 1, 2, 3, 4 and 2.
- A distance on one block: on all 494,209 ordered pairs of block 1's 703 paths, steps are 0 only for equal paths, the same both ways round, and equal to a count made from the places themselves. On all 347,428,927 sets of three, going by way of the third is never shorter; that test runs in release only, where it took under a second, since an unoptimised build took several. Rust and Python give the same SHA-256 of the table, `a537b3041424ae861407c830e0ceb6de4d3d4cd85fff7869169daad41cc1e818`, and all 26 blocks have that table.
- The counts: one block has 246,753 pairs of different paths. At shared depth 1 there are 237,627: 26 at 1 step, 1,001 at 2, 16,900 at 3 and 219,700 at 4. At shared depth 2 there are 9,126: 676 at 1 step and 8,450 at 2.
- The four-point rule held on 200,000 sets of four paths drawn from all 18,278, on 200,000 drawn from one block, both from one fixed seed, and on all 531,441 sets of four of one kind's 27 paths. In 41,774 and 41,721 of the drawn sets the smallest of the three sums was below the other two, so the rule was not met by sums that never vary.
- Unoptimised, `tests/depth.rs` took about three seconds in all.
- `python3 tools/check_vectors.py`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `pneuma-scan` `leak`, `purity`, `deps` and `primes`, `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`: no finding.

**Differs from the ticket.** Nothing in its figures: the five vectors, 237,627, 26 and 219,700 were recomputed and hold. The record now lists the vector file and pins the note by its section. The check over every three paths is a test of its own that a debug build skips, as T14 is; CI's release tests run it.

**Remains.** A CI run that passes, then the pin and its `captured` jobs. cargo-mutants was not run by hand. Nothing reads the steps yet: `near` keeps its order until the owner's decision (E55-T04) and a new recall version, and the Python reference does not check the sets of three or of four. The conclusion reverses if any vector differs, any three paths of a block break the rule, or a sampled set of four breaks the four-point rule.
