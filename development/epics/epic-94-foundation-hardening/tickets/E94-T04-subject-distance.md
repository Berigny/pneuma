# E94-T04 · Subject overlap and dense paths

## Record

```record
trace = "ticket-walk/0"
subject = "task:subject-distance"
context = "epic-94"
goal = "Compare mode overlap and dense lookup with exact retrieval on unseen subject questions without granting new openings or changing the supported set."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-04"
says = "Compare mode overlap and dense lookup with exact retrieval on unseen subject questions without granting new openings or changing the supported set."
artifacts = [
  { path = "development/epics/epic-94-foundation-hardening/findings/29-application-measures.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/33-terminal-punctuation.csv" },
  { path = "spikes/local-http-api/README.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/30-branch-transfer.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/31-dialogue-transfer.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/32-transfer-results.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/26-relations.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/27-clarification.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/28-relationship-results.csv" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/verified_use/replay_parity.rs" },
  { path = "spikes/blind-recall/relationship_reader.py" },
  { path = "spikes/blind-recall/test_relationship_reader.py" },
  { path = "spikes/local-http-api/src/verified_use/application_scale.rs" },
  { path = "development/epics/epic-94-foundation-hardening/findings/25-application-and-clarification.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/20-components.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/21-measurements.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/22-independent-parts.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/23-part-results.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/24-lookup.csv" },
  { path = "crates/pneuma-recall/Cargo.toml" },
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "spikes/local-http-api/Cargo.toml" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/blocks/lookup.rs" },
  { path = "spikes/blind-recall/part_requests.py" },
  { path = "spikes/blind-recall/test_part_requests.py" },
  { path = "spikes/blind-recall/request_units.py" },
  { path = "development/epics/epic-94-foundation-hardening/findings/19-parts-and-lookup.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/13-deep-histories.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/14-deep-histories.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/15-transfer-histories.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/16-path-results.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/17-path-replay.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/18-traversal.csv" },
  { path = "spikes/blind-recall/test_changing_cuts.py" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/blocks.rs" },
  { path = "spikes/blind-recall/property_requests.py" },
  { path = "spikes/blind-recall/test_property_requests.py" },
  { path = "spikes/blind-recall/test_task_paths.py" },
  { path = "spikes/blind-recall/task_paths.py" },
  { path = "development/epics/epic-94-foundation-hardening/findings/12-task-subject-evidence.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/06-subject-paraphrases.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/07-subject-histories.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/09-fresh-histories.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/10-navigation.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/11-interpretations.csv" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison/automatic.rs" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/frames.rs" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/schedule.rs" },
  { path = "spikes/blind-recall/recursive_reader.py" },
  { path = "spikes/blind-recall/test_recursive_reader.py" },
  { path = "spikes/blind-recall/role_reader.py" },
  { path = "spikes/blind-recall/test_role_reader.py" },
  { path = "spikes/blind-recall/test_competing_paths.py" },
  { path = "spikes/blind-recall/test_shell_order.py" },
  { path = "development/epics/epic-94-foundation-hardening/findings/08-recursive-reader.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/03-subject-questions.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/05-subject-results.csv" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/cubical.rs" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison.rs" },
  { path = "spikes/local-http-api/src/foundation/subject_distance/comparison/wording.rs" },
  { path = "development/epics/epic-94-foundation-hardening/findings/04-cubical-trial.md" },
  { path = "crates/pneuma-depth/src/lib.rs" },
  { path = "crates/pneuma-lattice/src/routes.rs" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "spikes/local-http-api/node/src/subjectFocus.js" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" },
  { path = "spikes/local-http-api/src/foundation/subject_distance.rs" },
  { path = "spikes/local-http-api/src/foundation/probes.rs" },
  { path = "spikes/local-http-api/foundation_panel.py" },
  { path = "spikes/local-http-api/node/test/subjectHoldouts.test.js" },
  { path = "development/epics/epic-94-foundation-hardening/findings/holdouts.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/01-integration.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/INDEPENDENT.md" }
]
checks = [{ command = "cargo test --locked --release --offline --features trial-lookup --manifest-path spikes/local-http-api/Cargo.toml --lib verified_use::application_scale::durable_application_read -- --exact --ignored --nocapture", by = "local" },
          { command = "cargo build --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-lookup", by = "local" },
          { command = "node spikes/local-http-api/node/run-tests.mjs --test-concurrency=2", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p 'test_*.py'", by = "local" },
          { command = "cargo test --locked --release --offline --features trial-lookup --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
          { command = "cargo test --locked --release --offline --features trial-lookup --manifest-path spikes/local-http-api/Cargo.toml --lib verified_use::application_scale::durable_application_read_probe -- --exact --ignored --nocapture", by = "local" },
          { command = "python -I -B spikes/blind-recall/test_relationship_reader.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_relationship_reader.py", by = "local" },
          { command = "python -I -B spikes/blind-recall/test_part_requests.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_part_requests.py", by = "local" },
          { command = "cargo test --release --locked --offline -p pneuma-recall", by = "local" },
          { command = "cargo test --offline --release --locked -p pneuma-recall --features trial-read-rows", by = "local" },
          { command = "cargo check --manifest-path spikes/local-http-api/Cargo.toml --release --locked --offline --lib --features trial-read", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib comparison::automatic::blocks::lookup -- --include-ignored --nocapture --test-threads=1", by = "local" },
          { command = "python -I -B spikes/blind-recall/test_task_paths.py", by = "local" },
          { command = "python -I -B spikes/blind-recall/test_changing_cuts.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_task_paths.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_property_requests.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_changing_cuts.py", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib comparison::automatic -- --nocapture --test-threads=1", by = "local" },
          { command = "cargo test --locked --release --offline --features trial-read --manifest-path spikes/local-http-api/Cargo.toml", by = "local" },
          { command = "python -I -B spikes/blind-recall/test_recursive_reader.py", by = "local" },
          { command = "python -I -B spikes/blind-recall/test_role_reader.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_lens_rules.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_recursive_reader.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_role_reader.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_competing_paths.py", by = "local" },
          { command = "python -I -B -m unittest discover -s spikes/blind-recall -p test_shell_order.py", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib subject_distance -- --nocapture --test-threads=1", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib subject_distance -- --nocapture", by = "local" },
          { command = "node --test spikes/local-http-api/node/test/subjectHoldouts.test.js", by = "local" },
          { command = "python -I -B spikes/local-http-api/foundation_panel.py ORIGINAL_DIRECTORY", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Retrieval. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). T01.

## Tasks

Use E93-T02 and T03 as controls. Enumerate all valid paths, invalid slots, route exceptions and closed ancestors. Compare the original rare questions separately from independent paraphrases, negations and confusing roles. Record first supported hit, top six, answer, silence and citation equivalence. Reject changes to admissibility, authority or historical identity.

### Cubical follow-up

The owner requested a full distance comparison before other work resumes. Use the [fixed comparison](../findings/04-cubical-trial.md) to test all category positions, within-category refinements, multiple checked placements, direct counterexamples and independent questions. Keep the first trial and all current opening rules.

### Recursive interpretation

Run the [automatic subject comparison](../findings/08-recursive-reader.md) before any change to retrieval defaults. Separate a descriptive subject path from transition evidence. Evaluate complementary sources and competing readings with and without checked parents. Record the original comparisons, new failures and scope limits.

### Separate task and evidence paths

Run the [deeper comparison](../findings/12-task-subject-evidence.md) on new independently authored histories. Preserve rival interpretations, check each relationship and compare block bounds against full scoring.

### Parts, compatible quantities and initial lookup

Use the [comparison protocol](../findings/19-parts-and-lookup.md) to test property and component associations on fresh phrasing. Check exact lookup and ordered results against the existing projection at the same cut.

### Application read and clarification

Follow the [comparison protocol](../findings/25-application-and-clarification.md). Keep the reader optional, compare the original responses and separate first-turn accuracy from resolution after clarification.

## Acceptance criteria

- [ ] RULE-94-04. Compare mode overlap and dense lookup with exact retrieval on unseen subject questions without granting new openings or changing the supported set.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

The local tie cases gained one cited hit and lost one. The independent chains stayed equal. The original 200 questions had no attested subject and retained the same top six. Keep the current order and the dependency on T01. See the [local measurements and outstanding checks](../findings/01-integration.md). Awaiting independently confirmed CI evidence.

### Full cubical follow-up

On 26 independent answerable questions the nearest cubical distance with supplied task focus raised complete top-six coverage from 71.93 to 90.77 percent under equal terms. Four questions regressed. In the pooled wording comparison, exact coverage across possible record orders rose from 83.58 to 89.23 percent, driven by four questions. An automatic focus from the leading terms did not replicate the gain. See the [independent panel and counterexamples](../findings/04-cubical-trial.md). Retain existing openings and ordering pending stronger evidence. These are local checks only.

### Recursive identification and traversal

[Local follow-up](../findings/08-recursive-reader.md) at frozen readers `56a93da` and `07fb892`. Separating request cues from context raised complete top-six coverage from the leading-hit 82.51 percent to 100 percent on the original wording, with 75 percent under distraction. Exact inferred focus matched only two of the original 32 tasks. On fresh project histories the second checked reader selected 9 of 20 complete sets with one wrong set and one unsafe selection. A subsequent diagnostic corrected the observed errors on replay. Bounds tied to the primary score preserved ordering on all tested permutations. The cubic grouping did more work than the simple cutoff. Keep current defaults. Independent replication on new histories and confirmed CI evidence remain outstanding.

### Deeper histories and early bounds

In the [independent task and source trial](../findings/12-task-subject-evidence.md), the checked reader found 21/36 complete sets and made one incorrect selection on the first six projects. It withheld all 24 unsupported requests. The property revision transferred to three new projects with 13/18 complete sets and one unsafe selection. After inspection the measurement guard held all 36 unsupported requests across the nine projects and returned 41/54 complete sets. Plain and recursive checks agreed. Replaying 32,768 older rows preserved each decision. Both early bounds retained the full ordered top six in all 25,344 comparisons. Adding cubical distance to the bound saved some scoring and did not improve observed median ranking time. Retain the experiment without changing authority or production behaviour. T01 and independently confirmed CI evidence remain outstanding.

### Component and quantity follow-up

The [local comparison](../findings/19-parts-and-lookup.md) found 25/42 complete sets on six new projects and one unsafe selection. The later revision found 9/21 on three more unseen projects and made one wrong paired selection. The previous reader found 11/21 there. Keep the later 49/63 replay separate. On the broad synthetic 50,000-record panel the checked visitor reduced median warm lookup through ranking from about 35 ms to 2.5 ms in two runs. Single hits showed little improvement. All tested hit counts, proposed focus and ordered results agreed. No default changed. Application replay, independent CI and T01 remain outstanding.

### Checked application lookup and clarification

The [measurement report](../findings/25-application-and-clarification.md) preserves the two frozen readers, post-inspection changes and stage timings. All 812 paired responses matched. At 50,001 records the experimental visitor reduced broad warm search p95 from 55.971 to 39.032 ms. Selective p95 rose from 0.963 to 1.128 ms. Cold launch showed no benefit. Keep the switch off by default.

On the second independent panel the revised synthetic reader selected 14 of 20 direct sets and resolved eight of 16 ambiguous requests through clarification. It selected no incorrect sources. A later punctuation repair recovered three more direct sets on replay. Earlier panels lost five direct successes against the paired control. The first panel's parent substitution remains recorded. The application does not automatically interpret subject choices from this experiment. T01, independently verified CI and review remain outstanding.
