# E74-T01 · Check bounded quantities without changing the quote

## Record

```record
trace = "ticket-walk/0"
subject = "task:quantities"
context = "epic-74"
goal = "Owner request of 2026-12-29. Check bounded quantities without changing the quote."
commit = "5b9c1403e6fb814309d26b5429825dfaa1127199"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-01"
says = "Recognise bounded whole numbers with explicit units and compatible property types. Preserve exact character spans and wording. Reject malformed units, extra clauses, hedges and unsupported forms."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md", sha256 = "5b8fc77558f9a8ff88e7ba8c46fefdceece2a999fdaae3349847ac1283763884" },
  { path = "spikes/blind-recall/quantities.py", sha256 = "433f3400874e47415a94530b47dbf0e027ff32376fda0a74f8959222162df31f" },
  { path = "spikes/blind-recall/test_quantities.py", sha256 = "b685bbfbe1f58f6bcc7376170145e1a2f32788378d22d4b2c3474d927dd5eb3a" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_quantities.py' -v", by = "local" }
]
captured = [
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_code_is_not_a_measurement", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_compound_colours_need_positive_support", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_dimension_is_checked", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_nonquantities_keep_their_existing_checks", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_other_dimensions", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_prior_measurements_and_descriptions", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_quantities_cannot_be_colour_labels", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_reviewer_counterexamples_in_disposable_vaults", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_title_case_cannot_override_an_invalid_measurement", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_volume_and_case", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" },
  { run = "52400909779", job = "vectors", test = "test_quantities.Quantities.test_whole_expression_and_bounds", report = "f2e2ba010b47d2585d54b6a64d26449458ad525de3e3c74c654f987a263d7bba" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [x] RULE-74-01. Recognise bounded whole numbers with explicit units and compatible property types. Preserve exact character spans and wording. Reject malformed units, extra clauses, hedges and unsupported forms.

See the [review counterexamples and retest requirements](../findings/02-review.md).

## Verification

~~~sh
hence query explain ready-quantities development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_quantities.py' -v
~~~

## Result

[CI 52382384101](https://github.com/Berigny/pneuma/actions/runs/52382384101) passed at [3aa6d61](https://github.com/Berigny/pneuma/commit/3aa6d61d07be290a5ad6ef171b71fd25cc5c5493). The vectors report confirms the 6 named tests cited above. See [the finding](../findings/01-measurements.md) for methods and limits.

Local checks are separate from CI. The combined reader missed 17 of the 24 answerable questions on the new histories. The separate question-removal diagnostic cannot count towards recovery.

### Retest after independent review

[CI 52400909779](https://github.com/Berigny/pneuma/actions/runs/52400909779) passed at [5b9c140](https://github.com/Berigny/pneuma/commit/5b9c1403e6fb814309d26b5429825dfaa1127199). The vectors report confirms the eleven named checks above including the four counterexamples in disposable vaults. See the [final retest](../findings/04-final-retest.md). The earlier result is historical. Its six controls predated the counterexamples.
