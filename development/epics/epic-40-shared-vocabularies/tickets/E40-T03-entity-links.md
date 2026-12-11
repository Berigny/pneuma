# E40-T03 · Link entities across kinds

## Summary

**Role** engineer. **Target** shared entity and revision identifiers and evidence-backed relations. **Depends on** [E40-T02](E40-T02-kind-profiles.md).

## Tasks

1. Define how a walk's turn-scoped subject refers to a durable app-owned entity and an explicit revision. Document the identity evidence, scope and version requirements.
2. Specify typed links for a revision of a requirement, an implementation of a revision, a pattern used by a release and a test that verifies an artifact version. Give every link a checked basis. Record changes as events with their versions and input references for replay. Keep identifiers and relation labels outside the coordinate keyspace.
3. Give the obligation and software kinds references to the same requirement. Exercise a correction to a proposed join and retain the prior trace.

## Acceptance criteria

- [ ] RULE-40-03. The two kinds join on the checked requirement identifier and revision in scope.
- [ ] A matching name, similarity result, unrelated entity, wrong artifact version or out-of-scope relation contributes no support to the joined claim.
- [ ] The reason names the source of the accepted link or what support is missing.

## Verification

Run the positive join, wrong-entity, wrong-version and missing-support cases. Record the identity and relation contract and their fixture evidence.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-entity-links "$P"
HENCE_AGENT=engineer hence task complete entity-links "$P" --agent engineer
```

## Result

Outline. Acceptance checks have not run.
