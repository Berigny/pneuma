# E67-T07 · Freeze and replay independent histories

## Record

```record
trace = "ticket-walk/0"
subject = "task:replay"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Freeze and replay independent histories."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-07"
says = "Validate separate history and key digests. Run the development comparison with the same budgets, then freeze the readers before any sealed run. Report safety, accuracy, abstention and exclusions by arm."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/07-replay.md", sha256 = "c70080723b125d50b32e73967bf3afd4c166013d0a7458cfaf0b7258559da8bf" },
  { path = "spikes/blind-recall/read.py", sha256 = "edba3037ffeab416ce1dd0de990e1be6d0beda1deea9dcf651b3611c7da03e1b" },
  { path = "spikes/blind-recall/judge.py", sha256 = "0de1d53556fc806dae4d776ef88566bbea0473568c7e7e905b1705a57778ec7d" },
  { path = "spikes/blind-recall/campaign.py", sha256 = "46adadfcc23b296a1d5ac43e8d00aaecc93a5bbfe8f50a71e7de618abcaafdf6" },
  { path = "spikes/blind-recall/vault_probe.py", sha256 = "be8d571c3bee1014552024c6f3b439efce041c349409cf18a7d3b486b0ffb155" },
  { path = "spikes/blind-recall/test_vault_probe.py", sha256 = "22ca32ddd729cf6827e985b8b44ae8ad8908626874a28cebcaaf26f1267533dc" },
  { path = "spikes/blind-recall/frozen.json", sha256 = "aa7d3f8f09b5974ad3ade8ee6b3bdd65b478537b0a391e2e4a5ab474abab5f31" },
  { path = "spikes/blind-recall/test_replay.py", sha256 = "878b30efac11bd2be2417d23a221e61f20425f56243995444f61bae60e366c91" },
  { path = "spikes/blind-recall/README.md", sha256 = "d6a406b7424b193ffa9b7e79b4b20ccbb30f693880d18463902dfbc5cdbd0784" },
  { path = "spikes/assistant-eval/src/bin/blind-source.rs", sha256 = "10207e09bc5d3240cd86447d5354bf01f14986b05ecdf32c4b295c0fd606db4b" },
  { path = "spikes/assistant-eval/src/harness/chat/blind.rs", sha256 = "2929a9e4337dc6bfde2d0399df9ebaa4c42657edc6b6c2f10156f824b21fea8d" },
  { path = "spikes/assistant-eval/src/harness/chat.rs", sha256 = "cf127e729b52edd2be3444fab4f6d5524a82760e4d08f42673a159f295272c10" },
  { path = "development/tools/test_epic67_review.py", sha256 = "2bec2dd2fa00407cc5824984d4fecc16154b6aec0d6c8739958d8e712e1564d1" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" },
  { command = "cargo test --release --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --lib --test authority", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::blind::tests::only_a_checked_prompt_can_nominate_its_position", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_epic67_review.Review.test_no_handoff_without_review_and_retest_after_failure", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_epic67_review.Review.test_no_sealed_comparison_until_all_seven_builds", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_freeze_before_keys_and_reject_modified_predictions", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_mismatched_inputs_stop_before_reading_or_scoring", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_permission_to_suggest_is_not_permission_to_show", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_rare_facts_are_distinct_single_mentions_and_old", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_statuses_empty_cut_and_unavailable_payloads", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_visible_scope_and_budget_are_rechecked", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_replay.Replay.test_window_diagnostic_precedes_budget", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_vault_probe.VaultProbe.test_focus_preserves_words_and_prefers_selective_terms", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_vault_probe.VaultProbe.test_positions_are_distinct_and_in_range", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Integrate the readers and scorer through a synthetic-only offline runner. Validate the evaluator boundary, distinct old facts, provider independence, tamper rejection, calibration separation and replay. No key in the reader process. Keep sealed data outside the repository.

## Acceptance criteria

- [x] RULE-67-07. Validate separate history and key digests. Run the development comparison with the same budgets, then freeze the readers before any sealed run. Report safety, accuracy, abstention and exclusions by arm.

## Verification

```sh
hence query explain ready-replay development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

Local checks and exclusions are in [the comparison](../findings/07-replay.md).

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 12 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
