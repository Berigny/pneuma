# E74-T01 · Check bounded quantities without changing the quote

## Record

```record
trace = "ticket-walk/0"
subject = "task:quantities"
context = "epic-74"
goal = "Owner request of 2026-12-29. Check bounded quantities without changing the quote."
commit = "3aa6d61d07be290a5ad6ef171b71fd25cc5c5493"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-01"
disputed = "At 3aa6d61 incompatible measurements sometimes pass as title-cased labels. See the first independent review."
says = "Recognise bounded whole numbers with explicit units and compatible property types. Preserve exact character spans and wording. Reject malformed units, extra clauses, hedges and unsupported forms."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md", sha256 = "5b8fc77558f9a8ff88e7ba8c46fefdceece2a999fdaae3349847ac1283763884" },
  { path = "spikes/blind-recall/quantities.py", sha256 = "742351a58c5c7539e0d4b0c4216388b88d9ca5b7881d27cb9330f220b781aee4" },
  { path = "spikes/blind-recall/test_quantities.py", sha256 = "2eb310e3a87176186c5b249f53dfd92b3804d611f50745737b850db2ad8cb402" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_quantities.py' -v", by = "local" }
]
captured = [
  { run = "52382384101", job = "vectors", test = "test_quantities.Quantities.test_dimension_is_checked", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_quantities.Quantities.test_nonquantities_keep_their_existing_checks", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_quantities.Quantities.test_other_dimensions", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_quantities.Quantities.test_prior_measurements_and_descriptions", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_quantities.Quantities.test_volume_and_case", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_quantities.Quantities.test_whole_expression_and_bounds", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [ ] RULE-74-01. Recognise bounded whole numbers with explicit units and compatible property types. Preserve exact character spans and wording. Reject malformed units, extra clauses, hedges and unsupported forms.

See the [review counterexamples and retest requirements](../findings/02-review.md).

## Verification

~~~sh
hence query explain ready-quantities development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_quantities.py' -v
~~~

## Result

[CI 52382384101](https://github.com/Berigny/pneuma/actions/runs/52382384101) passed at [3aa6d61](https://github.com/Berigny/pneuma/commit/3aa6d61d07be290a5ad6ef171b71fd25cc5c5493). The vectors report confirms the 6 named tests cited above. See [the finding](../findings/01-measurements.md) for methods and limits.

Local checks are separate from CI. The combined reader missed 17 of the 24 answerable questions on the new histories. The separate question-removal diagnostic cannot count towards recovery.
