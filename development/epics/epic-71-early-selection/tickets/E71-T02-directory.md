# E71-T02 · Route source IDs before reading bodies

## Record

```record
trace = "ticket-walk/0"
subject = "task:directory"
context = "epic-71"
goal = "Owner request of 2026-12-28. Route source IDs before reading bodies."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-02"
says = "Keep an immutable sequence of receipt metadata with no source bodies or answers. Preserve unknowns, objections and order. Fail closed on bad cuts, replacements and unavailable rows. Measure selection independently."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/02-directory.md", sha256 = "2db9e8563582ecd868799f600c3275b726279ba60593b2f61252ed0d0406dbbe" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = "spikes/blind-recall/routing.py", sha256 = "0c9b3890b2ff5783910a3fa8f3b2ff75eebcd314077f7580477c9c4c1169b805" },
  { path = "spikes/blind-recall/test_routing.py", sha256 = "9d1f14c6462f0c479e55237d65aab89e6cfe99b3d4a2b72d6cb9b8e6576cc21d" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_routing.py' -v", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_all_readings_must_separate_and_each_pair_is_checked_once", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_append_returns_a_fresh_snapshot_and_rejects_cross_column_reuse", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_exact_cut_keeps_unknown_and_same_field_in_order", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_invalid_rows_and_wanted_shapes_are_rejected", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_no_reading_checks_cut_and_never_asks_for_exclusions", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_only_literal_true_can_exclude_and_rechecks_do_not_reuse_verdicts", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_parity_on_matched_mixed_fields_and_two_readings", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_predicate_failure_escapes_and_cannot_cache_a_partial_result", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_rebuilt_cut_keeps_an_unavailable_field_even_with_identical_receipts", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_routing.DirectoryTests.test_stale_replacement_reorder_and_malformed_pairs_refuse_before_predicate", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/02-directory.md).

## Acceptance criteria

- [x] RULE-71-02. Keep an immutable sequence of receipt metadata with no source bodies or answers. Preserve unknowns, objections and order. Fail closed on bad cuts, replacements and unavailable rows. Measure selection independently.

## Verification

~~~sh
hence query explain ready-directory development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_routing.py' -v
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the 10 named tests cited above. See [the finding](../findings/02-directory.md) for methods and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
