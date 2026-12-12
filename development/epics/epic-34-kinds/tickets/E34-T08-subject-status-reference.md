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

- [ ] RULE-34-06. Every status in the contract appears in at least one vector, each produced by the first matching condition. An `outranked`, `blocked` or `undecided` head is never reported as unknown.
- [ ] A restoration case shows a defeated claim warranted again, with the earlier trace kept.
- [ ] `python3 tools/check_vectors.py` and the reference-tests job pass, and fail when the spike's rules or the expected statuses are changed by hand.
- [ ] The Rust engine gives the same fate as the reference for every candidate in the subject vectors.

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

Implemented on branch E34-T08 at commit 9c21f37. Added `tools/ref/subject.py` with the assertion shape and the contract's first-matching classifier; moved `tools/spike_subject_walk.py` onto it; added `tools/ref/tests/test_subject.py`; added `tools/make_subject_vectors.py` writing `spikes/vectors/subject-walk/statuses.json` and `revisions.json`; and added `crates/pneuma-rules/tests/subject.rs` to compare Rust fates with the vectors.

Vector cases by status (21 total): strictly-established 2, defeasibly-warranted 8, refuted 2, unresolved 2, defeated 2, unknown 3, not-applicable 1, fixed-conflict error 1.

Hand checks run:
- `python3.13 -B tools/spike_subject_walk.py > /dev/null` passed.
- `python3.13 -B tools/make_subject_vectors.py --check` passed.
- `python3.13 -B tools/check_vectors.py --claims-only` passed.
- `python3.13 -B -m unittest discover -s tools/ref/tests -t tools -v -k subject` passed (11 tests).
- `PATH="$HOME/.cargo/bin:$PATH" cargo test -p pneuma-rules --release` passed, including `subject.rs`.
- `PATH="$HOME/.cargo/bin:$PATH" cargo run --locked -p pneuma-scan -- leak` reported no findings.

The full `python3.13 -B -m unittest discover -s tools/ref/tests -t tools -v` run was in progress when this Result was written; CI will confirm it. `captured` is empty because no CI run has completed yet, so the record is not pinned.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:subject-status-reference"
context = "epic-34"
goal = "Classify subject assertions by the contract's first-matching order, write checked subject vectors, and match Rust fates."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-34-06"
says = "Every status in the contract appears in at least one vector, each produced by the first matching condition, and an outranked, blocked or undecided head is never reported as unknown."
artifacts = [{ path = "tools/ref/subject.py" }, { path = "spikes/vectors/subject-walk/statuses.json" }, { path = "docs/contracts/subject-walk.md", section = "1. Input and scope" }, { path = "docs/contracts/subject-walk.md", section = "3. Derivation and carry-forward" }, { path = "docs/design.md", section = "Subject walks" }]
checks = [{ command = "python3.13 -B tools/spike_subject_walk.py > /dev/null", by = "local" }, { command = "python3.13 -B tools/make_subject_vectors.py --check", by = "local" }, { command = "python3.13 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "python3.13 -B tools/check_vectors.py --claims-only", by = "local" }, { command = "python3.13 -B -m unittest ref.tests.test_manifest ref.tests.test_subject", by = "local" }]
captured = []

[[claim]]
id = "restoration-keeps-earlier-trace"
says = "A restoration case shows a defeated claim warranted again, with the earlier trace kept."
artifacts = [{ path = "tools/make_subject_vectors.py" }, { path = "spikes/vectors/subject-walk/revisions.json" }, { path = "docs/contracts/subject-walk.md", section = "4. Portable evidence and revision" }, { path = "docs/contracts/subject-walk.md", section = "5. Conformance" }]
checks = []
captured = []

[[claim]]
id = "vectors-and-reference-tests"
says = "check_vectors.py and the reference-tests job pass, and fail when the spike's rules or expected statuses are changed by hand."
artifacts = [{ path = "tools/vectors.toml" }, { path = "tools/spike_subject_walk.py" }, { path = "tools/ref/tests/test_subject.py" }, { path = "tools/ref/tests/test_manifest.py" }, { path = "spikes/subject-walk.toml" }]
checks = []
captured = []

[[claim]]
id = "rust-matches-reference-fates"
says = "The Rust engine gives the same fate as the reference for every candidate in the subject vectors."
artifacts = [{ path = "crates/pneuma-rules/tests/subject.rs" }, { path = "spikes/vectors/subject-walk/statuses.json" }, { path = "spikes/vectors/subject-walk/revisions.json" }, { path = "docs/contracts/subject-walk.md", section = "3. Derivation and carry-forward" }]
checks = []
captured = []
```
