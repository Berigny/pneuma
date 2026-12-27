# E67-T01 · Compare the recent window with searchable session notes

## Record

```record
trace = "ticket-walk/0"
subject = "task:baselines"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Compare the recent window with searchable session notes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-01"
says = "Give the window and Markdown BM25 the same live history, edit rights and return cap. Test deterministic ranking, empty and Unicode text, chronological overlap, forgotten turns and actual token costs."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/01-baselines.md" },
  { path = "spikes/blind-recall/baselines.py" },
  { path = "spikes/blind-recall/test_baselines.py" },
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

Build baselines.py in spikes/blind-recall and test_baselines.py. Use a true trailing window and a session file representation. Report top twenty candidates separately from the returned pack. Keep the historic 1,024 estimated-token calculation as a separate comparison.

## Acceptance criteria

- [ ] RULE-67-01. Give the window and Markdown BM25 the same live history, edit rights and return cap. Test deterministic ranking, empty and Unicode text, chronological overlap, forgotten turns and actual token costs.

## Verification

```sh
hence query explain ready-baselines development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

Local results on the authored long and short fixtures are in [Finding 01](../findings/01-baselines.md), including the common token caps, the first twenty candidates and the separate historical estimate.
