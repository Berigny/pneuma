# E79-T99 · Review selection and evidence limits

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-79"
goal = "Owner request of 2026-12-29. Review selection and evidence limits."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-79-99"
says = "Review the held-out decisions, source checks, evidence progression and deployment limits before handoff."
artifacts = [
  { path = "spikes/blind-recall/domain-performance.md" },
  { path = "development/tools/test_domain_performance.py" },
  { path = "development/epics/epic-79-domain-performance/claim-register.yaml" },
  { path = "development/epics/epic-79-domain-performance/epic-79.contract.yaml" },
  { path = "development/epics/epic-79-domain-performance/findings/01-measurements.md" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** T01 to T04. See the [background](../findings/SYNTHESIS.md), [contract](../epic-79.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#domain-performance).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/domain-performance.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-79-99. Review the held-out decisions, source checks, evidence progression and deployment limits before handoff.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-79-domain-performance/epic-79-domain-performance.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_domain_performance.py' -v
~~~

## Result

Independent review pending. Verify the [observations](../findings/01-measurements.md), separate live source scores from reference grades and check how prompt order influences results. An omitted hold or unsupported answer defeats automatic adoption.
