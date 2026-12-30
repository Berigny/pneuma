# E83-T01 · Signed identity records with an instance UUID

## Record

```record
trace = "ticket-walk/0"
subject = "task:signed-identity-records"
context = "epic-83"
goal = "Owner direction of 2026-12-30. The assistant's self is signed, replayable evidence with a stable instance UUID, not a sidecar file or a model's context."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-01"
says = "The identity core is signed records with a stable instance UUID, a name, values, personality and operating principles, replayed from the log and attributed to its writer, not a sidecar file."
artifacts = [
  { path = "development/epics/epic-83-identity-core/epic-83.contract.yaml" },
  { path = "docs/design.md" },
  { path = "docs/decisions.md" }
]
checks = [{ command = "Not run: the record kind and design amendment are the owner's decision", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the signed identity record type and its instance UUID. **Depends on** the owner's decision on a new record kind and a design amendment; the spike may prototype the shape without changing shipped kinds.

## Tasks

1. Implement the decided record shapes in [design section 13](../../../../docs/design.md#13-the-identity-core): `identity/0` with instance UUID, supersedes link, writer, sponsor and fields, `anchor/0` and `anchor-withdrawal/0`.
2. Replace the spike's sidecar `identity.json` with signed identity records: instance UUID, name, values, personality and operating principles.
3. Replay the identity from the log on every read, with the sponsor (the vault owner's signer) on genesis and every change; the read model is derived and rebuildable.
4. Keep identity changes retractable events rather than approval gates, and DID-shaped aliases with no network dependency.

## Acceptance criteria

- [ ] RULE-83-01. The identity core is signed records with a stable instance UUID, a name, values, personality and operating principles, replayed from the log and attributed to its writer, not a sidecar file.

## Verification

```sh
HENCE_AGENT=engineer hence task complete signed-identity-records development/epics/epic-83-identity-core/epic-83-identity-core.spl --agent engineer
```

## Result

Decided on 2026-12-30 ([decisions](../../../../docs/decisions.md#model-agnostic-runtime), [design section 13](../../../../docs/design.md#13-the-identity-core)): a version chain of signed `identity/0` records with a derived read model, DID-shaped aliases, the vault owner's signer as sponsor, and no git forge as canonical store. Implementation not started; the spike's `identity.json` remains a prototype.
