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
artifacts = []
checks = []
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

No measurements recorded yet.
