# E67-T01 · Compare the recent window with searchable session notes

## Record

```record
trace = "ticket-walk/0"
subject = "task:baselines"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Compare the recent window with searchable session notes."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-01"
says = "Give the window and Markdown BM25 the same live history, edit rights and return cap. Test deterministic ranking, empty and Unicode text, chronological overlap, forgotten turns and actual token costs."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/01-baselines.md", sha256 = "e9d787351ef74bb0d29a679c049df087b1fd860fd2c1ed160c50d254663073e4" },
  { path = "spikes/blind-recall/baselines.py", sha256 = "69f0db3f036442cf64fb26cc02a78c18a4df86e5d67aac26f23f5819f4e61ca2" },
  { path = "spikes/blind-recall/test_baselines.py", sha256 = "77396a4d79d3a7a1fb30cb39a208598bc1cd09fda1e39041b9eac8368134e462" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_ambiguous_and_invalid_turns_supply_nothing", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_bm25_frequency_length_idf_and_ties", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_empty_queries_and_empty_turns", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_forgetting_and_edits_apply_to_both_readers", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_historic_estimate_uses_per_turn_utf8_bytes_and_no_ids", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_long_history_uses_one_actual_cap_and_reports_top_twenty_separately", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_markdown_keeps_chronological_literal_turns", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_short_history_costs_and_evidence_overlap", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_unicode_costs_and_normalized_lexical_matches", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_baselines.BaselineTests.test_window_is_a_suffix_and_packing_can_skip", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Build baselines.py in spikes/blind-recall and test_baselines.py. Use a true trailing window and a session file representation. Report top twenty candidates separately from the returned pack. Keep the historic 1,024 estimated-token calculation as a separate comparison.

## Acceptance criteria

- [x] RULE-67-01. Give the window and Markdown BM25 the same live history, edit rights and return cap. Test deterministic ranking, empty and Unicode text, chronological overlap, forgotten turns and actual token costs.

## Verification

```sh
hence query explain ready-baselines development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

Local results on the authored long and short fixtures are in [Finding 01](../findings/01-baselines.md), including the common token caps, the first twenty candidates and the separate historical estimate.

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 10 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
