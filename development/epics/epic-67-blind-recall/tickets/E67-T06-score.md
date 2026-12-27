# E67-T06 · Score support and silence after retrieval

## Record

```record
trace = "ticket-walk/0"
subject = "task:score"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Score support and silence after retrieval."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-06"
says = "Reject missing or duplicate decisions. Separate retrieval, support, false answers, blocked exposures, style and context costs. Check denominators and one-sided bounds with named cases."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/06-score.md" },
  { path = "spikes/blind-recall/score.py" },
  { path = "spikes/blind-recall/test_score.py" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Implement score.py and test_score.py in spikes/blind-recall. Consume predictions only after retrieval. Include disclosures in context even on abstention and enforce the frozen thresholds. Report diagnostic runs with small or missing strata as unmeasured for adoption.

## Acceptance criteria

- [ ] RULE-67-06. Reject missing or duplicate decisions. Separate retrieval, support, false answers, blocked exposures, style and context costs. Check denominators and one-sided bounds with named cases.

## Verification

```sh
hence query explain ready-score development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_score.py' -v
```

## Result

See the [scorer interface and local verification method](../findings/06-score.md). Record the integrated comparison and its evidence here when available.
