# E60-T04 · Compare one, three and five years on fresh people

## Record

```record
trace = "ticket-walk/0"
subject = "task:longitudinal"
context = "epic-60"
goal = "E60-T02 and E60-T03. Show what survival and abstention cost over time under fixed histories."
commit = "c153ccadf5a3f88f147a2657f9c697b483e162d1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-04"
says = "Report paired controls for one, three and five simulated years, denominators for ages of three, twelve and sixty months, false responses against the strict under-five-percent target, lost hits and closed or tainted disclosures. Empty cohorts are unmeasured. Keep these spike results separate from E47-T04."
artifacts = [
  { path = "spikes/term-fingerprint/Cargo.lock", sha256 = "1a6af75b7f0fe66f9a442d1cc67c405688e26a39cd9bf2963c87d8c020f63236" },
  { path = "spikes/assistant-eval/Cargo.toml", sha256 = "cbb0f9ad458bd46d7b62c2d3bcb762281cf89ec03481c7c40a0d7518f505a464" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "36ca80b9e0dd7c85a6b7dd7784939b19c5142b1a438391306a5efd98853387dd" },
  { path = "spikes/assistant-eval/src/lib.rs", sha256 = "b90cb761ba20d114eebf526972cfa0c5bf575270a6e93b287253331635c1429d" },
  { path = "spikes/assistant-eval/src/axes.rs", sha256 = "1c4dce3722787664103633086e303a9a35179e83f8490a1d3022032c71cad06a" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" },
  { path = "spikes/assistant-eval/retrieval.py", sha256 = "67918f268614dcf9f628513a5294e009ece2269028a6cfbb8cd5009950a69b6e" },
  { path = "spikes/assistant-eval/order_report.py", sha256 = "9cf48092dd679916515ba8cebec77ff33a8a074c43e2548511706467c6262abb" },
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "b503a6741a4b6f99810694aabe9388d6f137f0e61337df1112de107a5c1741f3" },
  { path = "spikes/assistant-eval/src/bin/harness.rs", sha256 = "9b5bafca2bc051b2510586466e7c3e49c1fc8e2cb634f38a03307d135f117329" },
  { path = "spikes/assistant-eval/src/harness/projection.rs", sha256 = "bbee2a0cdf07c640f2ab4fc046eb291c14bb69d9bf19a40fba3c420c0cbe1e81" },
  { path = "spikes/assistant-eval/test_longitudinal.py", sha256 = "8e8b0deb090539fae4dcf4fbc97f22547a28032b6e27d75d8c81300598a097b2" },
  { path = ".github/workflows/ci.yml", sha256 = "4b0582ec8a54e9d84ee530dae9d355642161fa7174cecd713c751dc6d9a04ae2" },
  { path = "spikes/assistant-eval/longitudinal.py", sha256 = "aa1b22f4917ee748ff258dd0b303affffbd590497b38a47f4361c2946f5018b3" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/04-longitudinal.md", sha256 = "b5938bcc6b878757c32cbbc6545e180e2f17d357da60fb85a48b04cafa0b8f3c" }
]
captured = [
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::lib::harness::projection::tests::earned_visits_keep_category_and_pass_without_inventing_a_citation", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::lib::harness::projection::tests::age_can_retain_a_faded_established_reply_but_never_restore_a_thin_one", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::lib::harness::projection::tests::blocked_paths_taint_withdrawal_and_erasure_cannot_enter_or_remain", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::lib::harness::projection::tests::removing_the_keys_and_fact_annotations_leaves_every_projection_unchanged", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::lib::harness::projection::tests::projection_deltas_strip_to_identical_trace_order_results_and_use_history", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_an_invisible_replacement_is_a_stale_only_retrieval_not_a_hit", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_conflicts_outside_the_budget_veto_an_apparent_hit", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_dated_pairs_need_both_endpoints_and_the_correct_person", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_original_and_alternate_words_supply_the_whole_request", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_projection_refuses_the_future_unmatched_material_and_faded_thin", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_real_cuts_pair_once_and_reject_missing_or_duplicate_projections", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_repeated_questions_have_nested_age_denominators", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_retention_rechecks_the_whole_cut_and_never_restores_a_drop", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "test_longitudinal.Longitudinal.test_scoped_passes_only_reorder_and_cannot_invent_evidence", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-term-fingerprint::figures::figures_txt_is_a_fresh_report", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" }
]
checks = [
  { command = "cargo test --manifest-path spikes/term-fingerprint/Cargo.toml --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib", by = "local" },
  { command = "python3 -I spikes/assistant-eval/longitudinal.py target/longitudinal", by = "local" },
  { command = "python3 -I spikes/assistant-eval/longitudinal.py --check", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T02](E60-T02-retention-replay.md), [E60-T03](E60-T03-corroboration.md).

**Origin** E60-T02 and E60-T03. Show what survival and abstention cost over time under fixed histories. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

Use the archived seeds 47 and 1 at 92 and 276 periods. Hold out seeds 8201 at 92, 8202 at 276 and 8203 at 496 periods, including the extra tail for the oldest probes. Run the same policy on all seven histories. Separate added multi-subject controls. A further stress history at seed 8204 over 640 periods tests older sources separately because only one question in the planned set reached 456 periods.

1. Freeze scripts, policy versions and held-out seeds. Add probes at least 456 periods after a rare statement. A 456-period stream alone ends too early. Keep separate controls for the original runs.
2. Use identical log cuts and budgets for the plain window, ordinary recall and each candidate. Report paired wins and losses against the window. Include rare probes at each measured age and separate answers returned on the wrong subject, relationship or date. Report exact counts by source, wording, age and reader, including single-subject and multi-subject controls. Show both the numerator and denominator for each threshold. Keep the ordinary scoring bounds.
3. Compare retention and abstention separately and together. Report the history-of-use limitation and worst stale disclosure. A product proposal needs held-out recall above the plain window, a measurable rare-recall gain, zero closed disclosures, replay safety and a measured false-response rate strictly below five percent.

4. Compare the same widened queries with and without scoped walk visits. Use a union of complete regions and keep the ordinary candidates in both arms. Separate effects on ordering and the budget from evidence availability. Report which of 0, 1, 2, 3 and which completed constraint and adaptation passes were present on each paired win or loss. A step cannot restore a blocked source.

## Acceptance criteria

- [x] RULE-60-04. Report paired controls for one, three and five simulated years, denominators for ages of three, twelve and sixty months, false responses against the strict under-five-percent target, lost hits and closed or tainted disclosures. Empty cohorts are unmeasured. Keep these spike results separate from E47-T04.

## Verification

```sh
hence query explain ready-longitudinal development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I spikes/assistant-eval/longitudinal.py --check
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

The [paired replay](../findings/04-longitudinal.md) reproduced all four original controls and found 82 of 200 missed rare probes, covering six of twelve distinct targets. On the fresh histories, only one of nine rare targets was retrieved. Higher aggregate retrieval and zero nonempty silence controls coexist with stale misses and losses against the window. Keep this experiment isolated. Reopen for explicit invalidation, independently witnessed assertions and new rare cohorts.

At `cdf0ce4` the repeated release replay matched all 32 local input, output and report files. [Run 51762802940](https://github.com/Berigny/pneuma/actions/runs/51762802940) then failed in the downstream term fingerprint build. Its independent lockfile needed the same two local dependencies as the evaluation harness. The follow-up refreshes that lockfile without changing any package version. The failed run supplies no evidence.

[CI run 51766302057](https://github.com/Berigny/pneuma/actions/runs/51766302057) passed on main at c153cca. The named checks verify unchanged histories, admissible projections, paired cuts, age thresholds, conflicts, stale replacements and the downstream locked build. The full release matrix remains a local measurement.
