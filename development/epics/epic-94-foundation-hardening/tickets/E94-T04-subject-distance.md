# E94-T04 · Subject overlap and dense paths

## Record

```record
trace = "ticket-walk/0"
subject = "task:subject-distance"
context = "epic-94"
goal = "Compare mode overlap and dense lookup with exact retrieval on unseen subject questions without granting new openings or changing the supported set."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-04"
says = "Compare mode overlap and dense lookup with exact retrieval on unseen subject questions without granting new openings or changing the supported set."
artifacts = [
  { path = "crates/pneuma-depth/src/lib.rs" },
  { path = "crates/pneuma-lattice/src/routes.rs" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "spikes/local-http-api/node/src/subjectFocus.js" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Retrieval. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). T01.

## Tasks

Use E93-T02 and T03 as controls. Enumerate all valid paths, invalid slots, route exceptions and closed ancestors. Compare the original rare questions separately from independent paraphrases, negations and confusing roles. Record first supported hit, top six, answer, silence and citation equivalence. Reject changes to admissibility, authority or historical identity.

## Acceptance criteria

- [ ] RULE-94-04. Compare mode overlap and dense lookup with exact retrieval on unseen subject questions without granting new openings or changing the supported set.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

Awaiting independent evidence.
