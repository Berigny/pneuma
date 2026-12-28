# E70-T99 · Review the selective chat measurements

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-70"
goal = "Owner request of 2026-12-28. Review the selective chat measurements."
commit = "7654871c6e248ecf8bf4c10a4206646838977fc3"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-99"
says = "Independently challenge the comparison, source eligibility, skipped objections and safety claims. Inspect the exact test evidence and report the limits before any adoption."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/01-exclude.md", sha256 = "3649b9f65ae01f33a421721dd05c8cf5283509c15499ec86dd3a40508bb5e9dd" },
  { path = "development/epics/epic-70-selective-chat/findings/02-interpret.md", sha256 = "da6d8b112c653cebeb767bab2f6e415498f393fd0b3b7d8eef88994e31c12987" },
  { path = "development/epics/epic-70-selective-chat/findings/03-histories.md", sha256 = "42b5eed40a76a210bc3d79664d398ba1788cc87afbc59f71abd5f7bdeb758dea" },
  { path = "development/epics/epic-70-selective-chat/findings/04-partition.md", sha256 = "c04aaae3ad31a51b302e451cff6fb3467060f327a0bb122c53ca1544d56556d5" },
  { path = "development/epics/epic-70-selective-chat/findings/05-decide.md", sha256 = "f9b8081edaf4aba3fe3e6bb25a35c4716fa0cdbe6088a9a8baba739d0e99567c" },
  { path = "development/epics/epic-70-selective-chat/findings/06-chat.md", sha256 = "a60300afd3df90c7d631b9f823e2729e9ed996ba622483c351ed4a36f000c4d0" },
  { path = "development/epics/epic-70-selective-chat/findings/07-objections.md", sha256 = "6e98748eab842693e57f891bad5422c42ff2eeb9924333821449188704e513ab" },
  { path = "development/epics/epic-70-selective-chat/findings/SYNTHESIS.md", sha256 = "cc0641d5bfce59231eab76fb03f645f3d95e2c651e114363d9f4f4cb46945f9e" },
  { path = "spikes/blind-recall/chat_decision.py", sha256 = "95a2983fdc37955da14b8e798444f7ce9501983d57ec485b784b47401eabefa0" },
  { path = "spikes/blind-recall/readings.py", sha256 = "d43625cf46a8204a29a8ca45f09c366cfdfd6f96d48c14b66b3f81e8fd32fea0" },
  { path = "spikes/blind-recall/read_partition.py", sha256 = "9cbba7378729a05a2378a2ca01f354da793887165b04cf5eae488a1093d182e9" },
  { path = "spikes/blind-recall/relevance.py", sha256 = "970251c651b823bfdc84f71104ca763b629d13a86ff7b4ab002b288534f476a7" },
  { path = "spikes/blind-recall/long_panel.py", sha256 = "78ce63871d3e919b36120a07e2fa35c07f03779826e51bda8106383fea021dd3" },
  { path = "spikes/blind-recall/chat_run.py", sha256 = "b8e6bad6f497c6891467bb40a23a1db0d4d0060fd2c4064b53bf9604aead1fa9" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/test_chat_decision.py", sha256 = "a6ac89101d528be69367fe1a0c4111f934938b6562539533eb3a954ea38ed8eb" },
  { path = "spikes/blind-recall/test_chat_run.py", sha256 = "322d252ea7b1f7ec174c4584f60ef138d2cd992c83dd2c33b89637078b7b8c84" },
  { path = "spikes/blind-recall/walk_trial.py", sha256 = "069746e7d217b6e64ff7a0cf75a9c89c255124e169f52d9b72950d0586429163" },
  { path = "spikes/blind-recall/lens_rules.py", sha256 = "183a362774b535b4752e39017e12b32cfcabaaf8602f432fa6d882eb81240ab6" },
  { path = "spikes/blind-recall/phrasing.py", sha256 = "fb646d629441fc436e13642a77719864708e2e7b4f23fe7ddc16d4f9a3191427" },
  { path = "spikes/blind-recall/live_chain.py", sha256 = "025f2f5fe1f5923346524f2a4b14507553a21fccea70b61153acfe5c20beb7a3" },
  { path = "spikes/local-http-api/node/selective.mjs", sha256 = "893a308746c1708946639498eb1977f754a88e2dbf3af024027e237eb843d6d3" },
  { path = "spikes/local-http-api/node/src/server.js", sha256 = "cbebc1b95ed275843dbc817d08d968e965b5095fdc4fab23b02dc0b37ba758de" },
  { path = "development/epics/epic-70-selective-chat/claim-register.yaml", sha256 = "1a181203e86db02fdbbb01d4c60837a637b112cc7a8b2d66fc2902eaeb145ec4" },
  { path = "development/epics/epic-70-selective-chat/epic-70.contract.yaml", sha256 = "cca1655d72fa0335480873a8bc33bdcf13aa8022e76f2ecda0221f4de311a22f" },
  { path = "development/tools/test_selective_chat.py", sha256 = "ba70dd3dee3b90fec079b7420d2f00c57d7d8dcd2dd06b47905108f71b0c45cb" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_selective_chat.py' -v", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_decision.py' -v", by = "local" }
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
  { run = "52174688026", job = "vectors", test = "test_chat_run.Scoring.test_unknown_mode_rejected_before_starting_bridge", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_selective_chat.Review.test_no_handoff_without_review_and_retest_after_failure", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_selective_chat.Review.test_no_review_until_measurements_and_objection_recheck", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" },
  { run = "52174688026", job = "vectors", test = "test_selective_chat.Review.test_recheck_requires_both_original_measurements", report = "748f1539db5fc7322cdc2d58f4ce05a395f5b959386abec8265a98d068a85b70" }
]
```

## Summary

**Role** reviewer. **Depends on** E70-T01, E70-T02, E70-T03, E70-T04, E70-T05, E70-T06, E70-T07. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Check the seven engineering records and the controls in [the protocol](../../../../spikes/blind-recall/selective-chat.md). Challenge the denominator, omissions and costs. This is a measurement handoff only.

## Acceptance criteria

- [x] RULE-70-99. Independently challenge the comparison, source eligibility, skipped objections and safety claims. Inspect the exact test evidence and report the limits before any adoption.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_selective_chat.py' -v
```

## Result

[CI 52174688026](https://github.com/Berigny/pneuma/actions/runs/52174688026) passed at [7654871](https://github.com/Berigny/pneuma/commit/7654871c6e248ecf8bf4c10a4206646838977fc3). The vectors report confirms the named review controls, decision tests and extended chat replay. The independent review and local timings are separate from CI.

**Accept the measurement handoff only.** The first review reproduced a missed indirect denial and a correction phrased as a different property. Equal-depth shifted qualifiers and mixed subject and place roles also defeated the proposed exclusion. The plan keeps the adverse fact and requires an independent retest.

The reviewer rechecked the [revised comparison](../findings/07-objections.md) and confirmed the old objections and shifted paths withheld. Of eight allocations of roles across a correction chain, both uniform-role controls passed and all six mixed-role cases withheld. This held for leading and trailing qualifiers, both citation lists and both traversal modes. The reviewer reran 22 public chat cases and three review controls locally and matched the artifact digests to the pins.

The Windows and Linux replays agree on 16, 27 and 27 supported answers out of 30 and 11 of 11 required holds per arm. The stronger check loses two answers on each panel. Retain both sets of results. The controlled grammar, full history loads, fixture-supplied source standing and offline provider limit the inference. Production response time, live withdrawal, general wording and durable indexing require separate evidence.
