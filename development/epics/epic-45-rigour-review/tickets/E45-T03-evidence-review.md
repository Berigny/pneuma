# E45-T03 · Recheck the freeze against the current revision

## Record

```record
trace = "ticket-walk/0"
subject = "task:evidence-review"
context = "epic-45"
goal = "Foundation §§5.11 and 7, design §10 and audit §8. Recheck the freeze against the current revision."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-45-03"
says = "The reviewed revision resolves every relied-on claim to matching evidence. Missing coverage, outstanding amendments without successful retest, disputed claims and unapproved changes block the app handoff."
artifacts = [
  { path = "development/epics/epic-45-rigour-review/findings/04-release-basis.md" },
  { path = "development/tools/test_plan_walk.py" }
]
```

## Summary

**Role** reviewer. **Depends on** E17-T99 accepted, E45-T01, E45-T02.

**Origin** Foundation §§5.11 and 7, design §10 and audit §8. Read the [contract](../epic-45.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Enumerate relied-on claims, pins, current files, exact job ids and named tests. Compare the accepted revisions to the proposed app base. Trace every drift report to an unchanged section, fresh covering evidence or a blocking repair ticket. Preserve earlier Results.
2. Check Gate C including quote and full recall reruns, the Gate D freeze, screen and erasure canaries, mutation results and replay on both logs. Explicitly separate measured limits from amendments. An unsupported or omitted required measure blocks this review.
3. Build a repeatable negative check for a changed artifact, missing report or unsupported approval. Record residual uncertainties with owners, affected scope and conditions for rechecking. Re-open the relevant control if the candidate changes.

## Acceptance criteria

- [ ] RULE-45-03. The reviewed revision resolves every relied-on claim to matching evidence. Missing coverage, outstanding amendments without successful retest, disputed claims and unapproved changes block the app handoff.

## Verification

```sh
hence query explain ready-evidence-review development/epics/epic-45-rigour-review/epic-45-rigour-review.spl
python3 -B -m unittest discover -s development/tools -p test_plan_walk.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
