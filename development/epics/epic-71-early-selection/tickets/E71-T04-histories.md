# E71-T04 · Author independent unfamiliar histories

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-71"
goal = "Owner request of 2026-12-28. Author independent unfamiliar histories."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-04"
says = "Create longer synthetic conversations and separate answer keys without seeing reader changes. Include rare, conflicting, indirect, unanswerable and related-object probes with exact earlier sources."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/04-histories.md", sha256 = "5b66b2854fd0a750a053e1c948f94dfa4a405a5ad48cb10efe6c3cced20d64d5" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = "spikes/blind-recall/fresh_panel.py", sha256 = "32703c44a6eb6d05a7bb53f5a9bcfea1ca702b45ee2c5d71d15921842ef40fbd" },
  { path = "spikes/blind-recall/test_fresh_panel.py", sha256 = "d71041448058949d182c1f4a6b0662982d7eb44476658091e0f34d3a82e864c0" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_fresh_panel.py' -v", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.Interchange.test_each_call_returns_fresh_unlinked_prompt_and_key_containers", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.Interchange.test_key_validation_refuses_future_or_question_sources_bad_spans_and_forbidden_quotes", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.Interchange.test_keys_quote_only_exact_unicode_spans_from_earlier_statements", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.Interchange.test_two_sessions_have_plain_prompts_and_exact_key_fields", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_corrected_literal_uses_a_fresh_statement_that_excludes_the_obsolete_value", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_named_subjects_and_scopes_are_disjoint_across_sessions", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_old_conflicting_statement_is_in_the_prior_cut_of_the_repeated_question", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_rare_literals_are_distinct_single_mentions_at_least_150_prompts_back", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_related_objects_include_positive_and_withheld_controls", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_unfamiliar_questions_follow_all_expected_positive_canonical_probes", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_fresh_panel.PanelControls.test_unrelated_reports_and_completed_activities_fill_the_early_history", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/04-histories.md).

## Acceptance criteria

- [x] RULE-71-04. Create longer synthetic conversations and separate answer keys without seeing reader changes. Include rare, conflicting, indirect, unanswerable and related-object probes with exact earlier sources.

## Verification

~~~sh
hence query explain ready-histories development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_fresh_panel.py' -v
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the 11 named tests cited above. See [the finding](../findings/04-histories.md) for methods and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
