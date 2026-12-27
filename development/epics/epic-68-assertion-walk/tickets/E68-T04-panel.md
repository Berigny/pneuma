# E68-T04 · Author an independent interpretation panel

## Record

```record
trace = "ticket-walk/0"
subject = "task:panel"
context = "epic-68"
goal = "Owner request of 2026-12-27. Author an independent interpretation panel."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-04"
says = "Prepare new positive, negative, correction, rare and nested wording controls with source IDs and expected spans isolated from inputs. Include distracting siblings and objections outside retrieval. Validate denominators and citation keys."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/04-panel.md", sha256 = "6fd76c9e51645c8d0c20dea7a1d21131fd67dac6bd1c987e167772e534a48024" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/wording_panel.py", sha256 = "8899a07d3cb7300958252ed4086bacad89c89910faf7a18d0ee065d75acd8c9c" },
  { path = "spikes/blind-recall/test_wording_panel.py", sha256 = "7ae5b05c55a12c0c142145e641e5fe693fef87f303d4403e394095cbbbbac5db" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_wording_panel.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_wording_panel.PanelInterchange.test_calls_are_repeatable_and_mutation_does_not_reach_the_panel", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.PanelInterchange.test_denominators_cover_all_eight_wording_groups", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.PanelInterchange.test_each_answer_selects_its_authored_unicode_span_in_a_returned_turn", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.PanelInterchange.test_key_validation_refuses_missing_candidates_wrong_spans_and_silent_citations", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.PanelInterchange.test_reader_inputs_and_expected_keys_have_only_frozen_fields", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.WordingControls.test_correction_keys_distinguish_a_witnessed_change_and_an_unmatched_old_value", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.WordingControls.test_nested_cases_preserve_sibling_candidates_and_require_the_requested_parent", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.WordingControls.test_novel_paraphrase_and_empty_retrieval_are_represented", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.WordingControls.test_objections_outside_retrieval_stay_in_the_same_history", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.WordingControls.test_rare_values_are_single_early_mentions_with_one_retrieval_miss", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_wording_panel.WordingControls.test_unicode_offsets_count_characters_and_preserve_literal_value", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/04-panel.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-68-04. Prepare new positive, negative, correction, rare and nested wording controls with source IDs and expected spans isolated from inputs. Include distracting siblings and objections outside retrieval. Validate denominators and citation keys.

## Verification

```sh
hence query explain ready-panel development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_wording_panel.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 11 named tests cited above. See [the finding](../findings/04-panel.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
