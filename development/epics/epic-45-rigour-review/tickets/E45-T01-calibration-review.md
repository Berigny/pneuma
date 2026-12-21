# E45-T01 · Check quote and similarity evidence

## Record

```record
trace = "ticket-walk/0"
subject = "task:calibration-review"
context = "epic-45"
goal = "Design §12 items 3 and 8 and audit §8.3. Check quote and similarity evidence."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-45-01"
says = "The evaluation can be reproduced from aggregate counts and synthetic checks. Unsupported limits cannot pass as calibrated. The chosen model and thresholds trace to E21 with explicit repeatability scope."
artifacts = [
  { path = "development/epics/epic-45-rigour-review/findings/02-calibration.md" },
  { path = "tools/tests/test_calibration_report.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** reviewer. **Depends on** E21-T99 accepted.

**Origin** Design §12 items 3 and 8 and audit §8.3. Read the [contract](../epic-45.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Use the approved E21 evaluation and held-out synthetic labels. Require at least 300 independently labelled reply and record pairs and report the one-sided 95% upper bound. At 300 pairs one false use misses the below-1% target. Compare a longer span or tighter frequency cap on fresh held-out labels before recommending a change.
2. Compare 8-bit and baseline retrieval at 50,000 on size, latency, list stability and false neighbours. Test bucket edges and tie breaks. Treat the suggested 5% ceiling as a candidate. Keep similarity out of evidence.
3. Check the reported counts from CI fixtures. Report selection bias, repeated records and session dependence. A changed frozen rule returns to the owning epic for versioning.

## Acceptance criteria

- [ ] RULE-45-01. The evaluation can be reproduced from aggregate counts and synthetic checks. Unsupported limits cannot pass as calibrated. The chosen model and thresholds trace to E21 with explicit repeatability scope.

## Verification

```sh
hence query explain ready-calibration-review development/epics/epic-45-rigour-review/epic-45-rigour-review.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_calibration_report.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
