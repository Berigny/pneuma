# E67-T08 · Compare frozen readers at the independent milestone

## Record

```record
trace = "ticket-walk/0"
subject = "task:comparison"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Compare frozen readers at the independent milestone."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-08"
says = "On two independently authored sets report all four denominators, grouped uncertainty, representative limitations and full context costs. Report failures even if every answer is withheld."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/08-comparison.md" },
  { path = "development/epics/epic-67-blind-recall/findings/08-results.json" },
  { path = "spikes/blind-recall/frozen.json" },
  { path = "spikes/blind-recall/campaign.py" },
  { path = "spikes/blind-recall/judge.py" },
  { path = "spikes/blind-recall/read.py" },
  { path = "spikes/blind-recall/score.py" },
  { path = "development/tools/test_epic67_results.py" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_epic67_*.py' -v", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** E67-T01, E67-T02, E67-T03, E67-T04, E67-T05, E67-T06, E67-T07. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

After the seven build records pass, run the sealed milestone once on the pinned comparison. Separate local retrieval from actual answer generation and the shipped reader. Repeat only on a fresh sealed cut if tuning follows disclosure. Pass adoption questions to E15, E21 and E29.

## Acceptance criteria

- [ ] RULE-67-08. On two independently authored sets report all four denominators, grouped uncertainty, representative limitations and full context costs. Report failures even if every answer is withheld.

## Verification

```sh
hence query explain ready-comparison development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

The [single synthetic milestone](../findings/08-comparison.md) on the seven tickets' reader revision gave no supported answers. The [aggregates](../findings/08-results.json) show all six comparisons, context costs and exposures. A second reader of the aggregate reports reconciled author, style and group counts without viewing individual sealed items. The local numbers are separate from CI. The aggregate tests check the published comparison and its accounting. They do not rerun the private histories.
