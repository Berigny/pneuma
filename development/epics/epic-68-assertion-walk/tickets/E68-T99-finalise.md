# E68-T99 · Review assertion evidence and index parity

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-68"
goal = "Owner request of 2026-12-27. Review assertion evidence and index parity."
commit = "cd4aefa5b05477de007a3932a948e95098154db1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-99"
says = "Review the pins, pass derivations, nested cases, failures and paired comparison independently. Require fresh evidence before adoption."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/01-passes.md", sha256 = "6b142d95e09590039f6ce697ef094688739fead4ed9206e1f16a074806109b59" },
  { path = "development/epics/epic-68-assertion-walk/findings/02-interpret.md", sha256 = "af09be9bda28d2cfca791021aee6c8d13caf59bbba7ac3d69dcc946a2779a824" },
  { path = "development/epics/epic-68-assertion-walk/findings/03-directory.md", sha256 = "6309404c5dbd88628cbc5ec6a39d8d1e5c7b83430a82719aa8062edb995454e9" },
  { path = "development/epics/epic-68-assertion-walk/findings/04-panel.md", sha256 = "6fd76c9e51645c8d0c20dea7a1d21131fd67dac6bd1c987e167772e534a48024" },
  { path = "development/epics/epic-68-assertion-walk/findings/05-measure.md", sha256 = "e3baebc1c84f7035b44fa60ba112b14fecb636a6ef44516b888d586caf1bafb0" },
  { path = "development/epics/epic-68-assertion-walk/findings/06-scope.md", sha256 = "5eef0749a9cd9ed1d95ee87bf7180f7911524c108db5f82a5187dd9cfc9387e6" },
  { path = "development/epics/epic-68-assertion-walk/findings/SYNTHESIS.md", sha256 = "87111561a4795d897671b6966b786b0a065062f87339624f7c8b7d4810679f75" },
  { path = "spikes/blind-recall/walk_trial.py", sha256 = "069746e7d217b6e64ff7a0cf75a9c89c255124e169f52d9b72950d0586429163" },
  { path = "spikes/blind-recall/test_walk_trial.py", sha256 = "a0190b0ef8e2b83fe573318c4fcb46ce577aa07e4ce7980d6cb0bc7cda051e35" },
  { path = "spikes/blind-recall/lens_rules.py", sha256 = "183a362774b535b4752e39017e12b32cfcabaaf8602f432fa6d882eb81240ab6" },
  { path = "spikes/blind-recall/visit_index.py", sha256 = "2f260bba65c01a8b67f7308df4a6ff00ef8643cbd2a6bdbaf7ed34464eafbf8a" },
  { path = "spikes/blind-recall/phrasing.py", sha256 = "fb646d629441fc436e13642a77719864708e2e7b4f23fe7ddc16d4f9a3191427" },
  { path = "spikes/blind-recall/wording_panel.py", sha256 = "8899a07d3cb7300958252ed4086bacad89c89910faf7a18d0ee065d75acd8c9c" },
  { path = "spikes/blind-recall/live_chain.py", sha256 = "025f2f5fe1f5923346524f2a4b14507553a21fccea70b61153acfe5c20beb7a3" },
  { path = "spikes/blind-recall/support.py", sha256 = "b9965bed8f6b413d3ff576d2d96f0ebdc1c38e5a921a8e4a2d95e8646bc5ee67" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "development/epics/epic-68-assertion-walk/epic-68.contract.yaml", sha256 = "ad34af185684edac05926eaac24bcb957470c3b1fb62e90f27db3e69216517c2" },
  { path = "development/epics/epic-68-assertion-walk/claim-register.yaml", sha256 = "6e12309f346cfc48e1aecc06f0d5ac9c3e8a998e27ededf38b951443bbf0f90a" },
  { path = "development/tools/test_subject_trials.py", sha256 = "a1667db308ece0554550e37811520ee9271c49792e3de6647b589413cc91114f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_subject_trials.py' -v", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v", by = "local" }
]
captured = [
  { run = "52106695326", job = "vectors", test = "test_subject_trials.SubjectTrials.test_interpretation_needs_all_controls_and_retest_after_invalid_walk", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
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

**Role** reviewer. **Depends on** E68-T01, E68-T02, E68-T03, E68-T04, E68-T05, E68-T06. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Review the individual records at their pinned commits and confirm each named report. Check the comparison against the contract. Reopen on a method defect. A negative measurement is useful evidence.

## Acceptance criteria

- [x] RULE-68-99. Review the pins, pass derivations, nested cases, failures and paired comparison independently. Require fresh evidence before adoption.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_subject_trials.py' -v
```

## Result

[CI 52106695326](https://github.com/Berigny/pneuma/actions/runs/52106695326) passed at [cd4aefa](https://github.com/Berigny/pneuma/commit/cd4aefa5b05477de007a3932a948e95098154db1). The vectors report confirms the named review control and comparison cases. The independent review and local timings are separate from CI.

**Accept the measurement handoff only.** Independent review reproduced the original panel and uncovered an omitted live denial and a duplicate key. The [recheck](../findings/06-scope.md) withheld the denied answer when the middle qualifier was missing. Two roles claiming one key under an identical parent withheld, and an explicitly separate parent retained the answer. The reviewer checked the four new artifact pins, reran 57 local tests and found exact direct and indexed parity across 132 linked resolution steps.

The [wording comparison](../findings/05-measure.md) still gave six of 25 supported answers earlier and fourteen of 25 for each new reader. All 23 negative cases withheld. All five rare and five paraphrased positive questions were missed. The separate linked probes supplied twelve supported and 36 silent outcomes. The new parser and source checks changed together. No accuracy advantage for the index, walk alone or wording alone follows from those results.

The controlled key convention needs an explicit parent. A claim to the same key without a parent still leaves the scoped answer eligible. Do not use this assumption to resolve real identities. Keep the earlier invalidation as history and require a new review before any product change.
