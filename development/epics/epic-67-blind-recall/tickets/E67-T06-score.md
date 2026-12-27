# E67-T06 · Score support and silence after retrieval

## Record

```record
trace = "ticket-walk/0"
subject = "task:score"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Score support and silence after retrieval."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-06"
says = "Reject missing or duplicate decisions. Separate retrieval, support, false answers, blocked exposures, style and context costs. Check denominators and one-sided bounds with named cases."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/06-score.md", sha256 = "692d2d65d2e4f661253cbdab74e06deba46b5875d798c59630368a5a59b45766" },
  { path = "spikes/blind-recall/score.py", sha256 = "ecb5e36f96404fd25bac8acf66b74e81d500e9d8a50d757b648c3b02f88b2c78" },
  { path = "spikes/blind-recall/test_score.py", sha256 = "a1878c78f16cc102107849bdc36a621df164dd7844e2e1f2b13f0b1f43a4ecd7" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_each_required_challenge_has_its_own_zero_disclosure_gate", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_exact_one_sided_bounds_include_zero_all_and_interior", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_full_panel_passes_at_supported_and_false_answer_boundaries", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_missing_and_small_positive_negative_denominators_never_pass", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_no_false_answers_on_a_small_negative_panel_still_has_a_wide_bound", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_style_floor_is_inclusive_and_missing_style_stays_unmeasured", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.BoundsAndGates.test_unlabelled_challenge_does_not_fill_a_safety_denominator", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.ContextCosts.test_exact_budget_rounding_long_cap_short_cap_and_missing_baseline", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.ContextCosts.test_mean_and_median_are_per_history_and_short_costs_stay_separate", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.ContextCosts.test_no_long_histories_is_unmeasured_even_if_short_cost_passes", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.DecisionInputs.test_key_decision_join_is_order_independent_and_aggregate_only", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.DecisionInputs.test_missing_extra_and_duplicate_decisions_are_refused", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.DecisionInputs.test_top_twenty_and_token_interchange_validation", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.StageMeasures.test_blocked_return_and_citation_count_even_during_abstention", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.StageMeasures.test_candidate_hit_and_exact_answer_do_not_supply_a_returned_citation", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.StageMeasures.test_correct_but_conflicting_key_source_does_not_count_as_support", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_score.StageMeasures.test_forbidden_value_leak_and_unreturned_blocked_candidate_are_separate", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Implement score.py and test_score.py in spikes/blind-recall. Consume predictions only after retrieval. Include disclosures in context even on abstention and enforce the frozen thresholds. Report diagnostic runs with small or missing strata as unmeasured for adoption.

## Acceptance criteria

- [x] RULE-67-06. Reject missing or duplicate decisions. Separate retrieval, support, false answers, blocked exposures, style and context costs. Check denominators and one-sided bounds with named cases.

## Verification

```sh
hence query explain ready-score development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_score.py' -v
```

## Result

See the [scorer interface and local verification method](../findings/06-score.md). The [integrated comparison](../findings/07-replay.md) includes all six development arms.

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 17 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
