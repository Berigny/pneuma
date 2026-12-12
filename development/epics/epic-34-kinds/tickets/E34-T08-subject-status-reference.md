# E34-T08 · Write the subject status reference and its vectors

## Summary

**Role** engineer. **Target** a Python reference that classifies subject assertions by the contract's first-matching order, the vectors it writes, and a CI check of the spike. **Depends on** nothing outside this ticket. It can run now. E34-T04's Rust classifier must match these vectors.

[Finding 03](../findings/03-ontology-integration.md), I02, I03, I04 and I07.

## Tasks

1. Add `tools/ref/subject.py`. Give it the assertion shape of [subject walk contract §1](../../../../docs/contracts/subject-walk.md): subject key, predicate and arguments, context, coordinate, conflict key and evidence references, with provenance (`checked` or `inferred`). A coordinate is itself an assertion that can be claimed, opposed and revised; it carries no support for the claim it locates.
2. Move the spike's classifier into the reference and follow [contract §3](../../../../docs/contracts/subject-walk.md) in order, from the engine's fates:
   - `held`, with a derivation of checked premises and fixed rules only: **strictly established**; otherwise **defeasibly warranted**. A fixed rule over a default premise keeps the default's strength.
   - a held opposite under a declared conflict (this claim's head `blocked` by a fixed rival or `outranked`): **refuted**.
   - `undecided`: **unresolved**.
   - `overturned` with no held opposite: **defeated**.
   - no applicable candidate on either side: **unknown**.
   - **not applicable** only from a scope or schema check, never from a missing rule.

   A `fixed-conflict` run error fails the walk with that error and gives no status.
3. Add `tools/make_subject_vectors.py` writing `spikes/vectors/subject/`, and claim the folder in `tools/vectors.toml`. Cover at least: each of the seven statuses; a fixed rule over a default premise; the timeout case's three snapshots from the spike; **restoration** when a later snapshot removes the defeater; a new rival turning a warranted claim unresolved; a claim found inapplicable; a fixed-rule conflict; an inferred-only body that establishes nothing about the world; a coordinate claim that is revised while the claim it locates keeps its status.
4. Make `tools/spike_subject_walk.py` call the reference, so the spike and the vectors share one classifier. Add `tools/ref/tests/test_subject.py` running the spike's checks and the reference's own cases under the reference-tests job.
5. Add a test in `pneuma-rules` that loads `spikes/subject-walk.toml` and every rule file the vectors use, runs `pneuma_rules::check` on each, and compares a Rust run's fates with the vectors' recorded fates.

## Acceptance criteria

- [x] RULE-34-06. Every status in the contract appears in at least one vector, each produced by the first matching condition. An `outranked`, `blocked` or `undecided` head is never reported as unknown.
- [x] A restoration case shows a defeated claim warranted again, with the earlier trace kept.
- [x] `python3 tools/check_vectors.py` and the reference-tests job pass, and fail when the spike's rules or the expected statuses are changed by hand.
- [x] The Rust engine gives the same fate as the reference for every candidate in the subject vectors.

## Verification

Record the revision, the vector count by status and the check runs in the Result.

```sh
python3 -B tools/spike_subject_walk.py > /dev/null
python3 -B -m unittest discover -s tools/ref/tests -t tools -v
python3 tools/check_vectors.py
cargo test -p pneuma-rules --release
HENCE_AGENT=engineer hence task complete subject-status-reference development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

Synthetic records only. Use the conflict keys the contract names; declare each opposing assertion and its conflict in the rule text rather than inferring an opposite from a predicate name. Governed by the [decisions](../../../../docs/decisions.md) of 2026-12-11 (subject walks) and 2026-12-12 (constraint and adaptation, and outside tools' reports).

## Result

**Done on 2026-12-12.** Merged into main in `2336b5c`. CI then failed at `8da79ee` for reasons outside this ticket (the screen crate's format and lints, and the manifest test's missing screen folder), fixed in `31e7adc`, where GitHub Actions CI run 48968171591 passed 10 of 10 jobs. The record is pinned at `31e7adc`: the first three claims cite the run's `vectors` job (reference tests, which run `test_subject.py`, and every generator with `--check`), and the Rust claim cites its `rust` job (`cargo test --workspace`, which runs `crates/pneuma-rules/tests/subject.rs`). The task is completed in Epic 34's plan.

Two points from review:

- The vectors are in `spikes/vectors/subject-walk/`, not the `spikes/vectors/subject/` that task 3 names, matching the contract's name. `31e7adc` corrected the generator's docstring to say so.
- The third criterion's "fail when changed by hand" rests on `make_subject_vectors.py --check` regenerating the vectors from the spike's rules, so a hand edit to either side gives a mismatch. No test edits them to show it.

The engineer's report follows.

Implemented on branch E34-T08 at commit 9c21f37 (with this Result at the tip). Added `tools/ref/subject.py` with the assertion shape and the contract's first-matching classifier; moved `tools/spike_subject_walk.py` onto it; added `tools/ref/tests/test_subject.py`; added `tools/make_subject_vectors.py` writing `spikes/vectors/subject-walk/statuses.json` and `revisions.json`; and added `crates/pneuma-rules/tests/subject.rs` to compare Rust fates with the vectors.

Vector cases by status (21 total): strictly-established 2, defeasibly-warranted 8, refuted 2, unresolved 2, defeated 2, unknown 3, not-applicable 1, fixed-conflict error 1.

Hand checks run:
- `python3.13 -B tools/spike_subject_walk.py > /dev/null` passed.
- `python3.13 -B tools/make_subject_vectors.py --check` passed.
- `python3.13 -B tools/check_vectors.py --claims-only` passed.
- `python3.13 -B -m unittest discover -s tools/ref/tests -t tools -v -k subject` passed (11 tests).
- `python3.13 -B -m unittest discover -s tools/ref/tests -t tools` passed (428 tests).
- `PATH="$HOME/.cargo/bin:$PATH" cargo test -p pneuma-rules --release` passed, including `subject.rs`.
- `PATH="$HOME/.cargo/bin:$PATH" cargo run --locked -p pneuma-scan -- leak` reported no findings.

`captured` is empty because no CI run has completed yet, so the record is not pinned.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:subject-status-reference"
context = "epic-34"
goal = "Classify subject assertions by the contract's first-matching order, write checked subject vectors, and match Rust fates."
commit = "31e7adc3ab1fa7613ca327ae8c7a54c7d92586d2"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-34-06"
says = "Every status in the contract appears in at least one vector, each produced by the first matching condition, and an outranked, blocked or undecided head is never reported as unknown."
artifacts = [{ path = "tools/ref/subject.py", sha256 = "d1827e5d90f1b4affad227da4f9da47d82a23d5838cfc181c4f7ca3ff421377a" }, { path = "spikes/vectors/subject-walk/statuses.json", sha256 = "bd344e3b9c31ae1037dcc0e6063a9f74ba24d14f8383079b32018c877952b55d" }, { path = "docs/contracts/subject-walk.md", section = "1. Input and scope", sha256 = "2e7fa8bb556a7f650cad99588c5eb5ff3916df72d157100a8034f7b9bf9d0403" }, { path = "docs/contracts/subject-walk.md", section = "3. Derivation and carry-forward", sha256 = "8c3cde1f882d31c94e3ab730b4728cc4049f392d24a124d4d7ec7f5c634b3b0f" }, { path = "docs/design.md", section = "Subject walks", sha256 = "f159fafcfdaef882e12412e7a5f408d87f4444655d21acb2033a2df34c5dcfe1" }]
checks = [{ command = "python3.13 -B tools/spike_subject_walk.py > /dev/null", by = "local" }, { command = "python3.13 -B tools/make_subject_vectors.py --check", by = "local" }, { command = "python3.13 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "python3.13 -B tools/check_vectors.py --claims-only", by = "local" }, { command = "python3.13 -B -m unittest ref.tests.test_manifest ref.tests.test_subject", by = "local" }]
captured = [{ run = "48968171591", job = "vectors" }]

[[claim]]
id = "restoration-keeps-earlier-trace"
says = "A restoration case shows a defeated claim warranted again, with the earlier trace kept."
artifacts = [{ path = "tools/make_subject_vectors.py", sha256 = "d4069bde86945ec97fc85a5837079036f884148459061c35fddaf062e98c809d" }, { path = "spikes/vectors/subject-walk/revisions.json", sha256 = "208ce0e465585c98dc43ce31997d139be49be60d0f4ba94015ee555c063a2788" }, { path = "docs/contracts/subject-walk.md", section = "4. Portable evidence and revision", sha256 = "f9b6cc7e16782d7ed281fbadf6a0241a93aebc25a490189ac6027c496775c211" }, { path = "docs/contracts/subject-walk.md", section = "5. Conformance", sha256 = "34cad1abbefb9e4454d424fb2b28d417b2ce301f5f1ef5103ecc5f56d614b722" }]
checks = []
captured = [{ run = "48968171591", job = "vectors" }]

[[claim]]
id = "vectors-and-reference-tests"
says = "check_vectors.py and the reference-tests job pass, and fail when the spike's rules or expected statuses are changed by hand."
artifacts = [{ path = "tools/vectors.toml", sha256 = "552bd5d6424f11c15e50c839b3dc48d04f2d665d0ffa51d568e938e6998d0cbe" }, { path = "tools/spike_subject_walk.py", sha256 = "b334a350cfe53346248966b2d912ac79265cbd7a5d68c70b6a5921efcc6907f8" }, { path = "tools/ref/tests/test_subject.py", sha256 = "6b892d6a9ccc3a0fffd569b2e96989c66ee10872e4978911b2adeef6b2ff410c" }, { path = "tools/ref/tests/test_manifest.py", sha256 = "c9bfe272dc125c6bf3d88229a2ba0325551f7ad584afed01a103a4a0ca49c594" }, { path = "spikes/subject-walk.toml", sha256 = "b89dc3f6500e4b515d5730f0c3686832f5d576322dac3712c3f0b0acc3bd2a53" }]
checks = []
captured = [{ run = "48968171591", job = "vectors" }]

[[claim]]
id = "rust-matches-reference-fates"
says = "The Rust engine gives the same fate as the reference for every candidate in the subject vectors."
artifacts = [{ path = "crates/pneuma-rules/tests/subject.rs", sha256 = "2047a934978638455f1e6658ad328203f06e8eefa76a92f71ea5157c91f6f0a3" }, { path = "spikes/vectors/subject-walk/statuses.json", sha256 = "bd344e3b9c31ae1037dcc0e6063a9f74ba24d14f8383079b32018c877952b55d" }, { path = "spikes/vectors/subject-walk/revisions.json", sha256 = "208ce0e465585c98dc43ce31997d139be49be60d0f4ba94015ee555c063a2788" }, { path = "docs/contracts/subject-walk.md", section = "3. Derivation and carry-forward", sha256 = "8c3cde1f882d31c94e3ab730b4728cc4049f392d24a124d4d7ec7f5c634b3b0f" }]
checks = []
captured = [{ run = "48968171591", job = "rust" }]
```
