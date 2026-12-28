# E73-T99 · Review citations, exclusions and generation logs

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-73"
goal = "Owner request of 2026-12-28. Review citations, exclusions and generation logs."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-99"
says = "Independently check the frozen revision, each omission control, source binding, provider boundaries and retained response scores. Record losses and limits before handoff."
artifacts = [
  { path = "spikes/blind-recall/cited-answers.md" },
  { path = "development/tools/test_cited_answers.py" },
  { path = "development/epics/epic-73-cited-answers/claim-register.yaml" },
  { path = "development/epics/epic-73-cited-answers/epic-73.contract.yaml" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** T01 to T06. See the [background](../findings/SYNTHESIS.md), [contract](../epic-73.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#cited-answers).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/cited-answers.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-73-99. Independently check the frozen revision, each omission control, source binding, provider boundaries and retained response scores. Record losses and limits before handoff.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-73-cited-answers/epic-73-cited-answers.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_cited_answers.py' -v
~~~

## Result

No measurements recorded yet.
