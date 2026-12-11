# E40-T05 · Add a design-system kind

## Summary

**Role** engineer. **Target** an additional kind for design-system patterns and their checked use. **Depends on** [E40-T04](E40-T04-requirement-query.md).

## Tasks

1. Open the additional kind in the synthetic setting through the existing category process. Give it a profile for component versions, guidance, rendered behaviour and the conditions for using a variant.
2. Use the shared requirement, release and upload-pattern references to extend the competency query. Check the old guidance using a versioned story, render or equivalent reproducible artifact.
3. Exercise the case with that evidence omitted. Propose a correction and then add a checked observation of corrected guidance in a later snapshot.

## Acceptance criteria

- [x] RULE-40-05. The kind opens at a valid address and uses eight nodes and its own O and X passes. It reuses the existing identities and typed links.
- [x] The query identifies the older pattern guidance as needing review while retaining the verified API result. Omitting the UI evidence yields unknown behaviour.
- [x] A proposed correction leaves Actualisation open. The checked observation establishes it for the observed version. Earlier addresses and profile references remain valid after the new kind opens.

## Verification

Run kind opening, checked stale guidance and missing-evidence cases. Record the kind address, profile version and checked artifacts.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-design-system-kind "$P"
HENCE_AGENT=engineer hence task complete design-system-kind "$P" --agent engineer
```

## Result

Completed on 2026-12-11.

The design-system kind is added to the Epic 40 spike. It reuses the same
requirement revision and links a pattern version to each snapshot via the
`snapshot_pattern` fact.

- Snapshot B: old optional guidance triggers `design_system_review_needed`.
- Snapshot C: corrected required guidance triggers `design_system_satisfied`.
- Snapshot D: omitted pattern evidence leaves the design-system status unknown.

The API results from [E40-T04](E40-T04-requirement-query.md) are retained.
The profile, fixture and finding are in
[03-kind-profiles.md](../findings/03-kind-profiles.md) and
[05-epic40-spike.md](../findings/05-epic40-spike.md).

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
python3 -B tools/spike_epic40_query.py
HENCE_AGENT=engineer hence task complete design-system-kind "$P" --agent engineer
```
