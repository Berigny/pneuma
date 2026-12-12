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

Synthetic records only. Use the conflict keys the contract names; declare each opposing assertion and its conflict in the rule text rather than inferring an opposite from a predicate name.

## Result

Planned. Implementation verification has not run.
