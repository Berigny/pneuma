# E71-T01 · Distinguish objects, attachments and attributes

## Record

```record
trace = "ticket-walk/0"
subject = "task:objects"
context = "epic-71"
goal = "Owner request of 2026-12-28. Distinguish objects, attachments and attributes."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-01"
says = "Separate only checked independent subjects or attributes. Keep aliases, ambiguous relationships, missing links and same-subject objections. Check both sides of the badge and holder example and multiple domains."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/01-objects.md", sha256 = "0996b0ef57c9d0b1693044770016994f60f172bce151622577a41011f1e85b7e" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = "spikes/blind-recall/relations.py", sha256 = "0970c373f8a4a3254a9eabaddc1c774451eb3c118e5583ad0a7bdf3fa5840211" },
  { path = "spikes/blind-recall/test_relations.py", sha256 = "43682327527d51527ac9e54fca1cc866c07c9f6f818d738635b3ab4c931c5cf0" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relations.py' -v", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_badge_and_holder_are_separate_in_both_directions", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_bound_badge_code_stays_separate_from_its_holder", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_cap_and_badge_are_independent_objects", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_explain_contains_held_constraint_and_adaptation_traces", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_explain_overturns_a_separation_when_attribute_scope_is_uncertain", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_missing_links_or_context_never_supply_separation", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_paper_attributes_and_mug_attributes_are_checked_individually", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_possible_aliases_remain_visible", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_requested_holder_keeps_holder_objections", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_same_object_and_attribute_objection_is_retained", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_symmetric_links_do_not_propagate_through_their_cycles", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_two_named_bicycle_components_have_an_explicit_relationship", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_uncertain_attributes_even_on_separately_named_objects", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_relations.RelationTests.test_unknown_field_leaves_a_constraint_gap", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/01-objects.md).

## Acceptance criteria

- [x] RULE-71-01. Separate only checked independent subjects or attributes. Keep aliases, ambiguous relationships, missing links and same-subject objections. Check both sides of the badge and holder example and multiple domains.

## Verification

~~~sh
hence query explain ready-objects development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relations.py' -v
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the 14 named tests cited above. See [the finding](../findings/01-objects.md) for methods and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
