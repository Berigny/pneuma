# E55-T01 · Number place paths so a place and all under it are one range

## Record

```record
trace = "ticket-walk/0"
subject = "task:path-order"
context = "epic-55"
goal = "Third audit section 4.1 and design section 7. Give each path one number that keeps a place and all under it together."
commit = "1e07b4281294cd64ec21b189a7e5f82a619645cb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-01"
says = "`pneuma-depth` gives each of the 18,278 paths the number 841 × x1 + 29 × x2 + x3, under which a place and every place under it are exactly one range. A test checks all 12,831,156 pairs of a place that can hold kinds and a path against the slot-by-slot answer, and the Python reference agrees on the vectors."
artifacts = [
  { path = "crates/pneuma-depth/src/lib.rs", sha256 = "471a483ec6a3985bf95a18fc48aab3f60047a6ff473b8c86f59d5df256a01308" },
  { path = "crates/pneuma-depth/tests/all_pairs.rs", sha256 = "b1e2996c436ce576c8ff96f24decdb05ab55f0f655a34b0830de0b436d18b789" },
  { path = "tools/make_codes_walks_vectors.py", sha256 = "5d0e7f7d01b2dab8bf368370ad760d49d88c93efca87c1d868130e23f7876635" },
  { path = "spikes/vectors/shared-depth.json", sha256 = "00c27b153bf3d418a6551396d78665e7bd5f5f983a4d455515402d4e70a31c16" },
  { path = "docs/spikes/codes-and-walks.md", section = "4.1 A path's number", sha256 = "da0d19c7c2fefe82ef986f98680da16690a4c4aee1e70a09265258a6e0cb9bdc" }
]
checks = [
  { command = "cargo test --locked -p pneuma-depth", by = "local" },
  { command = "cargo test --locked --release -p pneuma-depth --test all_pairs", by = "local" },
  { command = "python3 tools/check_vectors.py", by = "local" }
]
captured = [
  { run = "51448184441", job = "rust", test = "pneuma-depth::all_pairs::t16_every_place_with_an_empty_slot_against_every_path", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::all_pairs::t16_numbers_are_distinct_and_in_path_order", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::all_pairs::t16_number_and_range_vectors", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "vectors" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.1 and design section 7. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Add the number and a place's range to `pneuma-depth`, beside `z`, which stays as it is: z weighs the last slot most, this number the first. Whole numbers below 2^16.
2. Test every pair, and that the number is distinct for every path.
3. Add the vectors, recomputed on 2026-12-23: (1,0,0) is 841 with the range 841 to 1681; (1,3,0) is 928 with 928 to 956; (1,3,7) is 935; (12,0,0) is 10092 with 10092 to 10932; (12,5,0) is 10237 with 10237 to 10265; (26,26,26) is 22646.
4. It numbers paths only. No term id is ever given a place in it.

## Acceptance criteria

- [x] RULE-55-01. `pneuma-depth` gives each of the 18,278 paths the number 841 × x1 + 29 × x2 + x3, under which a place and every place under it are exactly one range. A test checks all 12,831,156 pairs of a place that can hold kinds and a path against the slot-by-slot answer, and the Python reference agrees on the vectors.

## Verification

```sh
hence query explain ready-path-order development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-depth
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `1e07b42`**, the merge commit on main that holds this work. CI run [51448184441](https://github.com/Berigny/pneuma/actions/runs/51448184441) at that commit passed in every job, the macOS job among them. Its `rust` job ran the three T16 tests the record cites by name, the every-pair comparison among them, and its `vectors` job found the vectors the Python reference writes equal to a fresh run. What was run by hand, below, is as it was and supports nothing.

**Built, not closed (2026-12-23).** `Path::number` gives 841 × x1 + 29 × x2 + x3 as a `u16`, and `Path::range` the first and last number of a place and every place under it: the place's own number, to that plus 840 for one slot, 28 for two and 0 for three. `z` and `shared_depth` are as they were. The Python reference has the same two functions and writes their vectors under `path_number` in `spikes/vectors/shared-depth.json`: the ticket's six paths and six more, the counts below, and a SHA-256 of all 18,278 numbers. The spike's note has them as section 4.1, with the test as T16.

Run by hand on one Mac, that day and into the next, which supports nothing until a CI run passes:

- `cargo test --locked -p pneuma-depth`: 9 passed, 1 ignored (T14, which an unoptimised build skips). The three new tests are in `tests/all_pairs.rs`: `t16_every_place_with_an_empty_slot_against_every_path`, `t16_numbers_are_distinct_and_in_path_order` and `t16_number_and_range_vectors`.
- The every-pair test compared 702 places with 18,278 paths, 12,831,156 pairs, and every one agreed with the slot-by-slot answer; 36,530 of them are a place with itself or a path under it. Unoptimised, the three tests together took about one second. With `--release`, T14 and the three passed, 4 of 4.
- The numbers are distinct, rise along path order, and run from 841 to 22,646; the highest end of a range is 22,706, below 2^16. Rust and Python give the same SHA-256 of the numbers, `133254108ebc688654d895642ee42240f4d3677e4a58c351027ac3acbeb3d95c`.
- `python3 tools/check_vectors.py`: every folder claimed and its 16 generators pass `--check`. The generator makes the every-pair comparison itself, which adds under two seconds to its run.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `pneuma-scan` `leak`, `purity`, `deps` and `primes`, `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`: no finding.

**Differs from the ticket.** Nothing in its figures: all six vectors, the 18,278 paths and the 12,831,156 pairs were recomputed and hold. Two things it does not say. A range's last numbers belong to no path, since slots stop at 26 and the weights are powers of 29: block 1's range ends at 1,681 and its last path, (1,26,26), is 1,621. And each case's range is written as a list of two numbers, because `pneuma-scan primes` read a number, a first and a last that were all 1,621, a lattice prime, as words mapped to primes. The record now lists the vector file, which the generator writes, and pins the note by its section.

**Remains.** A CI run that passes, then the pin and its `captured` jobs. cargo-mutants was not run by hand; the `mutants` workflow runs it over a pull request's changes. Nothing reads the number yet: the filter is E55-T05's, after the owner's decision and recall in full. The conclusion reverses if any pair of a place and a path disagrees with the slot-by-slot answer, or two paths share a number.
