# E68-T01 · Run constraint and adaptation on nested subjects

## Record

```record
trace = "ticket-walk/0"
subject = "task:passes"
context = "epic-68"
goal = "Owner request of 2026-12-27. Run constraint and adaptation on nested subjects."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-01"
says = "Derive both foundational passes and the conditional transition passes with the existing rule engine and checked pass map. Show how a child gap, doubt or an unmet transition prevents release. Test replay and bounded depth."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/01-passes.md", sha256 = "6b142d95e09590039f6ce697ef094688739fead4ed9206e1f16a074806109b59" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/lens_rules.py", sha256 = "183a362774b535b4752e39017e12b32cfcabaaf8602f432fa6d882eb81240ab6" },
  { path = "spikes/blind-recall/test_lens_rules.py", sha256 = "da657b86dcc1e068990f63fff35dd074dc05e38c8ddd7d55c0e4e3a3d6214a39" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_lens_rules.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_any_missing_child_check_blocks_release", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_checked_doubt_overturns_the_default_instead_of_removing_checked_support", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_complete_path_derives_both_foundational_passes_at_each_level", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_malformed_input_is_rejected_before_running_the_engine", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_missing_ancestor_cannot_be_reconstructed_by_a_complete_descendant", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_one_and_eight_levels_are_supported_and_nine_are_rejected", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_opaque_keys_are_absent_from_a_withheld_trace", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_replay_is_identical_and_changed_evidence_recomputes", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_the_checked_pass_map_refuses_a_read_from_a_later_pass", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_transition_cannot_resolve_opposing_evidence_or_a_missing_parent", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_lens_rules.NestedPasses.test_transition_runs_at_leaf_and_needs_replacement_and_observation_there", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/01-passes.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-68-01. Derive both foundational passes and the conditional transition passes with the existing rule engine and checked pass map. Show how a child gap, doubt or an unmet transition prevents release. Test replay and bounded depth.

## Verification

```sh
hence query explain ready-passes development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_lens_rules.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 11 named tests cited above. See [the finding](../findings/01-passes.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
