# E57-T02 · Spike a fingerprint of term ids as a similarity fallback

## Record

```record
trace = "ticket-walk/0"
subject = "task:term-fingerprint"
context = "epic-57"
goal = "Third audit section 2.3 and design section 7. Measure a 64-bit fingerprint against the test model at finding near-copies."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-02"
says = "A 64-bit fingerprint is counted in whole numbers from a record's keyed term ids, holds no word, is derived, and goes when the record is erased. On the eval's records it is compared with the test model at finding near-copies and pastes: found, falsely matched, size and time. It feeds `inferred[]` alone: no hit, rule, grade or record tree reads it."
artifacts = [
  { path = "spikes/term-fingerprint/README.md" },
  { path = "development/epics/epic-57-borrowed-patterns/findings/02-term-fingerprint.md" },
  { path = "spikes/term-fingerprint/Cargo.toml" },
  { path = "spikes/term-fingerprint/Cargo.lock" },
  { path = "spikes/term-fingerprint/src/lib.rs" },
  { path = "spikes/term-fingerprint/src/fingerprint.rs" },
  { path = "spikes/term-fingerprint/src/figures.rs" },
  { path = "spikes/term-fingerprint/src/bin/figures.rs" },
  { path = "spikes/term-fingerprint/ref/fingerprint.py" },
  { path = "spikes/term-fingerprint/vectors.json" },
  { path = "spikes/term-fingerprint/figures.txt" },
  { path = "spikes/term-fingerprint/tests/fingerprint.rs" },
  { path = "spikes/term-fingerprint/tests/apart.rs" },
  { path = "spikes/term-fingerprint/tests/figures.rs" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "cargo test --manifest-path spikes/term-fingerprint/Cargo.toml --locked", by = "local" },
  { command = "python3 -I spikes/term-fingerprint/ref/fingerprint.py --check", by = "local" },
  { command = "cargo run --release --manifest-path spikes/term-fingerprint/Cargo.toml --locked -- --times", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E57-T01](E57-T01-patterns-decision.md).

**Origin** Third audit section 2.3 and design section 7. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. For each of 64 positions, add 1 for each distinct term id whose bit there is set and subtract 1 otherwise. The fingerprint's bit is set where the sum is above 0, and two fingerprints differ by the bits that differ.
2. Write vectors here. The audit's cannot be reproduced: it names a key and three sets of words without giving the words.
3. Measure on Epic 47's records beside the test model of `pneuma-similar`, and report where it fails: short records, shared common words, another language.
4. It shows that two records share words, as the similarity index can. Treat it the same way: sealed at rest, rebuilt from the log, erased with the record.
5. It counts differing bits and is no tree: the audit found the tree rule broken on 29,810 of 100,000 sampled triples. It never groups records for the record tree.

## Acceptance criteria

- [ ] RULE-57-02. A 64-bit fingerprint is counted in whole numbers from a record's keyed term ids, holds no word, is derived, and goes when the record is erased. On the eval's records it is compared with the test model at finding near-copies and pastes: found, falsely matched, size and time. It feeds `inferred[]` alone: no hit, rule, grade or record tree reads it.

## Verification

```sh
hence query explain ready-term-fingerprint development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
cargo test --manifest-path spikes/term-fingerprint/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

**Built, not closed (2026-12-23).** It waits for a CI run that passed; no box is ticked and the record is not pinned.

Built: `spikes/term-fingerprint/`, a crate outside the workspace with its own lock file, wired into nothing. `Fingerprint` is the rule of task 1 over the first eight bytes of each distinct keyed term id, in whole numbers; `Fingerprints` holds them by record id in memory, with a brute-force search ordered by differing bits and then id, and `erase`. `ref/fingerprint.py` is the rule a second time in Python's standard library and writes `vectors.json`: 8 sets of votes, 11 texts with their term ids and fingerprints, 5 pairs with their differing bits, and 3 fingerprints no tree holds. `src/figures.rs` measures it beside `TestModel` of `pneuma-similar`, and `figures.txt` is its report, which a test holds to a fresh run and to every figure the [README](../../../../spikes/term-fingerprint/README.md) and the [finding](../findings/02-term-fingerprint.md) quote. CI's `vectors` job gains two steps: the spike's tests, and the reference against `vectors.json`.

Measured, all on synthetic records: the 552 turns of Epic 47's person at its defaults, and a seeded set of the spike's own. The eval plants restated facts and no pastes, so the paste and edited-copy queries were made here from its records by fixed rules, and the finding says so. A whole paste is always at 0 bits (552 of 552), with 2 false matches, since two different records share a fingerprint. With one word changed, 8 bits finds 390 of 552 with 10,108 false matches, where the test model at 95 hundredths finds 396 with 2,736. On the seeded set, a copy with a tenth of its words changed is within 12 bits in 177 to 193 of 200 from 10 words up, with none falsely matched unless half the words are common (181 of 200, 2 false); the test model at 90 hundredths finds 195 to 200 with none. At 5 words it finds 117 of 200 at 12 bits. With half the words changed it finds 0 to 3 of 200 at 12 bits. A translated pair is 27 to 35 bits apart, as unrelated pairs are. Size: 8 bytes a record, 400,000 for 50,000; the test model's index for the 552 records is 75,162 bytes against 4,416. Time, by hand on one laptop in an optimised build, six runs over 50,000 records of 40 words: a query against all of them in 33,455 to 40,284 ns, against 6,044,526 to 8,106,711 ns for the test model; building all in 3,231 to 4,043 ms, of which the vote itself is 99 to 118 ms and the rest is working out the keyed ids, against 872 to 1,043 ms. The tree rule fails on 87,738 of 100,000 triples sampled from the eval's records (29,143 counting only the first and third record drawn).

Run by hand on 2026-12-23 and 24, which supports nothing until CI passes: the spike's 23 tests (15 in `tests/fingerprint.rs`, 4 in `tests/apart.rs`, 4 in `tests/figures.rs`); the reference's `--check`; `cargo fmt` and `cargo clippy` for the spike's manifest and the workspace; the scans (`leak`, `purity`, `deps`, `primes`, `deletes`); `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`; and the workflow tests under `tools/tests`, run as CI runs them: of 95, 91 pass, 2 are skipped and 2 fail on this Mac (`test_j22_cargo_is_called_for_the_named_test_in_the_copy` and `test_j1_open_fails_without_unshare_or_nsenter`), as they do on an untouched copy of the commit this branch was cut from.

Differs from the ticket: task 5 quotes the audit's 29,810 of 100,000 triples. Counted as the audit seems to have counted, by one side of each triple as drawn, the eval's records give 29,143 and the seeded set 29,992; counted on any side, 87,738 and 89,347. Both are reported. The audit's 88% of near-copies at 40 terms agrees in size with 177 of 200 here, but its records and setting were not given, so nothing of it is reproduced. Nothing is sealed, stored, rebuilt from a log or erased from a store here, since the spike stores nothing: those are written as requirements on any later use, and only the in-memory map's rebuild and erasure are tested. The spike is under none of `deny`, `mutants` or the workspace's clippy and fmt steps in CI, as the other spikes with their own manifests are not.

Remains: a CI run on the pushed branch, then the pin and the captures; [E57-T01](E57-T01-patterns-decision.md), which this depends on, is not closed here; and whether a build may leave the similarity model out stays the owner's.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
