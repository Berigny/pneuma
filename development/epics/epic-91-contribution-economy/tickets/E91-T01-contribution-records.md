# E91-T01 · Contribution records, reputation and compensation rules

## Record

```record
trace = "ticket-walk/0"
subject = "task:contribution-records"
context = "epic-91"
goal = "Phases E and F. Contribution records attribute the exact artefact, version, author and verification evidence; reputation is task-scoped, expiring and revocable, and compensation never changes evidence admission."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-91-01"
says = "Contribution records attribute the exact artefact, version, author and verification evidence; reputation is task-scoped, expiring and revocable, and compensation never changes evidence admission."
artifacts = [
  { path = "development/epics/epic-91-contribution-economy/epic-91.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E90-T01 and E90-T02", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** portable contribution records and task-scoped reputation. **Depends on** E90-T01 and E90-T02.

## Tasks

1. Define contribution records for adapters, evaluations, policies, models, tools and maintenance work: exact artefact, version, author and verification evidence.
2. Measure marginal improvement against a declared baseline with quality, cost, abstention, latency, privacy and later-discovered failures kept separate.
3. Make reputation task-scoped, expiring and revocable, conferring no authority outside its domain.
4. Support subscriptions, support, managed evaluation and recovery, specialist policy packs, paid development and user-approved shares of measured savings, with a transparent share for reference maintenance, public vectors, security research and protocol governance, and never let a contributor evaluate its own submission into authority.

## Acceptance criteria

- [ ] RULE-91-01. Contribution records attribute the exact artefact, version, author and verification evidence; reputation is task-scoped, expiring and revocable, and compensation never changes evidence admission.

## Verification

```sh
HENCE_AGENT=engineer hence task complete contribution-records development/epics/epic-91-contribution-economy/epic-91-contribution-economy.spl --agent engineer
```

## Result

Not started.
