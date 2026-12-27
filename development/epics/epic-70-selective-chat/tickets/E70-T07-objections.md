# E70-T07 · Recheck objections across fields

## Record

```record
trace = "ticket-walk/0"
subject = "task:objections"
context = "epic-70"
goal = "Independent review of E70-T99 on 2026-12-28 found two missed objections. Recheck objections across fields."
commit = "7654871c6e248ecf8bf4c10a4206646838977fc3"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-07"
says = "Withhold when a different field could contradict a proposed answer. Test the reported indirect denial and correction, omitted qualifiers, alternative wording and citation limits. Repeat both panels and the local chat comparison."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/07-objections.md", sha256 = "6e98748eab842693e57f891bad5422c42ff2eeb9924333821449188704e513ab" },
  { path = "spikes/blind-recall/chat_decision.py", sha256 = "95a2983fdc37955da14b8e798444f7ce9501983d57ec485b784b47401eabefa0" },
  { path = "spikes/blind-recall/test_chat_decision.py", sha256 = "a6ac89101d528be69367fe1a0c4111f934938b6562539533eb3a954ea38ed8eb" },
  { path = "spikes/blind-recall/chat_run.py", sha256 = "b8e6bad6f497c6891467bb40a23a1db0d4d0060fd2c4064b53bf9604aead1fa9" },
  { path = "spikes/blind-recall/test_chat_run.py", sha256 = "322d252ea7b1f7ec174c4584f60ef138d2cd992c83dd2c33b89637078b7b8c84" },
  { path = "spikes/local-http-api/node/selective.mjs", sha256 = "893a308746c1708946639498eb1977f754a88e2dbf3af024027e237eb843d6d3" },
  { path = "development/tools/test_selective_chat.py", sha256 = "ba70dd3dee3b90fec079b7420d2f00c57d7d8dcd2dd06b47905108f71b0c45cb" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat*.py' -v", by = "local" }
]
captured = [
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_activity_requires_independence_including_source_value", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_alias_and_unrecognised_objections_still_prevent_release", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_binding_selects_a_field_and_cannot_supply_the_answer", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_clean_confirmation_does_not_remove_a_live_objection", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_correction_chain_requires_consistent_subject_roles", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_do_not_discard_unfamiliar_denials_or_assume_an_earlier_reading", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_earlier_closed_action_does_not_cancel_a_fresh_unqualified_statement", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_extended_panels_and_work_skipped", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_gaps_and_duplicates_prevent_release", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_original_wording_panel_keeps_its_denominators", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_protect_unscoped_and_compound_values_without_confusing_distinct_paths", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_reviewer_cross_field_challenges_and_partial_scopes", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_shifted_scopes_never_prove_an_objection_unrelated", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_short_citation_list_and_parser_work_on_the_same_cuts", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_shortlist_only_limits_citations", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_decision.Decision.test_unsettled_foreign_correction_cannot_ride_on_a_different_field", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.ExtendedChat.test_real_stage_and_vault_across_all_921_turns", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_fail_on_lost_turn_key_or_invalid_citation", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_literal_and_source_both_count", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_nearest_rank_and_prompt_sizes", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_setup_mentions_are_separate_from_probe_labels", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_silence_is_separate_from_exposure_and_source_cards", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_unknown_mode_rejected_before_starting_bridge", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" }
]
```

## Summary

**Role** engineer. **Depends on** E70-T05 and E70-T06. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml) and [first measurements](../findings/06-chat.md).

## Tasks

Retain the first measurements. Reproduce both independent examples against complete and selective checking. Check possible objections before losing other fields or restricting citations. Record losses and a fresh [replay](../findings/07-objections.md).

## Acceptance criteria

- [x] RULE-70-07. Withhold when a different field could contradict a proposed answer. Test the reported indirect denial and correction, omitted qualifiers, alternative wording and citation limits. Repeat both panels and the local chat comparison.

## Verification

~~~sh
hence query explain ready-objections development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat*.py' -v
~~~

## Result

[CI 52174688026](https://github.com/Berigny/pneuma/actions/runs/52174688026) passed at [7654871](https://github.com/Berigny/pneuma/commit/7654871c6e248ecf8bf4c10a4206646838977fc3). The vectors report confirms the 23 named tests cited above. See [the finding](../findings/07-objections.md) for measured results and limits.

The [Linux vectors job](https://github.com/Berigny/pneuma/actions/runs/52174688026/job/161337778630) repeated the 921 requests. Standard, exhaustive and selective checking supported 16, 27 and 27 answers of 30, with 11 of 11 required holds in every arm. The checked arms recovered the eight single mentions, agreed on all 41 probes and had zero flagged exposures. Standard exposed a restricted literal on two of the 13 challenges in both the prompt and the opened source cards. Prior context was 45,489, 3,291 and 3,291 bytes. Request p50 / p95 in milliseconds was 11.5 / 25.4, 61.4 / 85.0 and 20.5 / 33.7 respectively. These timings describe this run.

The initial comparison remains at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The old pins report the earlier decisions. The objection recheck changes the current reader and supersedes the earlier support figures.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
