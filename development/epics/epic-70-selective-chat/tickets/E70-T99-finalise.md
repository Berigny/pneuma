# E70-T99 · Review the selective chat measurements

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-70"
goal = "Owner request of 2026-12-28. Review the selective chat measurements."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-99"
says = "Independently challenge the comparison, source eligibility, skipped objections and safety claims. Inspect the exact test evidence and report the limits before any adoption."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/claim-register.yaml" },
  { path = "development/epics/epic-70-selective-chat/epic-70.contract.yaml" },
  { path = "development/tools/test_selective_chat.py" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** E70-T01, E70-T02, E70-T03, E70-T04, E70-T05, E70-T06, E70-T07. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Check the seven engineering records and the controls in [the protocol](../../../../spikes/blind-recall/selective-chat.md). Challenge the denominator, omissions and costs. This is a measurement handoff only.

## Acceptance criteria

- [ ] RULE-70-99. Independently challenge the comparison, source eligibility, skipped objections and safety claims. Inspect the exact test evidence and report the limits before any adoption.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_selective_chat.py' -v
```

## Result

No measurements recorded yet.
