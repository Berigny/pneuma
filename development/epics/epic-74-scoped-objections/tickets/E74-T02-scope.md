# E74-T02 · Keep objections within checked subject boundaries

## Record

```record
trace = "ticket-walk/0"
subject = "task:scope"
context = "epic-74"
goal = "Owner request of 2026-12-29. Keep objections within checked subject boundaries."
commit = "3aa6d61d07be290a5ad6ef171b71fd25cc5c5493"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-02"
says = "Only discharge a complete positive assertion when its subject is demonstrably separate. Protect competing values, changed roles, aliases, unresolved language, objections, corrections and missing evidence. Preserve ordered cuts and citation authority."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md", sha256 = "5b8fc77558f9a8ff88e7ba8c46fefdceece2a999fdaae3349847ac1283763884" },
  { path = "spikes/blind-recall/scoped.py", sha256 = "508309b3aa007bc8c12c7679a5de384c91732476bb21b83e690af370f34e7e75" },
  { path = "spikes/blind-recall/test_scoped.py", sha256 = "ce27c965d3638d0431327f0b258511aa715cf5f5a3f02dde694bb6c5e4cd090b" },
  { path = "spikes/blind-recall/chat_decision.py", sha256 = "b985ea14b62973c3f59903bb38c3af6086611fb2bb05e77c36073eafa69c5627" },
  { path = "spikes/blind-recall/delivery.py", sha256 = "fc07c314a06848d7420cd25e278642506b9c754f404f32c6d61ce04faa48bc67" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scoped.py' -v", by = "local" }
]
captured = [
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_bad_measurements_cannot_be_excluded_by_distinct_names", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_correction_and_reintroduced_old_statement", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_measured_compound_property_keeps_catalogue_boundary", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_missing_authority_incomplete_or_retired_cut", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_named_place_exception_cannot_create_evidence", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_no_unit_conversions_or_settling_by_appearance", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_object_property_is_separate_only_with_a_checked_value", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_old_control_and_indexed_path_remain_separate", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_place_cannot_borrow_subject_or_disguise_a_shared_value", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_plain_separate_objects_and_ambiguous_alias", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_quantity_has_the_original_span_and_bound_scope", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_quantity_regression_and_counterfactuals", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scoped.Objections.test_real_objections_and_narration_stay_live", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [x] RULE-74-02. Only discharge a complete positive assertion when its subject is demonstrably separate. Protect competing values, changed roles, aliases, unresolved language, objections, corrections and missing evidence. Preserve ordered cuts and citation authority.

## Verification

~~~sh
hence query explain ready-scope development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scoped.py' -v
~~~

## Result

[CI 52382384101](https://github.com/Berigny/pneuma/actions/runs/52382384101) passed at [3aa6d61](https://github.com/Berigny/pneuma/commit/3aa6d61d07be290a5ad6ef171b71fd25cc5c5493). The vectors report confirms the 13 named tests cited above. See [the finding](../findings/01-measurements.md) for methods and limits.

Local checks are separate from CI. The combined reader missed 17 of the 24 answerable questions on the new histories. The separate question-removal diagnostic cannot count towards recovery.
