# E41-T05 · Run Epic 40's case with a pinned module

## Summary

**Role** engineer. **Target** Epic 40's reporting case extended with a pinned synthetic module, a mapping set and admitted reports, replayed offline. **Depends on** [E41-T03](E41-T03-mapping-traversal.md), [E41-T04](E41-T04-validator-reasoner-reports.md) and the accepted Epic 40 handoff (`epic-40-handoff-accepted`).

[Finding 01](../findings/01-federation-review.md), X09.

## Tasks

1. Add to Epic 40's fixture a small synthetic module (fictional IRIs, one subsumption and one disjointness), a mapping set from the obligation and software profiles' predicates to it, a SHACL report on the inventory, and a reasoner report on the module.
2. Run the requirement-change question with the module's facts at O. Show a conclusion that depends on an exact mapping, one that a reverse traversal cannot reach, and a missing entry from an absence violation.
3. Make two revisions: change a fact in the case, then separately revise the module and its mapping set. Replay each offline and show that the export tells the two apart from the pinned hashes alone.
4. Check that a subject walk through node 3 leaves the answer to "exactly at" correct.

## Acceptance criteria

- [ ] RULE-41-05. Both revisions replay offline from pinned bytes, with no tool run and no network.
- [ ] The replay names which input changed: a case fact, or the module or mapping set.
- [ ] Every external term that affects a conclusion is pinned with its version and licence.

## Verification

```sh
python3 -B tools/spike_epic40_query.py > /dev/null
python3 tools/check_vectors.py
HENCE_AGENT=engineer hence task complete pinned-module-case development/epics/epic-41-external-ontologies/epic-41-external-ontologies.spl --agent engineer
```

## Result

Planned. Implementation verification has not run.
