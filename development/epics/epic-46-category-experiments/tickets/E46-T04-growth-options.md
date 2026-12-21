# E46-T04 · Specify bounded growth and format choices

## Record

```record
trace = "ticket-walk/0"
subject = "task:growth-options"
context = "epic-46"
goal = "Design §12 items 4, 10 and 11 and audit §8.3. Specify bounded growth and format choices."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-46-04"
says = "Synthetic lifecycle and format cases expose exhaustion, silent reuse and misclassification. Every option has a disposition, a receiving ticket and a test that could reverse it. No automatic opening is enabled by this study."
artifacts = [
  { path = "development/epics/epic-46-category-experiments/findings/05-options.md" },
  { path = "tools/tests/test_growth_options.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** E46-T01, E46-T02, E46-T03.

**Origin** Design §12 items 4, 10 and 11 and audit §8.3. Read the [contract](../epic-46.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Compare parent-by-parent, minimum-parent and union shares, sibling containment and the existing distinctness bands. Model active versus lifetime caps, automatic openings, probation concurrency, cooldown, refusal charges, dormancy, retirement and address exhaustion.
2. Test transitions near budget limits. Preserve old addresses, exact retrieval and refusal history. Compare validated Motion and Measurements fixtures with malformed and mislabeled input. Keep raw tool output under Actions and existing placement defaults until a new version is authorised.
3. Deliver a retain, revise or defer recommendation per option with risk, counterexample, decision owner and destination in E30, E33 or E34. Keep any unapproved interpretation out of current rules.

## Acceptance criteria

- [ ] RULE-46-04. Synthetic lifecycle and format cases expose exhaustion, silent reuse and misclassification. Every option has a disposition, a receiving ticket and a test that could reverse it. No automatic opening is enabled by this study.

## Verification

```sh
hence query explain ready-growth-options development/epics/epic-46-category-experiments/epic-46-category-experiments.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_growth_options.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
