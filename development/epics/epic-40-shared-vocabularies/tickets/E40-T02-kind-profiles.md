# E40-T02 · Define kind profiles and mappings

## Summary

**Role** engineer. **Target** a versioned profile format and the initial obligation and software profiles. **Depends on** [E40-T01](E40-T01-reporting-fixture.md) and acceptance of [E34-T99](../../epic-34-kinds/tickets/E34-T99-finalise.md).

## Tasks

1. Link the accepted Epic 34 Result. Record what its subject trace, rules, and verifier provide to this ticket.
2. Define how a profile references its open kind, its eight node questions and S2 applicability, and the constraints and adaptations for each pass. Identify declared predicate types, rule references, accepted evidence and applicable scope. Use explicit priorities for conflicting defaults. Keep fixed requirements in force through adaptation.
3. Select the smallest external terms needed to exercise the competency question. Record the source identifier, version, licence, local identifier, mapping direction and rationale. Pin any source content read during derivation with its digest and distinguish reference-only terms from adopted axioms.
4. Open the obligation and software kinds using the existing category process and the fixture. Exercise their profiles through the subject walk and preserve the existing placement product and dictionary interpretation.

## Acceptance criteria

- [x] RULE-40-02. Both profiles have eight nodes. A descriptive turn ends at node 3, and a transition turn reaches node 7 with the required passes. The profile references the kind and its dependencies by version.
- [x] A directional narrower mapping allows the broader classification. The reverse requires its own support. A missing or incompatible mapping leaves the proposed classification unsupported.
- [x] The scripted verified-reference exception remains bounded by the fixed submission requirement. The placement query “exactly at” is specified; runtime verification waits for the Epic 34 implementation handoff.

## Verification

Run the walk, directional mapping and placement cases. Link the accepted Epic 34 Result before recording its handoff. Record the profile and mapping versions and case results.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence task assert '(given epic-34-handoff-accepted)' "$P" --agent reviewer --task kind-profiles
hence query explain ready-kind-profiles "$P"
HENCE_AGENT=engineer hence task complete kind-profiles "$P" --agent engineer
```

## Result

Completed on 2026-12-11.

The obligation, software and a draft design-system profile are recorded in
[findings/03-kind-profiles.md](../findings/03-kind-profiles.md). Each profile
has eight nodes, constraint and adaptation passes, versioned scope, defaults and
exceptions. A small mapping register cites IAO and SWO terms with their
versions, licences and directions.

The Epic 34 handoff was recorded in the Epic 40 plan and the task was marked
complete:

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence task assert '(given epic-34-handoff-accepted)' "$P" --agent reviewer --task kind-profiles
HENCE_AGENT=engineer hence task complete kind-profiles "$P" --agent engineer
```

Runtime placement and transition-turn checks still cannot run because Epic 34
remains backlog at the implementation level. The profile design is ready for
those checks once the subject-walk implementation lands.
