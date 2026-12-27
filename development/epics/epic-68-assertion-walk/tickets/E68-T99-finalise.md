# E68-T99 · Review assertion evidence and index parity

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-68"
goal = "Owner request of 2026-12-27. Review assertion evidence and index parity."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-99"
says = "Review the pins, pass derivations, nested cases, failures and paired comparison independently. Require fresh evidence before adoption."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/epic-68.contract.yaml" },
  { path = "development/epics/epic-68-assertion-walk/claim-register.yaml" },
  { path = "development/tools/test_subject_trials.py" }
]
checks = []
captured = []
```

## Summary

**Role** reviewer. **Depends on** E68-T01, E68-T02, E68-T03, E68-T04, E68-T05, E68-T06. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Review the individual records at their pinned commits and confirm each named report. Check the comparison against the contract. Reopen on a method defect. A negative measurement is useful evidence.

## Acceptance criteria

- [ ] RULE-68-99. Review the pins, pass derivations, nested cases, failures and paired comparison independently. Require fresh evidence before adoption.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_subject_trials.py' -v
```

## Result

No measurements recorded yet.
