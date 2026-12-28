# E70-T03 · Author extended histories without reader access

## Record

```record
trace = "ticket-walk/0"
subject = "task:histories"
context = "epic-70"
goal = "Owner request of 2026-12-28. Author extended histories without reader access."
commit = "6cebe307023325d052c7d9a1ed671a6a992412b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-03"
says = "Create two independent synthetic chat sessions with rare targets, distractors, corrections, missing scope, indirect wording and required silence. Check chronology, key separation and exact source offsets."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/03-histories.md", sha256 = "42b5eed40a76a210bc3d79664d398ba1788cc87afbc59f71abd5f7bdeb758dea" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/long_panel.py", sha256 = "78ce63871d3e919b36120a07e2fa35c07f03779826e51bda8106383fea021dd3" },
  { path = "spikes/blind-recall/test_long_panel.py", sha256 = "9e6e8b27ce281b549b084e614047e7155d8ac9f49007471b0e7ecfc9247572ab" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_long_panel.py' -v", by = "local" }
]
captured = [
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_correction_cites_a_fresh_statement_without_the_obsolete_literal", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_each_session_has_four_very_old_single_mentions", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_each_session_has_many_unrelated_reports_and_closed_narration", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_earlier_questions_are_canonical_and_indirect_wording_is_terminal", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_matched_ambiguity_probes_change_only_after_an_explicit_binding", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_old_objections_change_the_expected_result_on_the_same_question", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.AuthoredControls.test_required_silence_has_scoped_alternatives_and_no_future_forbidden_values", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.Interchange.test_each_session_has_its_authored_denominators", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.Interchange.test_every_keyed_span_matches_a_prior_statement_in_character_offsets", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.Interchange.test_key_validation_refuses_future_sources_probe_sources_and_wrong_spans", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.Interchange.test_repeated_calls_keep_keys_separate_from_mutable_prompts", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_long_panel.Interchange.test_sessions_have_the_frozen_prompt_and_key_shapes", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/03-histories.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-70-03. Create two independent synthetic chat sessions with rare targets, distractors, corrections, missing scope, indirect wording and required silence. Check chronology, key separation and exact source offsets.

## Verification

```sh
hence query explain ready-histories development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_long_panel.py' -v
```

## Result

[CI 52169006109](https://github.com/Berigny/pneuma/actions/runs/52169006109) passed at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The vectors report confirms the 12 named tests cited above. See [the finding](../findings/03-histories.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
