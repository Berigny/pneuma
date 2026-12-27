# E70-T01 · Check relevance at each subject boundary

## Record

```record
trace = "ticket-walk/0"
subject = "task:exclude"
context = "epic-70"
goal = "Owner request of 2026-12-28. Check relevance at each subject boundary."
commit = "6cebe307023325d052c7d9a1ed671a6a992412b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-01"
says = "Use the existing constraint and adaptation passes to justify exclusions, covering safe narration, unrelated fields, missing qualifiers and dangerous exceptions. Preserve uncertain and adverse evidence at every depth."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/01-exclude.md", sha256 = "3649b9f65ae01f33a421721dd05c8cf5283509c15499ec86dd3a40508bb5e9dd" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/relevance.py", sha256 = "970251c651b823bfdc84f71104ca763b629d13a86ff7b4ab002b288534f476a7" },
  { path = "spikes/blind-recall/test_relevance.py", sha256 = "1e196011abaf5fc02d24817474e45b12fcb211ce26619a717787f33416cd8ca4" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relevance.py' -v", by = "local" }
]
captured = [
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_a_possible_activity_referent_overturns_the_default_at_every_depth", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_activity_requires_one_unqualified_action_and_object", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_adverse_reports_are_retained_even_for_another_field", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_all_parsed_same_field_reports_are_retained", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_ambiguous_assertive_surfaces_cannot_prove_exclusion", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_bounded_narration_can_skip_around_a_rare_report", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_complete_closed_activities_are_excluded", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_context_includes_target_value_and_order_of_events", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_independent_properties_need_comparable_scope", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_missing_qualifiers_leave_a_gap_at_every_depth", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_only_a_pure_supported_earlier_question_is_excluded", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_skip_requires_a_held_engine_decision", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_unknown_text_holds_and_explanation_replays", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_relevance.RelevanceTests.test_unsupported_or_ambiguous_current_question_holds", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/01-exclude.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-70-01. Use the existing constraint and adaptation passes to justify exclusions, covering safe narration, unrelated fields, missing qualifiers and dangerous exceptions. Preserve uncertain and adverse evidence at every depth.

## Verification

```sh
hence query explain ready-exclude development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relevance.py' -v
```

## Result

[CI 52169006109](https://github.com/Berigny/pneuma/actions/runs/52169006109) passed at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The vectors report confirms the 14 named tests cited above. See [the finding](../findings/01-exclude.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
