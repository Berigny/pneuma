# E69-T04 · Select an eligible citation for the settled value

## Record

```record
trace = "ticket-walk/0"
subject = "task:citations"
context = "epic-69"
goal = "Independent review of E69-T03. Select an eligible citation for the settled value."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-04"
says = "Keep all live objections active. Check eligibility of every citation for the unique settled value before choosing one. Test both orders with a prior loss, new confirmation, ordinary repeats and a later loss."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/04-citations.md" },
  { path = "spikes/blind-recall/continuity_trial.py" },
  { path = "spikes/blind-recall/test_continuity_trial.py" },
  { path = "development/tools/test_subject_trials.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** E69-T03. See the [contract](../epic-69.contract.yaml) and [review](../findings/SYNTHESIS.md).

## Tasks

Review at 8fae4d5 reproduced all 153 decisions and identical visible cuts after a loss. When a fresh confirmation repeated a prior literal and both were candidates, putting the older ID first suppressed the fresh one. This additional collateral loss qualifies the recovery result. Restrict the change to the synthetic experiment. Apply the [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Acceptance criteria

- [ ] RULE-69-04. Keep all live objections active. Check eligibility of every citation for the unique settled value before choosing one. Test both orders with a prior loss, new confirmation, ordinary repeats and a later loss.

## Verification

```sh
hence query explain ready-citations development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v
```

## Result

No measurements recorded yet.
