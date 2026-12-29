# E74-T04 · Compare the readers and exercise direct chat

## Record

```record
trace = "ticket-walk/0"
subject = "task:comparison"
context = "epic-74"
goal = "Owner request of 2026-12-29. Compare the readers and exercise direct chat."
commit = "3aa6d61d07be290a5ad6ef171b71fd25cc5c5493"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-74-04"
says = "Replay the original and new panels with a fixed control and separate interventions. Compare full and selective reads, source spans, holds and losses. Use direct cited answers by default and only explicit, checked interpretation in the trial chat."
artifacts = [
  { path = "spikes/blind-recall/scoped-objections.md", sha256 = "5b8fc77558f9a8ff88e7ba8c46fefdceece2a999fdaae3349847ac1283763884" },
  { path = "spikes/blind-recall/scope_run.py", sha256 = "212f2571840597a7d591b06c2d0a9975153feb9bf1a4177563302980b24e829e" },
  { path = "spikes/blind-recall/test_scope_run.py", sha256 = "08d385aebfeca8bd5132908428ce53392c9669c007a0770786dc97984aa8d6cd" },
  { path = "spikes/blind-recall/checked_read.py", sha256 = "07fc98fe4950551afba9a8b79e8bc5ecb0aedb4b043e7158ffcde1649d15227c" },
  { path = "spikes/blind-recall/cited_chat.py", sha256 = "8647e130355c0d79a4bf72f8fe00af3a98f3a72ddbc61c5075931dd014cf1de0" },
  { path = "spikes/blind-recall/test_cited_chat.py", sha256 = "3b371c286b77ca482e439de054c0631d060ba35dae1ee8f87558f4e3e2d0560c" },
  { path = "spikes/local-http-api/README.md", sha256 = "880e5de659875bd80e27db918c4c1d10ea2f3c5ebde2d7a10caf13f04df01e09" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scope_run.py' -v", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_cited_chat.py' -v", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/scope_run.py <trial-bridge> <archive>", by = "local" }
]
captured = [
  { run = "52382384101", job = "vectors", test = "test_cited_chat.ActualBridge.test_synthetic_trial_answers_with_actual_id_then_withholds", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_cited_chat.Delivery.test_fact_uses_literal_and_character_offsets_without_provider", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_cited_chat.Delivery.test_interpretation_supplies_only_the_bound_assertion", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_cited_chat.Delivery.test_no_fallback_after_a_failed_read", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_cited_chat.Delivery.test_no_provider_on_unsettled_question", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_cited_chat.Delivery.test_optional_interpretation_requires_a_reported_value", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_run.Accounting.test_answer_needs_both_the_value_and_prior_receipt", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_run.Accounting.test_both_paths_refuse_a_missing_body", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" },
  { run = "52382384101", job = "vectors", test = "test_scope_run.PairedVault.test_all_histories_with_full_and_selected_bodies", report = "0ad312e5799e0c00e5c1e388bb88ab67c370b2b4058502b5a8110443f6c96cdf" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [background](../findings/SYNTHESIS.md), [contract](../epic-74.contract.yaml), [claim register](../claim-register.yaml) and [decision](../../../../docs/decisions.md#scoped-objections).

## Tasks

Follow the [protocol](../../../../spikes/blind-recall/scoped-objections.md) for this comparison. Use synthetic data only. Keep negative cases and record local actions separately.

## Acceptance criteria

- [x] RULE-74-04. Replay the original and new panels with a fixed control and separate interventions. Compare full and selective reads, source spans, holds and losses. Use direct cited answers by default and only explicit, checked interpretation in the trial chat.

## Verification

~~~sh
hence query explain ready-comparison development/epics/epic-74-scoped-objections/epic-74-scoped-objections.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_scope_run.py' -v
~~~

## Result

[CI 52382384101](https://github.com/Berigny/pneuma/actions/runs/52382384101) passed at [3aa6d61](https://github.com/Berigny/pneuma/commit/3aa6d61d07be290a5ad6ef171b71fd25cc5c5493). The vectors report confirms the 9 named tests cited above. See [the finding](../findings/01-measurements.md) for methods and limits.

Local checks are separate from CI. The combined reader missed 17 of the 24 answerable questions on the new histories. The separate question-removal diagnostic cannot count towards recovery.
