# E46-T01 · Test sparse votes and saturation before opening categories

## Record

```record
trace = "ticket-walk/0"
subject = "task:probation-study"
context = "epic-46"
goal = "Audit §§5.3–5.4, 6.3 and case P-T1, design §12 item 4. Test sparse votes and saturation before opening categories."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-46-01"
says = "The experimental policy abstains or extends on no use. The reproducible comparison distinguishes false openings, false saturation, power and coverage. Proposed floors remain candidates for E30-T04 and E30-T05."
artifacts = [
  { path = "development/epics/epic-46-category-experiments/findings/02-windows.md" },
  { path = "tools/tests/test_category_windows.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** E45-T99 accepted.

**Origin** Audit §§5.3–5.4, 6.3 and case P-T1, design §12 item 4. Read the [contract](../epic-46.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Reproduce all-zero use over four sessions of five recalls. Compare the published vote with abstention on double-zero, positive category use and a defined insufficient-data outcome. Treat forks as one family. Test exact ties, one-sided zero, empty denominators and both fixed thirds boundaries.
2. Compare 4×5, 8×8 and 12×10 windows at the 6:5 margin under sparse, null and improved use, including family correlation. Publish exact counts or a reproducible simulation with denominators, uncertainty, false openings, power and abstentions. Do not assume the suggested floors meet the claimed rates.
3. Evaluate saturation at several floors under healthy and saturated rates, including skewed branch gains. Carry forward the smallest supported window or report insufficient data. No activation from zero use.

## Acceptance criteria

- [ ] RULE-46-01. The experimental policy abstains or extends on no use. The reproducible comparison distinguishes false openings, false saturation, power and coverage. Proposed floors remain candidates for E30-T04 and E30-T05.

## Verification

```sh
hence query explain ready-probation-study development/epics/epic-46-category-experiments/epic-46-category-experiments.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_category_windows.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
