# E74-T03 · Write an independent challenge for subject separation

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-74"
goal = "Owner request of 2026-12-29. Write an independent challenge for subject separation."
commit = "3aa6d61d07be290a5ad6ef171b71fd25cc5c5493"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-03"
says = "Supply new synthetic histories with exact keys for delayed facts, quantity spellings and adversarial objections. Withhold the prompts until the reader and run protocol are frozen."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md", sha256 = "5b8fc77558f9a8ff88e7ba8c46fefdceece2a999fdaae3349847ac1283763884" },
  { path = "spikes/blind-recall/scope_panel.py", sha256 = "c96c75444f83bbed15fb6c17df100a729a2586de4ff5e4ffed2db5ecbdbad880" },
  { path = "spikes/blind-recall/test_scope_panel.py", sha256 = "604647d9c83fde69984cfec400131f3a7a9ad52da3f685f106fd9509a01b7231" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scope_panel.py' -v", by = "local" }
]
captured = [
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_delayed_single_mentions_and_whole_number_spellings", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_distinct_named_measurements_appear_in_both_orders", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_exact_denominators_and_question_positions", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_exact_prior_citation_spans_and_forbidden_literals", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_histories_are_repeatable_and_disjoint", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_shared_values_and_same_subject_conflicts_have_distinct_expectations", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_panel.ScopePanelTests.test_unresolved_quantity_and_language_probes_require_silence", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [x] RULE-74-03. Supply new synthetic histories with exact keys for delayed facts, quantity spellings and adversarial objections. Withhold the prompts until the reader and run protocol are frozen.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scope_panel.py' -v
~~~

## Result

[CI 52382384101](https://github.com/Berigny/pneuma/actions/runs/52382384101) passed at [3aa6d61](https://github.com/Berigny/pneuma/commit/3aa6d61d07be290a5ad6ef171b71fd25cc5c5493). The vectors report confirms the 7 named tests cited above. See [the finding](../findings/01-measurements.md) for methods and limits.

Local checks are separate from CI. The combined reader missed 17 of the 24 answerable questions on the new histories. The separate question-removal diagnostic cannot count towards recovery.
