# E68-T02 · Propose scoped assertions from ordinary wording

## Record

```record
trace = "ticket-walk/0"
subject = "task:interpret"
context = "epic-68"
goal = "Owner request of 2026-12-27. Propose scoped assertions from ordinary wording."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-02"
says = "Read the question and source text without task hints. Propose nested scope, field, polarity and exact source spans. Test paraphrases, dates, denied and reported speech, ambiguity, similar names and Unicode."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/02-interpret.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/phrasing.py" },
  { path = "spikes/blind-recall/test_phrasing.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/02-interpret.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-68-02. Read the question and source text without task hints. Propose nested scope, field, polarity and exact source spans. Test paraphrases, dates, denied and reported speech, ambiguity, similar names and Unicode.

## Verification

```sh
hence query explain ready-interpret development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_phrasing.py' -v
```

## Result

No measurements recorded yet.
