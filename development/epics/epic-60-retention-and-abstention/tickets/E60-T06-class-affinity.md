# E60-T06 · Compare class walks and cross-domain affinities

## Record

```record
trace = "ticket-walk/0"
subject = "task:class-affinity"
context = "epic-60"
goal = "Owner request. Test whether structural classes and revisable affinities improve retrieval without widening the grounds for answering."
commit = "821d0fdd097cea524d1d033eaddc5b00b5d9a65d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-06"
says = "Compare the recent window, ordinary recall, four fact axes, a class walk, their combination and two cross-domain expansions on identical synthetic histories. Exercise both frames and every centre pass. Measure rare retrieval, silence, false associations, changed links and cost. No class or affinity can establish an answer."
artifacts = [
  { path = "spikes/assistant-eval/tests/affinity.rs", sha256 = "b1cdcf369b6907c1ce314049c66ad6205c4f1dabc5a6de92b105115a9036ef52" },
  { path = "spikes/assistant-eval/tests/affinity/walk.rs", sha256 = "5cdc5fbf51e54ecffea2305c66a561510f291dbd115465bf35cd492e151fd597" },
  { path = "spikes/assistant-eval/tests/affinity/sources.rs", sha256 = "8a6dc90c351573687608ac065044e18c942910ad832a06278fcee693941cd704" },
  { path = "spikes/assistant-eval/tests/affinity/cases.rs", sha256 = "1c9f26a9a389d0a77828c8e89bf9bc9a686a15dea5bbdc33d3ee888bf1f3ec1e" },
  { path = ".github/workflows/ci.yml", sha256 = "655901c5d7a333b7376cb26145ca61cddba9549d637de1a689492db83aea45e7" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/06-class-affinity.md", sha256 = "7c6d2711b942400d6b183b0347f2ac24f2d62dd0b0436ff482b3b95a74649ccc" }
]
captured = [
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::cases::every_task_key_matches_the_unique_live_assignment_at_the_cut", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::class_and_affinity_comparisons_hold_at_both_budgets", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::new_people_test_the_reservation_without_changing_the_routes", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::a_reservation_changes_order_only_and_can_cost_a_recent_hit", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::only_checked_assignments_can_answer_and_a_tie_outside_the_budget_counts", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::revising_an_affinity_preserves_the_prior_cut_and_needs_fresh_independent_visits", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::sources::a_replacement_then_a_same_day_conflict_change_the_checked_cut_only", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::sources::axes_use_exact_subject_predicate_and_recent_order_without_task_hints", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::sources::other_projects_taint_withdrawal_and_erasure_cannot_supply_or_replace_a_fact", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::walk::an_overturned_link_leaves_a_checked_local_alternative_available", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::walk::selective_walk_keeps_live_alternatives_through_narrowing_and_widening", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::walk::walk_derives_each_constraint_and_adaptation_at_both_frames", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-assistant-eval::affinity::one_inquiry_keeps_eight_roles_across_a_revision_and_an_equal_name", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity -- --nocapture", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T03](E60-T03-corroboration.md), [E60-T05](E60-T05-walk-axis.md). Use E59-T04's checked axes and [the subject walk](../../../../docs/contracts/subject-walk.md). See the [trial decision](../../../../docs/decisions.md#class-affinities-in-the-synthetic-reader).

## Tasks

1. Use synthetic classes across domains and separate the foundational and conditional transformative frames. Test narrowing, widening, ties, weak analogies, changing and unavailable support. Explain each constraint and adaptation pass. Check selective search against complete inspection.
2. Keep answers and future data out of routing. Separate checked facts from navigation and use a common final evidence check. Distinguish finding an item, displaying it under budget and answering. Compare both directions of change with the window.
3. Compare prior mappings with links inferred from earlier observations. Measure old single mentions, wrong associations, false responses, blocked disclosures and scaling. Report what is scripted and which work costs include preparation. Leave the full longitudinal run with E60-T04.

## Acceptance criteria

- [x] RULE-60-06. Compare the recent window, ordinary recall, four fact axes, a class walk, their combination and two cross-domain expansions on identical synthetic histories. Exercise both frames and every centre pass. Measure rare retrieval, silence, false associations, changed links and cost. No class or affinity can establish an answer.

## Verification

```sh
hence query explain ready-class-affinity development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity
```

## Result

The [synthetic comparison](../findings/06-class-affinity.md) measures ordered retrieval at two budgets, each with a common answer check. On the 243-statement scripts the inferred links gave 19 of 24 answers at 1,024 tokens against seven for the window. This depends on scripted roles and checked task context. Reopen on a changed denominator, a lost source, stale support, a hidden cost or an answer justified by a route alone. The comparison changes no product policy.

[CI run 51743937882](https://github.com/Berigny/pneuma/actions/runs/51743937882) passed on main at 13d1a55. The vectors report verified all thirteen cases, including eight roles on one subject across two cuts, selective and exhaustive agreement, both budgets, the partner swap and a counterexample to reserving space. Clock measurements stay local.

[CI run 51749899820](https://github.com/Berigny/pneuma/actions/runs/51749899820) passed at 821d0fd after the workflow added E60-T07. All thirteen named cases passed again with unchanged reader code and findings. This refreshes the workflow pin.
