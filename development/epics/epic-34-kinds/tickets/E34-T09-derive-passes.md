# E34-T09 · Derive the O and X passes from the rule run

## Summary

**Role** engineer. **Target** a pass map for the subject rule set, a derivation of each O and X record from the run, and a check that a rule consumes only what it declares. **Depends on** [E34-T08](E34-T08-subject-status-reference.md).

[Finding 03](../findings/03-ontology-integration.md), I05.

## Tasks

1. Add a pass map beside the subject rule set: for each pass (`0→1`, `2→3`, `4→5`, `6→7`), the rules and overturn conditions that serve it and the predicates it may consume from earlier passes. Keep the map app-owned data outside the engine's rule syntax, so the engine and the shipped sets keep their ids and hashes.
2. Derive each pass in the reference:
   - **O (constraint)**: the checked premises present, the fixed-rule conclusions held, and the gaps, each named from "why not" as the missing body atom.
   - **X (adaptation)**: each default rule of the pass with its fate, the overturn condition or outranking rule involved, and the resulting status. With no default or exception in the pass, record `no-applicable-adaptation`.
3. Check the map in plain code: a rule may read only checked facts, its own pass's conclusions and the predicates its pass declares from earlier passes. A missing premise leaves the claim open and the next pass still runs.
4. Replace the spike's hand-written passes with derived ones and add the passes to the subject vectors.
5. Record how the pass names relate to the meaning E34-T07 settles. If E34-T07 has not closed, derive the passes as above and note that O and X are named for the walk's centre positions only.
6. Leave room in the O record for admitted outside tools' reports, which [Epic 41](../../epic-41-external-ontologies/README.md) adds as checked premises.

## Acceptance criteria

- [ ] RULE-34-07. No O or X record in the spike or the vectors is written by hand. Each is reproduced from the run, the pass map and the facts at its sequence.
- [ ] A rule that reads an undeclared predicate from an earlier pass, or any predicate from a later pass, is refused by the check with its id.
- [ ] A pass with a missing premise records the gap and the walk continues to the next question.

## Verification

Record the revision, the pass map and the check runs in the Result.

```sh
python3 -B tools/spike_subject_walk.py > /dev/null
python3 tools/check_vectors.py
HENCE_AGENT=engineer hence task complete derive-passes development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Result

Planned. Implementation verification has not run.
