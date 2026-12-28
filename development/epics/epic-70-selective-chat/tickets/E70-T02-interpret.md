# E70-T02 · Compete on checked interpretations

## Record

```record
trace = "ticket-walk/0"
subject = "task:interpret"
context = "epic-70"
goal = "Owner request of 2026-12-28. Compete on checked interpretations."
commit = "6cebe307023325d052c7d9a1ed671a6a992412b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-02"
says = "Generate candidate interpretations from the question alone. Check explicit relationships or unambiguous restatement, withhold unresolved alternatives and preserve source spans. Verify that disagreement outside the candidate list still counts."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/02-interpret.md", sha256 = "da6d8b112c653cebeb767bab2f6e415498f393fd0b3b7d8eef88994e31c12987" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/readings.py", sha256 = "d43625cf46a8204a29a8ca45f09c366cfdfd6f96d48c14b66b3f81e8fd32fea0" },
  { path = "spikes/blind-recall/test_readings.py", sha256 = "c3709770aa70e5a0b14be3d223c780f26d6bb2eb2509ee19700c1eba1c799819" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_readings.py' -v", by = "local" }
]
captured = [
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_answers_cannot_substitute_for_a_binding", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_binding_names_and_repeats", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_competition_really_overturns_existing_support_in_engine", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_denial_and_doubt_keep_their_roles", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_invalid_cut_cannot_narrow_alternatives", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_literal_unicode_span_is_checked_without_rewriting_source", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_near_names_and_unrelated_fields_cannot_choose_or_block", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_off_shortlist_objections_still_count_at_both_checks", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_partial_scopes_and_omitted_middle_qualifiers_withhold", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_supported_correction_uses_transition_and_requires_a_live_predecessor", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_supported_questions_pass_through_and_unknown_forms_stay_unknown", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_unambiguous_restatements_and_question_only_alternatives", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_unavailable_text_is_opaque_and_names_no_binding", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_readings.ReadingsTests.test_unknown_and_binding_only_are_left_to_release_checker", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/02-interpret.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-70-02. Generate candidate interpretations from the question alone. Check explicit relationships or unambiguous restatement, withhold unresolved alternatives and preserve source spans. Verify that disagreement outside the candidate list still counts.

## Verification

```sh
hence query explain ready-interpret development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_readings.py' -v
```

## Result

[CI 52169006109](https://github.com/Berigny/pneuma/actions/runs/52169006109) passed at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The vectors report confirms the 14 named tests cited above. See [the finding](../findings/02-interpret.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
