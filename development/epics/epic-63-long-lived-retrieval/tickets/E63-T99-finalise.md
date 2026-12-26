# E63-T99 · Review the retrieval trials

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Review the retrieval trials."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-99"
says = "Verify the three comparisons at their own pins, challenge the review claim and report the measured trade-offs, exclusions and any remaining owner decisions."
artifacts = [
  { path = "development/epics/epic-63-long-lived-retrieval/tickets/E63-T03-safe-fallback.md" },
  { path = "development/epics/epic-63-long-lived-retrieval/tickets/E63-T02-rare-sources.md" },
  { path = "development/epics/epic-63-long-lived-retrieval/tickets/E63-T01-question-scope.md" },
  { path = "development/tools/test_epic63_review.py" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/SYNTHESIS.md" },
  { path = "development/epics/epic-63-long-lived-retrieval/claim-register.yaml" },
  { path = "development/epics/epic-63-long-lived-retrieval/epic-63.contract.yaml" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/99-finalise.md" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E63-T01](E63-T01-question-scope.md), [E63-T02](E63-T02-rare-sources.md), [E63-T03](E63-T03-safe-fallback.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-63.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Review before any production recommendation. Try the rejection and retest paths. Hand off to E15, E16 and E47. No rule, grade or source changes here.

## Acceptance criteria

- [ ] RULE-63-99. Verify the three comparisons at their own pins, challenge the review claim and report the measured trade-offs, exclusions and any remaining owner decisions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
```

## Result

The [review](../findings/99-finalise.md) records the three pins, counterexamples, remaining costs and handoffs. The experiments do not settle a product policy.
