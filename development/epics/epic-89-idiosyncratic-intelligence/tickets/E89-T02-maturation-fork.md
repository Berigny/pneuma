# E89-T02 · Maturation, restore and fork semantics

## Record

```record
trace = "ticket-walk/0"
subject = "task:maturation-fork"
context = "epic-89"
goal = "Phase C. Maturation happens only through attributable events; restore resumes the same instance and a deliberate fork receives a new instance identity and parent lineage."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-89-02"
says = "Maturation happens only through attributable events; restore resumes the same instance and a deliberate fork receives a new instance identity and parent lineage, with no silent rewrite of the past and no operative stale preferences."
artifacts = [
  { path = "development/epics/epic-83-identity-core/tickets/E83-T03-identity-restore.md" },
  { path = "development/epics/epic-86-sovereign-continuity/tickets/E86-T02-identity-state-machine.md" }
]
checks = [{ command = "Not run: waits for E86-T02 and E83-T03", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** maturation and fork/restore semantics. **Depends on** E89-T01, E86-T02 and E83-T03.

## Tasks

1. Model maturation events: corrections, refined principles, completed or missed commitments, acknowledged mistakes, source distrust, relationship boundaries, recurring pursuits and principled refusals.
2. Keep historical evidence, current constitution, current dispositions, open commitments and withdrawn or erased material distinct; past preferences do not all remain operative.
3. Resume the same instance on restore; give deliberate forks a new instance identity and parent lineage, with diverging descendants never retaining one current identity.
4. Run longitudinal scenarios: an earlier error corrected, a principle refined, a commitment completed, a relationship boundary changed and a source discredited.

## Acceptance criteria

- [ ] RULE-89-02. Maturation happens only through attributable events; restore resumes the same instance and a deliberate fork receives a new instance identity and parent lineage, with no silent rewrite of the past and no operative stale preferences.

## Verification

```sh
HENCE_AGENT=engineer hence task complete maturation-fork development/epics/epic-89-idiosyncratic-intelligence/epic-89-idiosyncratic-intelligence.spl --agent engineer
```

## Result

Not started.
