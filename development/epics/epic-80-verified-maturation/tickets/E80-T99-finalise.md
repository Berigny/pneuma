# E80-T99 · Review persisted evidence and held-out decisions

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-80"
goal = "Owner request of 2026-12-29. Review persisted evidence and held-out decisions."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-80-99"
says = "Review the persisted events, held-out results, refusals, source order and deployment limits before handoff."
artifacts = [
  { path = "spikes/blind-recall/verified-maturation.md" },
  { path = "development/tools/test_verified_maturation.py" },
  { path = "development/epics/epic-80-verified-maturation/claim-register.yaml" },
  { path = "development/epics/epic-80-verified-maturation/epic-80.contract.yaml" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** T01 to T04. See the [background](../findings/SYNTHESIS.md), [contract](../epic-80.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#verified-maturation).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/verified-maturation.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-80-99. Review the persisted events, held-out results, refusals, source order and deployment limits before handoff.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-80-verified-maturation/epic-80-verified-maturation.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_verified_maturation.py' -v
~~~

## Result

The [preliminary review](../findings/01-measurements.md) addressed the reported examples. Final review awaits the four engineering tickets and their CI evidence.
