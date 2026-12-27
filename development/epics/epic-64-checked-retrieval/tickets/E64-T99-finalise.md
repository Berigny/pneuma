# E64-T99 · Review the four retrieval comparisons

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Review the four retrieval comparisons."
commit = "da2c75ef87e18be288406712bc2a593f03a44f1f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-99"
says = "Confirm the four pins, challenge the comparisons and give E15, E16 and E47 the measured trade-offs and remaining uncertainties."
artifacts = [
  { path = "spikes/assistant-eval/reuse_report.py", sha256 = "81c24bf8083a81b7e983ab60dd5a27ec7ac81d37d27bdc60d87feb035bfd2787" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T04-correction-scope.md", sha256 = "b65073d02b4ec071a34830d23bab7e5f12c2dec65604e95581caf1c314cdd367" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T03-rare-retention.md", sha256 = "f42902cbc7bc39961a0e2cb293706240854246d7ef5c6618ccd86f485a119949" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T02-same-name.md", sha256 = "a03e81e8319935dc8ec3e5a4dcabcce1b5ed4c99fd4f7a265ee845d4b74c8a12" },
  { path = "development/epics/epic-64-checked-retrieval/tickets/E64-T01-selective-layouts.md", sha256 = "f22120d208513a486701d2041f3cccba0b81e61f05afb9e86a75d010dba0cc2c" },
  { path = "development/tools/test_epic64_review.py", sha256 = "8c86f575ea3496380f671c09d3135dbd0bc3315894988c21fb1a4b08695488df" },
  { path = "development/epics/epic-64-checked-retrieval/findings/SYNTHESIS.md", sha256 = "c61f44f84ae82b731f9041d62e7da30019a37bfb170504cd8986dd96692e7f8e" },
  { path = "development/epics/epic-64-checked-retrieval/claim-register.yaml", sha256 = "aa8b297df4a37fbd5175e0c902be719b208031d8c33fa0cbd1b59db94f8c27fd" },
  { path = "development/epics/epic-64-checked-retrieval/epic-64.contract.yaml", sha256 = "6524756ddcb7be89c98f3fe412d087cce47d59e58efa9e23e44a8185fd3a97b6" },
  { path = "development/epics/epic-64-checked-retrieval/findings/99-finalise.md", sha256 = "10a370f3adc1fdc555afd0bb7b8a6d5c3048dff5eb02dd0d16b9173c92a7dbd2" }
]
captured = [
  { run = "52025994969", job = "vectors", test = "test_epic64_review.Review.test_all_four_retrieval_trials_and_each_review_fact_are_required", report = "b04ac8c8d00117c2456742235bb7f992ec1708abfa97c63349c5f25aa70d2165" },
  { run = "52025994969", job = "vectors", test = "test_epic64_review.Review.test_a_failed_retrieval_comparison_blocks_handoff_until_retested_and_reviewed", report = "b04ac8c8d00117c2456742235bb7f992ec1708abfa97c63349c5f25aa70d2165" },
  { run = "52025994969", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::two_keys::two_key_order_matches_scan_in_checked_and_repeated_panels", report = "b04ac8c8d00117c2456742235bb7f992ec1708abfa97c63349c5f25aa70d2165" },
  { run = "52025994969", job = "vectors", test = "pneuma-assistant-eval::same_name::erasure_cannot_rebind_a_namesakes_surviving_notes", report = "b04ac8c8d00117c2456742235bb7f992ec1708abfa97c63349c5f25aa70d2165" },
  { run = "52025994969", job = "vectors", test = "pneuma-assistant-eval::rare_retention::a_gap_after_an_old_report_blocks_revival_but_costs_unrelated_answers", report = "b04ac8c8d00117c2456742235bb7f992ec1708abfa97c63349c5f25aa70d2165" },
  { run = "52025994969", job = "vectors", test = "pneuma-assistant-eval::correction_scope::erased_identity_leaves_a_stale_cross_session_counterexample", report = "b04ac8c8d00117c2456742235bb7f992ec1708abfa97c63349c5f25aa70d2165" }
]
checks = [
  { command = "python3 -I spikes/assistant-eval/reuse_report.py target/phase62 target/weighted64.txt", by = "local" },
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic64_review.py -v", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E64-T01](E64-T01-selective-layouts.md), [E64-T02](E64-T02-same-name.md), [E64-T03](E64-T03-rare-retention.md), [E64-T04](E64-T04-correction-scope.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Check all claims, dependencies, measured denominators and adverse cases. Exercise the overturn and retest paths independently. Record the decision on the four-axis proposal without promoting a spike into the shipped path.

## Acceptance criteria

- [x] RULE-64-99. Confirm the four pins, challenge the comparisons and give E15, E16 and E47 the measured trade-offs and remaining uncertainties.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
```

## Result

The [review](../findings/99-finalise.md) covers the four pinned comparisons, the observed distribution of reads per unchanged head in the original histories, two corrected defects and the remaining risks after erasure. Keep all readers experimental.

[CI run 52025994969](https://github.com/Berigny/pneuma/actions/runs/52025994969) passed on main at da2c75e. The review cases exercise all four prerequisites, overturn and recovery after retest. The cited experiments cover parity, invalidated identity, lost continuity and the stale recapture. Independent review reproduced the reuse counts and checked the weighted results. No runtime change follows.
