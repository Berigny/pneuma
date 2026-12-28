# E68-T06 · Check objections with incomplete scope

## Record

```record
trace = "ticket-walk/0"
subject = "task:scope"
context = "epic-68"
goal = "Independent review of E68-T05. Check objections with incomplete scope."
commit = "cd4aefa5b05477de007a3932a948e95098154db1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-06"
says = "Withhold when missing qualifiers leave an objection plausible. Require unique checked keys for nested references. Retest every qualifier position, contrary evidence outside retrieval and the original panels."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/06-scope.md", sha256 = "5eef0749a9cd9ed1d95ee87bf7180f7911524c108db5f82a5187dd9cfc9387e6" },
  { path = "spikes/blind-recall/walk_trial.py", sha256 = "069746e7d217b6e64ff7a0cf75a9c89c255124e169f52d9b72950d0586429163" },
  { path = "spikes/blind-recall/test_walk_trial.py", sha256 = "a0190b0ef8e2b83fe573318c4fcb46ce577aa07e4ce7980d6cb0bc7cda051e35" },
  { path = "development/tools/test_subject_trials.py", sha256 = "a1667db308ece0554550e37811520ee9271c49792e3de6647b589413cc91114f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v", by = "local" }
]
captured = [
  { run = "52106695326", job = "vectors", test = "test_walk_trial.LinkedSubjects.test_a_display_name_is_not_a_checked_key", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.LinkedSubjects.test_all_critical_links_are_cited_and_every_failure_withholds_the_full_chain", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_a_context_is_not_an_item_and_a_missing_parent_cannot_hide_a_denial", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_an_opaque_gap_never_yields_a_source_or_a_trace", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_doubt_outside_the_shortlist_is_a_checked_objection", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_neither_same_named_child_nor_sibling_replaces_the_source", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_panel_denominators_and_index_parity", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_parent_doubt_stops_a_held_child_without_a_candidate_hint", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.MatchedWalk.test_transition_needs_link_and_fresh_report_and_keeps_its_exact_span", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.ScopeRetest.test_a_key_claimed_by_a_second_role_cannot_authorise_a_join", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.ScopeRetest.test_every_proper_subset_at_seven_levels_can_still_object", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.ScopeRetest.test_review_denial_without_the_middle_qualifier", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_walk_trial.ScopeRetest.test_scope_can_be_incomplete_on_either_side", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" }
]
```

## Summary

**Role** engineer. **Depends on** E68-T05. See the [contract](../epic-68.contract.yaml) and [review](../findings/SYNTHESIS.md).

## Tasks

Review at 8fae4d5 reproduced 14 of 25 supported and all 23 silent on the public panel. Outside it, a denial for Cedar in North missed Cedar in West in North. The three new arms returned the denied colour. Two sibling roles could also share one key, outside the assumed single-use convention. Preserve both counterexamples. Restrict the change to the synthetic experiment. Apply the [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Acceptance criteria

- [x] RULE-68-06. Withhold when missing qualifiers leave an objection plausible. Require unique checked keys for nested references. Retest every qualifier position, contrary evidence outside retrieval and the original panels.

## Verification

```sh
hence query explain ready-scope development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v
```

## Result

[CI 52106695326](https://github.com/Berigny/pneuma/actions/runs/52106695326) passed at [cd4aefa](https://github.com/Berigny/pneuma/commit/cd4aefa5b05477de007a3932a948e95098154db1). The vectors report confirms the 13 named tests cited above. See [the finding](../findings/06-scope.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
