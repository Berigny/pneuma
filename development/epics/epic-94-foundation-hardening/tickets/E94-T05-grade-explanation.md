# E94-T05 · Grade explanation

## Record

```record
trace = "ticket-walk/0"
subject = "task:grade-explanation"
context = "epic-94"
goal = "Compare grade-first presentation with the sorted profile on all 64 labelled level triples while preserving the 336 display, labelled factors, use credit and rule decisions."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-05"
says = "Compare grade-first presentation with the sorted profile on all 64 labelled level triples while preserving the 336 display, labelled factors, use credit and rule decisions."
artifacts = [
  { path = "crates/pneuma-grade/src/display.rs" },
  { path = "crates/pneuma-grade/src/level.rs" },
  { path = "development/tools/foundation_audit.py" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" }
]
checks = [{ command = "python -I -B development/tools/foundation_audit.py", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Grades. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). T01.

## Tasks

Retain distinct axes when permuting the levels. Test the three strict inversions, ties and zero-factor cases, including input changes at unchanged grade. Verify grade-first ordering for display only, no worker selection or credit from the alternative score, and unchanged historical results.

## Acceptance criteria

- [ ] RULE-94-05. Compare grade-first presentation with the sorted profile on all 64 labelled level triples while preserving the 336 display, labelled factors, use credit and rule decisions.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

Awaiting independent evidence.
