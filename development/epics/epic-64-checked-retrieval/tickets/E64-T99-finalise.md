# E64-T99 · Review the four retrieval comparisons

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Review the four retrieval comparisons."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-99"
says = "Confirm the four pins, challenge the comparisons and give E15, E16 and E47 the measured trade-offs and remaining uncertainties."
artifacts = [
  { path = "spikes/assistant-eval/reuse_report.py" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T04-correction-scope.md" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T03-rare-retention.md" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T02-same-name.md" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T01-selective-layouts.md" },
  { path = "development/tools/test_epic64_review.py" },
  { path = "development/epics/epic-64-checked-retrieval/findings/SYNTHESIS.md" },
  { path = "development/epics/epic-64-checked-retrieval/claim-register.yaml" },
  { path = "development/epics/epic-64-checked-retrieval/epic-64.contract.yaml" },
  { path = "development/epics/epic-64-checked-retrieval/findings/99-finalise.md" }
]
checks = [
  { command = "python3 -I spikes/assistant-eval/reuse_report.py target/phase62 target/weighted64.txt", by = "local" },
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic64_review.py -v", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E64-T01](E64-T01-selective-layouts.md), [E64-T02](E64-T02-same-name.md), [E64-T03](E64-T03-rare-retention.md), [E64-T04](E64-T04-correction-scope.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Check all claims, dependencies, measured denominators and adverse cases. Exercise the overturn and retest paths independently. Record the decision on the four-axis proposal without promoting a spike into the shipped path.

## Acceptance criteria

- [ ] RULE-64-99. Confirm the four pins, challenge the comparisons and give E15, E16 and E47 the measured trade-offs and remaining uncertainties.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
```

## Result

The [review](../findings/99-finalise.md) covers the four pinned comparisons, the observed distribution of reads per unchanged head in the original histories, two corrected defects and the remaining risks after erasure. Keep all readers experimental.
