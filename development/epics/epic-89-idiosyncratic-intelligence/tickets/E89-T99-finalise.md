# E89-T99 · Idiosyncrasy evaluation review

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-89"
goal = "Review individuation, continuity and maturation against static-persona and flat-summary controls, with unsupported self-claims, stale-state use, missed obligations and unnecessary tone imitation measured separately."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-89-99"
says = "The review compares against a static persona prompt, a flat summary and an ungoverned full-history transcript, measuring unsupported self-claims, stale-state use, missed obligations and unnecessary tone imitation separately."
artifacts = [
  { path = "development/epics/epic-89-idiosyncratic-intelligence/epic-89.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E89-T01 and T02", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the idiosyncrasy evaluation review. **Depends on** E89-T01 and E89-T02.

## Tasks

1. Check the contract, claim register and each ticket's evidence at its pinned commit.
2. Decide with the owner which differences count as meaningful individuation rather than acceptable model variation.
3. Record unsupported self-claims, stale-state use, missed obligations and unnecessary tone imitation as separate measurements.

## Acceptance criteria

- [ ] RULE-89-99. The review compares against a static persona prompt, a flat summary and an ungoverned full-history transcript, measuring unsupported self-claims, stale-state use, missed obligations and unnecessary tone imitation separately.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-89-idiosyncratic-intelligence/epic-89-idiosyncratic-intelligence.spl --agent reviewer
```

## Result

Not started.
