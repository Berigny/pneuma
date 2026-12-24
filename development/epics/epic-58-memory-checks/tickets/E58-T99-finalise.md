# E58-T99 · Review the evidence and hand off the cases

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-58"
goal = "Epic 58 contract and claim register. Review the evidence and hand off the cases."
commit = "4c691ce1bb342acd3b65a03b365b1f1dfebb7ed6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-99"
says = "Independent review checks each pin, named case, consumer and exclusion at the candidate revision and records what would reverse the result."
artifacts = [
  { path = "development/epics/epic-58-memory-checks/findings/99-review.md", sha256 = "3107e8548092915c585107a209b4d6078b374405fda7840c0b740431e512c2a6" },
  { path = "development/epics/epic-58-memory-checks/claim-register.yaml", sha256 = "24fe9b5d983862ba999d1c51336479038e6bd998a598853ed8aa0a1e275f6c75" },
  { path = "development/epics/epic-58-memory-checks/epic-58.contract.yaml", sha256 = "8414081d42b5ae76b42c36a05b3aefd8e9bd681c134c2e158cf341c594e58a72" }
]
captured = [
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::capture_custody::a_changed_answer_in_the_same_turn_keeps_both_versions", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::capture_custody::a_retried_stop_stays_one_and_a_deliberate_repeat_in_another_turn_survives", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::capture_custody::a_retry_after_restart_neither_duplicates_nor_revives_a_turn", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::capture_custody::earlier_spool_entries_keep_their_original_delivery_keys", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::signed_entries_keep_the_turn_delivery_key", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::taint_paths::a_verified_id_match_counts_from_the_card_but_the_hook_and_paste_are_refused", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::taint_paths::proposed_fact_and_brief_sources_require_observed_history_even_on_a_hook", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "macos", test = "pneuma-mcp-thin::taint_paths::the_reader_exposes_the_logged_page_read_and_skips_the_unmatched_paste", report = "c74e0a404eaa87977a4589267f30c258ec303db10cdeeb90526d36a1dfec7c1a" },
  { run = "51516430226", job = "vectors", test = "pneuma-assistant-eval::taint_paths::seed_two_distinguishes_the_injected_hook_and_card_from_their_labels", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::a_graded_prompt_needs_its_transcript_copy_again_after_replay", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::a_labelled_quote_can_be_read_but_cannot_support_a_claim", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::a_negation_quotation_or_correction_cannot_be_cropped_to_a_fact", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::an_earlier_knowledge_cut_respects_current_withdrawal_and_erasure", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::another_subject_or_predicate_cannot_resolve_a_tie", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::matching_bytes_do_not_establish_a_different_claim", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::replay_keeps_sequence_numbers_while_a_different_history_changes_earlier_answers", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::the_exact_span_must_be_a_whole_value_in_its_own_slot", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_distances_only", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_later_table_has_exactly_one_disposition_per_example", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_needs", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_pair_admission", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_ranges", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_steps", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_weighted_counts", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_window", report = "5efd4805fe0c76a76ed82e6d0196cda1ae0568f3a50cfd4db328733ed31fc201" },
  { run = "51516430226", job = "rust", test = "pneuma-depth::all_pairs::t16_number_and_range_vectors", report = "8d6bc5990bde99aef5e31691e20409bd5fb51141f3efc198b386979b6c93719c" },
  { run = "51516430226", job = "rust", test = "pneuma-depth::depth::t17_steps_vectors", report = "8d6bc5990bde99aef5e31691e20409bd5fb51141f3efc198b386979b6c93719c" },
  { run = "51516430226", job = "rust", test = "pneuma-rules::pair_admission::one_pair_key_holds_a_winner_and_an_undecided_sibling", report = "8d6bc5990bde99aef5e31691e20409bd5fb51141f3efc198b386979b6c93719c" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --strict --no-hence development/epics/epic-58-*/*.spl development/epics/epic-44-*/*.spl", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --emit target/plan-sets development/epics/*/*.spl", by = "local" },
  { command = "cargo test -p pneuma-rules --locked --test plans -- --ignored", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** E58-T01, E58-T02, E58-T03, E58-T04. **Origin** The audit review of 2026-12-24, Epic 58 contract and claim register. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Compare the four engineering Results and reports against their pins. Read the separate E44-T06 disposition and flag any drift before relying on it.
2. Record exclusions and each receiving reviewer. Review the release conditions in the synthesis before asserting the closure facts.

## Acceptance criteria

- [x] RULE-58-99. Independent review checks each pin, named case, consumer and exclusion at the candidate revision and records what would reverse the result.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-58-memory-checks/*.spl
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from the applicable named jobs for all four tickets.

## Result

On 2026-12-24, Hence 0.7.0 on Linux concluded `ready-finalise` from the four engineering completions. The [independent review](../findings/99-review.md) compared the five engineering records against `1261cac` and the named reports in [run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141). The merge at `4032746` preserved that tree. The online walk on Windows verified all five records. The offline walk agreed with Hence on all 55 plans, and the Rust comparison agreed on the emitted results.

The handoff covers the scripted cases and their limits. Reopen for drift in a pin, a missing test, a retry that adds a duplicate, a lost repeat or a consumer relying on an unsupported claim. The review itself needs a passing run at a revision that includes it.

At `4c691ce`, [CI run 51516430226](https://github.com/Berigny/pneuma/actions/runs/51516430226) passed. The three reports confirm the 28 named cases for all four Epic 58 tickets at the review revision. The earlier table has its own 13 citations in E44-T06. The four scripted findings can be handed to the receiving reviewers with the [stated exclusions](../findings/99-review.md).

Hence 0.7.0 derived `epic-58-closure-ready` after the review. These pins distinguish an edited answer from a deliberate repeat in another turn. They give no result for two different prompts under the same turn id. The [separate prompt check](https://github.com/Berigny/pneuma/pull/77) needs its own revision and evidence before a receiving reviewer relies on it.
