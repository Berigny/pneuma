# E90-T02 · Alternate-operator drill

## Record

```record
trace = "ticket-walk/0"
subject = "task:alternate-operator-drill"
context = "epic-90"
goal = "Phase D. Export a mature assistant from Operator A and resume it under an independently implemented Operator B with registry, evaluator, selector and inference providers replaced, with no permission, toll or control from A."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-90-02"
says = "The alternate-operator drill exports a mature assistant from Operator A and resumes it under an independently implemented Operator B with registry, evaluator, selector and inference providers replaced, with no permission, toll or control from A."
artifacts = [
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "development/epics/epic-86-sovereign-continuity/tickets/E86-T03-recovery-bundle.md" }
]
checks = [{ command = "Not run: waits for E90-T01 and E86-T03", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the alternate-operator drill. **Depends on** E90-T01 and E86-T03.

## Tasks

1. Create and mature an assistant under Operator A, then export the complete canonical vault and recovery material.
2. Open it under an independently implemented Operator B without permission from A, and replace the registry, evaluator, selector and inference providers, including a local worker.
3. Resume the same instance with identical surviving state, policy and provenance; verify withdrawn and erased material remains unavailable and A receives no continuing toll or control.

## Acceptance criteria

- [ ] RULE-90-02. The alternate-operator drill exports a mature assistant from Operator A and resumes it under an independently implemented Operator B with registry, evaluator, selector and inference providers replaced, with no permission, toll or control from A.

## Verification

```sh
HENCE_AGENT=engineer hence task complete alternate-operator-drill development/epics/epic-90-operator-neutrality/epic-90-operator-neutrality.spl --agent engineer
```

## Result

Not started.
