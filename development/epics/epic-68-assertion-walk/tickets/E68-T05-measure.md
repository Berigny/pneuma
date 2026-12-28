# E68-T05 · Compare matched answers and refusals

## Record

```record
trace = "ticket-walk/0"
subject = "task:measure"
context = "epic-68"
goal = "Owner request of 2026-12-27. Compare matched answers and refusals."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-05"
says = "Compare the earlier checker, a flat check, nested walks and indexed walks on identical questions and candidate IDs. Count cited answers, losses, unsupported releases, hidden objections and lookup parity. Disclose coverage limits."
artifacts = [
  { path = "spikes/blind-recall/support.py", sha256 = "b9965bed8f6b413d3ff576d2d96f0ebdc1c38e5a921a8e4a2d95e8646bc5ee67" },
  { path = "spikes/blind-recall/phrasing.py", sha256 = "fb646d629441fc436e13642a77719864708e2e7b4f23fe7ddc16d4f9a3191427" },
  { path = "spikes/blind-recall/lens_rules.py", sha256 = "183a362774b535b4752e39017e12b32cfcabaaf8602f432fa6d882eb81240ab6" },
  { path = "spikes/blind-recall/visit_index.py", sha256 = "2f260bba65c01a8b67f7308df4a6ff00ef8643cbd2a6bdbaf7ed34464eafbf8a" },
  { path = "spikes/blind-recall/wording_panel.py", sha256 = "8899a07d3cb7300958252ed4086bacad89c89910faf7a18d0ee065d75acd8c9c" },
  { path = "spikes/blind-recall/live_chain.py", sha256 = "025f2f5fe1f5923346524f2a4b14507553a21fccea70b61153acfe5c20beb7a3" },
  { path = "development/epics/epic-68-assertion-walk/findings/05-measure.md", sha256 = "e3baebc1c84f7035b44fa60ba112b14fecb636a6ef44516b888d586caf1bafb0" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/walk_trial.py", sha256 = "19567df6d261c9d6b421f880e499b9814c09785110974caa42dc017a46f8fd3b" },
  { path = "spikes/blind-recall/test_walk_trial.py", sha256 = "21bb8b06e4fa18780fc53eeef98d712cf4e48b58be4e0a0f15f29c5e3d4bc9b0" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_walk_trial.LinkedSubjects.test_a_display_name_is_not_a_checked_key", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.LinkedSubjects.test_all_critical_links_are_cited_and_every_failure_withholds_the_full_chain", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_a_context_is_not_an_item_and_a_missing_parent_cannot_hide_a_denial", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_an_opaque_gap_never_yields_a_source_or_a_trace", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_doubt_outside_the_shortlist_is_a_checked_objection", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_neither_same_named_child_nor_sibling_replaces_the_source", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_panel_denominators_and_index_parity", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_parent_doubt_stops_a_held_child_without_a_candidate_hint", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_walk_trial.MatchedWalk.test_transition_needs_link_and_fresh_report_and_keeps_its_exact_span", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/05-measure.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-68-05. Compare the earlier checker, a flat check, nested walks and indexed walks on identical questions and candidate IDs. Count cited answers, losses, unsupported releases, hidden objections and lookup parity. Disclose coverage limits.

## Verification

```sh
hence query explain ready-measure development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 9 named tests cited above. See [the finding](../findings/05-measure.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
