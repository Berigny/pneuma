# E90-T99 · Operator-neutrality review

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-90"
goal = "Require a second independent implementation to pass the alternate-operator drill before the protocol is described as operator-neutral."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-90-99"
says = "A second independent implementation must pass the drill before the protocol is described as operator-neutral; a legal right to fork code is not a substitute for practical exit."
artifacts = [
  { path = "development/epics/epic-90-operator-neutrality/epic-90.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E90-T01 and T02", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the operator-neutrality review. **Depends on** E90-T01 and E90-T02.

## Tasks

1. Require a second independent implementation to complete the alternate-operator drill and record its evidence.
2. Record any export that exists but is unusable, any evaluator whose evidence is not recognised elsewhere, and any mandatory access approval, as failures.
3. Record disclosed commercial relationships and confirm they altered no evidence standing or source permission.

## Acceptance criteria

- [ ] RULE-90-99. A second independent implementation must pass the drill before the protocol is described as operator-neutral; a legal right to fork code is not a substitute for practical exit.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-90-operator-neutrality/epic-90-operator-neutrality.spl --agent reviewer
```

## Result

Not started.
