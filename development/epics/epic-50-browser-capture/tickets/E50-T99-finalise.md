# E50-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-50"
goal = "Epic 50 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-50-browser-capture/findings/99-review.md" },
  { path = "development/epics/epic-50-browser-capture/claim-register.yaml" },
  { path = "development/epics/epic-50-browser-capture/epic-50.contract.yaml" }
]
```

## Summary

**Role** reviewer. **Depends on** [E50-T01](E50-T01-extension-decision.md), [E50-T02](E50-T02-native-host-framing.md), [E50-T03](E50-T03-extension-page-spike.md), [E50-T04](E50-T04-real-browser-run.md).

**Origin** Epic 50 contract and claim register. Read the [contract](../epic-50.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. The owner has a recorded decision on whether the extension becomes a capture path, its standing against paste and its phase, from spikes that show the framing, the size limits and the two copies agreeing on a synthetic page.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E26 or E31 the spike results and the decision. E37's relay stays as planned unless the decision replaces it. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-50-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
