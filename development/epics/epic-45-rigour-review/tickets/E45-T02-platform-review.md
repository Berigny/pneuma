# E45-T02 · Separate tested capture paths from platform assumptions

## Record

```record
trace = "ticket-walk/0"
subject = "task:platform-review"
context = "epic-45"
goal = "Audit §§1.2–1.3, 8.3 item 9 and design §10. Separate tested capture paths from platform assumptions."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-45-02"
says = "Every proposed first-slice path has measured support or a tested fallback and explicit exclusion. The matrix separates simulated recovery, platform measurements and release trust. Windows support and production signing cannot be inferred from trial results."
artifacts = [
  { path = "development/epics/epic-45-rigour-review/findings/03-platforms.md" },
  { path = "tools/tests/test_platform_claims.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** reviewer. **Depends on** E19-T99 accepted, E20-T99 accepted, E22-T99 accepted.

**Origin** Audit §§1.2–1.3, 8.3 item 9 and design §10. Read the [contract](../epic-45.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Reconcile E19 host-by-host results and receipt fields. Check the 95% single-write criterion and view witness separately. Keep unsupported paths on their documented fallback. Never infer a desktop result from a headless probe.
2. Check E20 contention, checkpoint, interruption, full-day fallback and selected settings on the Mac. Check E22 key restore, signing probe and inert rendering. Keep test trust separate from fresh-machine distribution in E25.
3. Publish a matrix of host, build, filesystem, failure mode, evidence, exclusions and next test. Include E24-T07 as synthetic only, unsupported storage as unqualified and Windows durable writes in E32. CI should reject a missing row or a simulated result marked live.

## Acceptance criteria

- [ ] RULE-45-02. Every proposed first-slice path has measured support or a tested fallback and explicit exclusion. The matrix separates simulated recovery, platform measurements and release trust. Windows support and production signing cannot be inferred from trial results.

## Verification

```sh
hence query explain ready-platform-review development/epics/epic-45-rigour-review/epic-45-rigour-review.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_platform_claims.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
