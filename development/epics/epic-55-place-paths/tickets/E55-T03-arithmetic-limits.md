# E55-T03 · Write down what this arithmetic must not be used for

## Record

```record
trace = "ticket-walk/0"
subject = "task:arithmetic-limits"
context = "epic-55"
goal = "Third audit section 3. Record three uses of the path and code arithmetic that give wrong answers."
commit = "1e07b4281294cd64ec21b189a7e5f82a619645cb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-03"
says = "The codes-and-walks spike says, with a test that recomputes a case for each, that the difference of two record codes is no distance, that grades are ordered only as fractions, and that a path's number orders places and nothing else. Each case shows the wrong use ranking unrelated records ahead of related ones, or reversing two grades."
artifacts = [
  { path = "docs/spikes/codes-and-walks.md", section = "4.3 What this arithmetic must not be used for", sha256 = "04d4f3cf03f0fb8fa921d2e1a8972c18aa17c8a1f5c2d050e70b386e99414d7c" },
  { path = "crates/pneuma-codes/tests/limits.rs", sha256 = "3fab6a0c21002fba4ce51489b57029eb352c27cc914c900f8ca71ddf0a6de748" },
  { path = "crates/pneuma-grade/tests/order.rs", sha256 = "93a15b33ef68359680ff2cfdc1e84a5a2ce803cb4b08b1c491c251b041d002b1" },
  { path = "crates/pneuma-depth/tests/limits.rs", sha256 = "27ae8e185d02b036621726f043fa831891f6b6246e7c7f185c9e656d0a5e0fbf" }
]
checks = [
  { command = "cargo test --locked -p pneuma-codes -p pneuma-grade -p pneuma-depth", by = "local" },
  { command = "cargo test --locked --release -p pneuma-codes --test limits", by = "local" },
  { command = "cargo test --locked --release -p pneuma-grade --test order", by = "local" },
  { command = "cargo test --locked --release -p pneuma-depth --test limits", by = "local" }
]
captured = [
  { run = "51448184441", job = "rust", test = "pneuma-codes::limits::t18_two_unrelated_records_look_nearer_than_a_record_and_itself", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-codes::limits::t18_the_table_over_every_pair_of_blocks", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-grade::order::t18_the_eleven_products_in_order_as_fractions", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-grade::order::t18_reducing_by_29_to_the_4th_reverses_26_of_55_pairs", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-grade::order::t18_no_power_of_29_keeps_the_order", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-grade::order::t18_the_wrong_use_puts_a_thin_record_above_a_durable_one", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::limits::t18_the_difference_of_two_numbers_is_no_distance", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" },
  { run = "51448184441", job = "rust", test = "pneuma-depth::limits::t18_the_29s_in_a_difference_of_numbers_are_not_shared_depth", report = "1f3b57cf8e98e50b156e723dd7ba68e10588d0d2ba1acc1a3f95363f15f1bf9c" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 3. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Recompute the audit's table here instead of trusting it: for each pair of top-level blocks at one citation, how often a prime divides the difference of their codes more often than it divides the difference of one block's codes at one and two citations. Keep one such pair as a vector.
2. Show that reducing the 11 exact grade products modulo 29^4 reverses 26 of their 55 pairs, as recomputed on 2026-12-23, so a grade is compared as a fraction, as `pneuma-grade` does.
3. State the three limits in the spike's text in plain words, and that codes stay for divisibility and verification.
4. Draft one line for AGENTS.md, under Meaning, for the owner in E55-T04. Do not edit AGENTS.md here.

## Acceptance criteria

- [x] RULE-55-03. The codes-and-walks spike says, with a test that recomputes a case for each, that the difference of two record codes is no distance, that grades are ordered only as fractions, and that a path's number orders places and nothing else. Each case shows the wrong use ranking unrelated records ahead of related ones, or reversing two grades.

## Verification

```sh
hence query explain ready-arithmetic-limits development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-codes -p pneuma-grade -p pneuma-depth
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `1e07b42`**, the merge commit on main that holds this work. CI run [51448184441](https://github.com/Berigny/pneuma/actions/runs/51448184441) at that commit passed in every job, the macOS job among them. Its `rust` job ran the eight T18 tests the record cites by name, which recompute a case for each of the three limits. What was run by hand, below, is as it was and supports nothing.

**Built, not closed (2026-12-23).** The spike's note states the three limits in its section 4.3, with a case for each, and that record codes stay for divisibility and verification. Three test files recompute the cases, as T18: `crates/pneuma-codes/tests/limits.rs` for the difference of two codes, `crates/pneuma-grade/tests/order.rs` for products compared as fractions, and `crates/pneuma-depth/tests/limits.rs` for the path's number. The work began on 2026-12-23 and the checks below ran on the 24th.

Recomputed here, by hand on one Mac, which supports nothing until a CI run passes:

- **Codes.** The codes are derived by `pneuma-codes` from the lattice and stay decimal strings: the test subtracts and divides on their digits. A Text record at one citation has 8473324860, an Images record at one citation 86245138980, and the Text record at two citations 3914676085320. The unrelated pair differ by 77771814120 and the related pair by 3906202760460, so the unrelated records are the nearer by size, and 2, 3 and 7 each divide their difference more often: three times against two, three against two, and twice against once. This pair is the vector kept. Divisibility answers rightly: the Text record's earlier code divides its later one, and neither unrelated code divides the other.
- **The table.** Over the 325 pairs of the 26 blocks, one citation each, the pairs whose difference a prime divides more often than it divides either block's own difference between one and two citations, for the core's ten primes 2, 3, 5, 7, 11, 13, 17, 19, 23 and 29: 325, 160, 81, 55, 26, 24, 25, 21, 12 and 14. Those primes divide a block's own difference 2, 2, 1, 1, 1, 1, 0, 0, 0 and 0 times, whichever block. Some prime does so for all 325 pairs. By size, 274 of the 325 differences are below both blocks' own.
- **Grades.** The 11 products, from the crate's `product` over the 64 triples, reduce under 29^4 = 707,281 to 0, 130,978, 261,956, 392,934, 523,912, 78,587, 340,543, 471,521, 157,174, 235,761 and 1, which reverses 26 of their 55 pairs. Under 29, 29² and 29³ it reverses 32, 28 and 24. The full product becomes 1, so a Durable record at (3, 3, 3) would sort below a Thin one at (1, 1, 1).
- **The path's number.** (1,26,26) and (2,0,0) share nothing and their numbers differ by 61; (1,0,0) and (1,26,26) are a block and a place under it and differ by 780. Counting 29s in a difference of numbers gives 2 for (1,0,0) and (2,0,0), whose shared depth is 0, and differs from the shared depth for 494,209 of the 987,715 pairs of different paths in two blocks.
- `cargo test --locked -p pneuma-codes -p pneuma-grade -p pneuma-depth` passed, with the nine new tests among them: three in `tests/limits.rs` of `pneuma-codes`, four in `tests/order.rs` and two in `tests/limits.rs` of `pneuma-depth`. Each of the three files also passed with `--release`.
- `python3 tools/check_vectors.py`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `pneuma-scan` `leak`, `purity`, `deps` and `primes`, `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`: no finding.

**Differs from the ticket.** Its one figure holds: 26 of 55. The audit's table did not arrive with its text, so the table above is this ticket's own and is compared with nothing. It is counted for the core's ten primes, where a block's own difference is divided the same number of times whichever block it is, and a pair counts when its difference is divided more often than both blocks' own. The ticket names two test files and three limits; the third limit's case is in a third file, in `pneuma-depth`, which holds the number, so the record lists it and the verification command runs that crate too. The vector is kept in the test and in the note, not in a vector file: the Python reference was not changed. The codes' figures were also recomputed by hand with the reference's `lattice_code`, and the products' with Python's fractions.

**A line for AGENTS.md, drafted for the owner in E55-T04.** Under "Meaning":

> - A record code answers divisibility and verification, and nothing else. The difference of two codes is never a distance, an exact product is compared only as a fraction, and a path's number orders places and says nothing more ([codes and walks](docs/spikes/codes-and-walks.md), section 4.3).

AGENTS.md is not edited here. The owner agreed to the line on 2026-12-24 and it was added under E55-T04 ([decisions](../../../../docs/decisions.md#five-answers-on-the-third-audits-work)).

**Remains.** A CI run that passes, then the pin and its `captured` jobs; the owner's word on the line above. cargo-mutants was not run, and no library code changed. The conclusion reverses if a derived code or a product differs from the figures above, or if the note's three statements stop matching what the tests recompute.
