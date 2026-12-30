# E74-T01 · Signed identity records with an instance UUID

## Record

```record
trace = "ticket-walk/0"
subject = "task:signed-identity-records"
context = "epic-74"
goal = "Owner direction of 2026-12-30. The assistant's self is signed, replayable evidence with a stable instance UUID, not a sidecar file or a model's context."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-01"
says = "The identity core is signed records with a stable instance UUID, a name, values, personality and operating principles, replayed from the log and attributed to its writer, not a sidecar file."
artifacts = [
  { path = "development/epics/epic-74-identity-core/epic-74.contract.yaml" },
  { path = "docs/design.md" },
  { path = "docs/decisions.md" }
]
checks = [{ command = "Not run: the record kind and design amendment are the owner's decision", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the signed identity record type and its instance UUID. **Depends on** the owner's decision on a new record kind and a design amendment; the spike may prototype the shape without changing shipped kinds.

## Tasks

1. Put the identity record kind, its fields and its rule version to the owner, with the design amendment.
2. Replace the spike's sidecar `identity.json` with signed identity records: instance UUID, name, values, personality and operating principles.
3. Replay the identity from the log on every read, and attribute each identity change to its writer.
4. Keep identity changes retractable events rather than approval gates.

## Acceptance criteria

- [ ] RULE-74-01. The identity core is signed records with a stable instance UUID, a name, values, personality and operating principles, replayed from the log and attributed to its writer, not a sidecar file.

## Verification

```sh
HENCE_AGENT=engineer hence task complete signed-identity-records development/epics/epic-74-identity-core/epic-74-identity-core.spl --agent engineer
```

## Result

Not started. The spike's `identity.json` remains a prototype until the record kind is decided.
