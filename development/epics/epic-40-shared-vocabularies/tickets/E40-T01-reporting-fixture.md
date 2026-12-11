# E40-T01 · Specify the synthetic reporting case

## Summary

**Role** engineer. **Target** the competency question, fixture and expected answers. This is the root task (`no-deps-reporting-fixture`).

## Tasks

1. Turn the [reporting case](../findings/02-reporting-case.md) into scripted turns and checked fixture inputs in a throwaway project. Use fictional requirements, identifiers, source artifacts and test outputs. Supply synthetic category history and evidence for the [kind-opening checks](../../../../docs/design.md#step-1-eligibility).
2. Pin the baseline and revised snapshots. Include evidence for an old API release, an unrelated entity with the same display name and a snapshot with the upload-pattern evidence omitted.
3. Declare the inventory and read sequence for any completeness check. Define expected answers and supporting inputs for the obligation, software and design-system kinds, including the draft, submission and verified-reference exception cases.

## Acceptance criteria

- [ ] RULE-40-01. The fixture specifies the question, input snapshots, scope and expected answers without needing a live workspace or external service.
- [ ] The expected outcomes distinguish checked stale guidance from unknown behaviour, and include the wrong-entity and wrong-version controls.
- [ ] The synthetic inputs can be reused by the domain and replay tickets without changing what the question means.

## Verification

Review the fixture and expected outcomes against the finding. Record the fixture path, revision and case identifiers in the Result.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-reporting-fixture "$P"
HENCE_AGENT=engineer hence task complete reporting-fixture "$P" --agent engineer
```

## Result

Outline. Acceptance checks have not run.
