# E77-T99 · Review outputs and limits

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-77"
goal = "Owner request of 2026-12-29. Review outputs and limits."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-77-99"
says = "Review all four deliveries, errors, control parity and interpretation limits before handoff."
artifacts = [
  { path = "spikes/blind-recall/conversational-meaning.md" },
  { path = "development/tools/test_conversational_meaning.py" },
  { path = "development/epics/epic-77-conversational-meaning/findings/01-measurements.md" },
  { path = "development/epics/epic-77-conversational-meaning/claim-register.yaml" },
  { path = "development/epics/epic-77-conversational-meaning/epic-77.contract.yaml" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** T01 to T04. See the [background](../findings/SYNTHESIS.md), [contract](../epic-77.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#conversational-meaning).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/conversational-meaning.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-77-99. Review all four deliveries, errors, control parity and interpretation limits before handoff.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-77-conversational-meaning/epic-77-conversational-meaning.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_conversational_meaning.py' -v
~~~

## Review handoff

The [measurements](../findings/01-measurements.md) include an unsafe release outside the four scripts. Treat the frozen readers as unsuitable for adoption. Independently challenge the fix at `4783931` with unfamiliar indirect retractions, ordinary requests to repeat a fact, an intervening second subject and changed preferences after restart. Check the exact source for both retained and corrected facts. Review missed facts as well as the required holds. A replay of the original scripts cannot establish that the fix covers fresh wording.

## Result

Independent review pending.
