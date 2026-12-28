# E68-T03 · Compare direct visits with a scoped index

## Record

```record
trace = "ticket-walk/0"
subject = "task:directory"
context = "epic-68"
goal = "Owner request of 2026-12-27. Compare direct visits with a scoped index."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-03"
says = "Look up all relevant visits at each depth by direct inspection and by indexed scope, path, pass and position. Retain ancestor and global cautions, preserve order and measure build, space and repeated lookup at 50000 visits."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/03-directory.md", sha256 = "6309404c5dbd88628cbc5ec6a39d8d1e5c7b83430a82719aa8062edb995454e9" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/visit_index.py", sha256 = "2f260bba65c01a8b67f7308df4a6ff00ef8643cbd2a6bdbaf7ed34464eafbf8a" },
  { path = "spikes/blind-recall/test_visit_index.py", sha256 = "04bd85c4fb3b87d0a45b699682494f334cd2408f67609b7f9b8db90da286a8b4" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_visit_index.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_bad_rows_are_refused_even_outside_the_requested_scope", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_directory_uses_one_input_snapshot", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_each_pass_and_mark_is_exact", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_fifty_thousand_visits_match_direct_inspection", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_global_and_ancestor_cautions_at_every_depth", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_ids_deduplicate_only_after_matching_in_input_order", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_invalid_query_is_refused_before_inspecting_rows", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_visit_index.VisitIndexTests.test_labels_are_literal_and_sibling_and_descendant_rows_stay_out", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/03-directory.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-68-03. Look up all relevant visits at each depth by direct inspection and by indexed scope, path, pass and position. Retain ancestor and global cautions, preserve order and measure build, space and repeated lookup at 50000 visits.

## Verification

```sh
hence query explain ready-directory development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_visit_index.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 8 named tests cited above. See [the finding](../findings/03-directory.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
