# E68-T06 · Check objections with incomplete scope

## Record

```record
trace = "ticket-walk/0"
subject = "task:scope"
context = "epic-68"
goal = "Independent review of E68-T05. Check objections with incomplete scope."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-06"
says = "Withhold when missing qualifiers leave an objection plausible. Require unique checked keys for nested references. Retest every qualifier position, contrary evidence outside retrieval and the original panels."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/06-scope.md" },
  { path = "spikes/blind-recall/walk_trial.py" },
  { path = "spikes/blind-recall/test_walk_trial.py" },
  { path = "development/tools/test_subject_trials.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** E68-T05. See the [contract](../epic-68.contract.yaml) and [review](../findings/SYNTHESIS.md).

## Tasks

Review at 8fae4d5 reproduced 14 of 25 supported and all 23 silent on the public panel. Outside it, a denial for Cedar in North missed Cedar in West in North. The three new arms returned the denied colour. Two sibling roles could also share one key, outside the assumed single-use convention. Preserve both counterexamples. Restrict the change to the synthetic experiment. Apply the [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Acceptance criteria

- [ ] RULE-68-06. Withhold when missing qualifiers leave an objection plausible. Require unique checked keys for nested references. Retest every qualifier position, contrary evidence outside retrieval and the original panels.

## Verification

```sh
hence query explain ready-scope development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v
```

## Result

No measurements recorded yet.
