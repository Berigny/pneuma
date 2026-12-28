# E71-T99 · Independently review the comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-71"
goal = "Owner request of 2026-12-28. Independently review the comparison."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-99"
says = "Check the pins, release and omission conditions, sealed evaluation order, body-open counts, raw inference and every disclosed regression before accepting this experiment."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/01-objects.md", sha256 = "0996b0ef57c9d0b1693044770016994f60f172bce151622577a41011f1e85b7e" },
  { path = "development/epics/epic-71-early-selection/findings/02-directory.md", sha256 = "2db9e8563582ecd868799f600c3275b726279ba60593b2f61252ed0d0406dbbe" },
  { path = "development/epics/epic-71-early-selection/findings/03-bridge.md", sha256 = "063dfb074f175e8f7b820e4bfc3f572e70aba2beb429e35f621f94cea79930a7" },
  { path = "development/epics/epic-71-early-selection/findings/04-histories.md", sha256 = "5b66b2854fd0a750a053e1c948f94dfa4a405a5ad48cb10efe6c3cced20d64d5" },
  { path = "development/epics/epic-71-early-selection/findings/05-compare.md", sha256 = "792d0edef879337a636c320918ad7f92b843bf6a010e72b307ef7f128c49966e" },
  { path = "development/epics/epic-71-early-selection/findings/06-inference.md", sha256 = "f6f55a55af3c30340dd31b7da00125b92df634b556763e04f22b551dbda3b497" },
  { path = "development/epics/epic-71-early-selection/findings/SYNTHESIS.md", sha256 = "466b8e2767913bca4ac32002bd9100f20500692ea0f270949a973b5f68a48e43" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = "spikes/blind-recall/early_chat.py", sha256 = "7411e4e5d9412c9e6282a78bc4bd21330ece0ca168c62056d049a2df61f0cd9f" },
  { path = "spikes/blind-recall/test_early_chat.py", sha256 = "6804082552d4f6fc33a87b95a44a985b24eac579a34e2cbc205b1b076ce92e47" },
  { path = "spikes/blind-recall/chat_decision.py", sha256 = "95a2983fdc37955da14b8e798444f7ce9501983d57ec485b784b47401eabefa0" },
  { path = "spikes/blind-recall/relations.py", sha256 = "0970c373f8a4a3254a9eabaddc1c774451eb3c118e5583ad0a7bdf3fa5840211" },
  { path = "spikes/blind-recall/routing.py", sha256 = "0c9b3890b2ff5783910a3fa8f3b2ff75eebcd314077f7580477c9c4c1169b805" },
  { path = "spikes/blind-recall/fresh_panel.py", sha256 = "32703c44a6eb6d05a7bb53f5a9bcfea1ca702b45ee2c5d71d15921842ef40fbd" },
  { path = "spikes/blind-recall/local_inference.py", sha256 = "443f067ac6e162cbbe6f0ef69f92d707ddb11f8305ddb0d2c4c0acc56124c520" },
  { path = "spikes/blind-recall/generate.mjs", sha256 = "f5a5aae5c35ce4e5713c4068f7e089110cab291688e15d485500fc48eb3a8c16" },
  { path = "spikes/blind-recall/test_local_inference.py", sha256 = "f2e9c6fa61eb02a6fc589641d1df757ff5d11e247d9640cd8e5a389c3683c42a" },
  { path = "spikes/local-http-api/src/lib.rs", sha256 = "e17b7ec7c849294b75c20d90e93db81f168e62bcfa25f19083120b5c8f0806b3" },
  { path = "spikes/local-http-api/src/main.rs", sha256 = "d7dac3b51cc96b7a330278ccab358225e4f2dc1d0ccede264c26ebb4d43a47a6" },
  { path = "spikes/local-http-api/tests/trial_read.rs", sha256 = "f72849e74dddeca8386f104ba9f64103a525dc51d1b8d90440cf1c60526feb5e" },
  { path = ".github/workflows/ci.yml", sha256 = "d120a1043a05290f92bcfed1ccd8f0afacb714ae5a45a176a2add78b0a4acf6f" },
  { path = "development/tools/test_early_selection.py", sha256 = "9f9d93fe49056b0fa8a2092808f1d8853467aa9212aaadf38b3426db155411c3" },
  { path = "development/epics/epic-71-early-selection/claim-register.yaml", sha256 = "080fe7f3423374d1e7f0c35e524498b40dd60bcc66c09eda02d431b66b34923f" },
  { path = "development/epics/epic-71-early-selection/epic-71.contract.yaml", sha256 = "cdce30d04a76140edaaf2c3a36752b93c5869d53d67d48034e9474ec603ffc17" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_early_selection.py' -v", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_early_chat.py' -v", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_local_inference.py' -v", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_alias_ambiguity_and_old_review_cases_survive_selection", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_current_and_replaced_literals_survive_relationship_filtering", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_frozen_public_panels_report_all_losses_and_gains", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_invalid_counts_or_substituted_source_abort", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_mentions_of_the_referent_and_repeated_labels", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_protect_predecessors_and_retain_every_candidate_interpretation", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_relationships_recover_an_answer_without_widening_citation_rights", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_selection_is_based_on_metadata_before_the_transport_opens_bodies", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_shifted_labels_cannot_clear_an_objection", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.BodySelection.test_unavailable_and_caution_rows_cannot_supply_an_exclusion", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.RealVault.test_dense_known_relations_and_late_objection", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_chat.RealVault.test_independent_scripts_on_the_selected_and_complete_bridge", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_selection.Review.test_no_handoff_without_review_and_retest_after_failure", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_early_selection.Review.test_no_review_until_all_six_measurements", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_incomplete_or_reordered_results_stop_the_trial", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_no_keys_citations_or_history_passed_to_provider", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_unavailable_model_cannot_count_as_silence", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_unchecked_generation_is_measured_before_release", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_wrong_source_and_extra_wording_do_not_count_as_checked_success", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** reviewer. **Depends on** E71-T01, E71-T02, E71-T03, E71-T04, E71-T05, E71-T06. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Challenge the pinned measurements independently and check the adverse cases before any handoff.

## Acceptance criteria

- [x] RULE-71-99. Check the pins, release and omission conditions, sealed evaluation order, body-open counts, raw inference and every disclosed regression before accepting this experiment.

## Verification

~~~sh
hence query explain ready-finalise development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_early_selection.py' -v
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the named review controls, paired vault comparisons and inference protocol tests. The independent review and local timings are separate from CI.

**Accept the measurement handoff only.** The independent reviewer verified the six engineering pins, 29 artifact references and the one documented build-path change since the evaluation freeze. All 17 focused local tests passed. Alias, shifted-scope, ambiguous-binding and correction-chain challenges supplied no reason to overturn the comparison.

The reviewer independently reproduced all 37 saved decisions and citations. Linux and Windows matched on support, required holds and body counts. Of the 287 omissions, 274 depended on distinct named subjects alone. The [measurements and losses](../findings/07-measurements.md) apply to the controlled append-only sessions.

The local provider and adapter hashes and aggregate counts matched. The runner discarded individual generations, preventing independent rescoring. Four checked answers survived generation and all 13 required holds survived release. This single local pass establishes no wider provider claim. Product use, persistent indexing and changes to the evidence store remain outside the decision.
