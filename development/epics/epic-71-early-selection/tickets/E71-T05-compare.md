# E71-T05 · Compare early reads against complete reads

## Record

```record
trace = "ticket-walk/0"
subject = "task:compare"
context = "epic-71"
goal = "Owner request of 2026-12-28. Compare early reads against complete reads."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-05"
says = "Check both decision and source parity, count body opens, context bytes, timing and losses on the older and independently authored histories. Keep prior evidence and hold on missing receipts."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/05-compare.md", sha256 = "792d0edef879337a636c320918ad7f92b843bf6a010e72b307ef7f128c49966e" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = ".github/workflows/ci.yml", sha256 = "d120a1043a05290f92bcfed1ccd8f0afacb714ae5a45a176a2add78b0a4acf6f" },
  { path = "spikes/blind-recall/early_chat.py", sha256 = "7411e4e5d9412c9e6282a78bc4bd21330ece0ca168c62056d049a2df61f0cd9f" },
  { path = "spikes/blind-recall/test_early_chat.py", sha256 = "6804082552d4f6fc33a87b95a44a985b24eac579a34e2cbc205b1b076ce92e47" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_early_chat.py' -v", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/early_chat.py", by = "local" },
  { command = "python3 -I -B -X utf8 target/prior71.py <trial-bridge>", by = "local" },
  { command = "python3 -I -B -X utf8 target/why71.py", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/early_chat.py <trial-bridge> target/packets71.json", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_alias_ambiguity_and_old_review_cases_survive_selection", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_current_and_replaced_literals_survive_relationship_filtering", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_frozen_public_panels_report_all_losses_and_gains", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_invalid_counts_or_substituted_source_abort", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_mentions_of_the_referent_and_repeated_labels", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_protect_predecessors_and_retain_every_candidate_interpretation", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_relationships_recover_an_answer_without_widening_citation_rights", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_selection_is_based_on_metadata_before_the_transport_opens_bodies", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_shifted_labels_cannot_clear_an_objection", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_unavailable_and_caution_rows_cannot_supply_an_exclusion", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.RealVault.test_dense_known_relations_and_late_objection", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.RealVault.test_independent_scripts_on_the_selected_and_complete_bridge", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/05-compare.md).

## Acceptance criteria

- [x] RULE-71-05. Check both decision and source parity, count body opens, context bytes, timing and losses on the older and independently authored histories. Keep prior evidence and hold on missing receipts.

## Verification

~~~sh
hence query explain ready-compare development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_early_chat.py' -v
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the 12 named tests cited above. See [the finding](../findings/05-compare.md) for methods and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.

On 37 new probes, support rose from 13 to 17 of 24 with no losses. All 13 required holds and eight rare answers survived. Complete and early reads agreed on decisions, citations and retained IDs. Prompt opens fell from 5,554 to 5,267. Separate the 287 to 7 favourable control from this result. The [measurements](../findings/07-measurements.md) show all seven misses, the earlier scripts, timings and the limits of the comparison.
