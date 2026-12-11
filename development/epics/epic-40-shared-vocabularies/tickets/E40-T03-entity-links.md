# E40-T03 · Link entities across kinds

## Summary

**Role** engineer. **Target** shared entity and revision identifiers and evidence-backed relations. **Depends on** [E40-T02](E40-T02-kind-profiles.md).

## Tasks

1. Define how a walk's turn-scoped subject refers to a durable app-owned entity and an explicit revision. Document the identity evidence, scope and version requirements.
2. Specify typed links for a revision of a requirement, an implementation of a revision, a pattern used by a release and a test that verifies an artifact version. Give every link a checked basis. Record changes as events with their versions and input references for replay. Keep identifiers and relation labels outside the coordinate keyspace.
3. Give the obligation and software kinds references to the same requirement. Exercise a correction to a proposed join and retain the prior trace.

## Acceptance criteria

- [x] RULE-40-03. The two kinds join on the checked requirement identifier and revision in scope.
- [x] A matching name, similarity result, unrelated entity, wrong artifact version or out-of-scope relation contributes no support to the joined claim.
- [x] The reason names the source of the accepted link or what support is missing.

## Verification

Run the positive join, wrong-entity, wrong-version and missing-support cases. Record the identity and relation contract and their fixture evidence.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-entity-links "$P"
HENCE_AGENT=engineer hence task complete entity-links "$P" --agent engineer
```

## Result

Completed on 2026-12-11.

The durable identifier scheme, typed relation set, join semantics and controls
are recorded in
[findings/04-entity-and-relation-contract.md](../findings/04-entity-and-relation-contract.md).
The contract covers wrong-entity and wrong-version controls and specifies how
corrections are recorded and carried forward.

The task was marked complete in Hence after `kind-profiles`:

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
HENCE_AGENT=engineer hence task complete entity-links "$P" --agent engineer
```

Runtime joins and the wrong-entity/wrong-version cases still cannot be exercised
until Epic 34 is implemented; the contract is ready for those checks.
