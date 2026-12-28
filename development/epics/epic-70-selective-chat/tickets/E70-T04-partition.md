# E70-T04 · Measure a disposable candidate directory

## Record

```record
trace = "ticket-walk/0"
subject = "task:partition"
context = "epic-70"
goal = "Owner request of 2026-12-28. Measure a disposable candidate directory."
commit = "6cebe307023325d052c7d9a1ed671a6a992412b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-04"
says = "Build one immutable view for repeated questions. Compare direct inspection with indexed selection, retaining every unknown and same-field objection. Measure build, lookup and revisits, testing invalidation and parity."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/04-partition.md", sha256 = "c04aaae3ad31a51b302e451cff6fb3467060f327a0bb122c53ca1544d56556d5" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/read_partition.py", sha256 = "9cbba7378729a05a2378a2ca01f354da793887165b04cf5eae488a1093d182e9" },
  { path = "spikes/blind-recall/test_read_partition.py", sha256 = "fbba77b0b38cb3572d752146cf9aeb4b65dec4dc207d924a06ba8baf4e0ae252" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_partition.py' -v", by = "local" }
]
captured = [
  { run = "52169006109", job = "vectors", test = "test_read_partition.ParseReuse.test_collected_reports_do_not_change_the_view", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_ambiguous_names_and_old_questions_are_retained", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_gaps_never_supply_text_or_a_field_to_exclude", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_malformed_shapes_fail_instead_of_looking_like_empty_results", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_missing_exact_question_field_preserves_all_rows", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_ordered_parity_across_a_varied_history", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_rebuild_after_changes_does_not_reuse_field_or_gap_verdicts", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_revisits_parse_fresh_questions_without_reparsing_the_fixed_rows", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_read_partition.ReadPartitionTests.test_same_field_objections_survive_at_every_scope", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/04-partition.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-70-04. Build one immutable view for repeated questions. Compare direct inspection with indexed selection, retaining every unknown and same-field objection. Measure build, lookup and revisits, testing invalidation and parity.

## Verification

```sh
hence query explain ready-partition development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_partition.py' -v
```

## Result

[CI 52169006109](https://github.com/Berigny/pneuma/actions/runs/52169006109) passed at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The vectors report confirms the 9 named tests cited above. See [the finding](../findings/04-partition.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
