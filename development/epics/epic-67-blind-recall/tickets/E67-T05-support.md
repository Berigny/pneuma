# E67-T05 · Check short answers against the complete assertion

## Record

```record
trace = "ticket-walk/0"
subject = "task:support"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Check short answers against the complete assertion."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-05"
says = "Compare a raw checker and a disposable view on identical candidates. Require temporal validity, witness, identity and no unresolved replacement or doubt. Test disagreement outside the candidate set, scope, negation and lost support."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/05-support.md" },
  { path = "spikes/blind-recall/support.py" },
  { path = "spikes/blind-recall/test_support.py" },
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

Implement support.py and test_support.py in spikes/blind-recall. Keep checks independent. Give each a plain 0 to 3 level, no sum. Require a unique supported assertion for an answer with an exact source span. Keep dated and current authority separate. Test a new read after changes.

## Acceptance criteria

- [ ] RULE-67-05. Compare a raw checker and a disposable view on identical candidates. Require temporal validity, witness, identity and no unresolved replacement or doubt. Test disagreement outside the candidate set, scope, negation and lost support.

## Verification

```sh
hence query explain ready-support development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

The [local comparison](../findings/05-support.md) passed 18 synthetic tests. The raw and projected decisions agreed throughout. Named CI evidence and independent comparison are pending.
