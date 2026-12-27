# E64-T03 · Keep old witnessed facts with explicit limits on support

## Record

```record
trace = "ticket-walk/0"
subject = "task:rare-retention"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Keep old witnessed facts with explicit limits on support."
commit = "4d5f2e6b3371f1f05e5b488d651d453c55fea5d6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-03"
says = "Compare ordinary recall, retained pairs, independent agreement and bounded single-source use on the same old targets. Report gains and losses by distinct fact and probe at 23, 92 and 456 periods, including unsafe answers and the reason for withholding."
artifacts = [
  { path = "development/epics/epic-64-checked-retrieval/findings/03-rare-audit.md", sha256 = "57015267ce6e49f7075984bf63b3af67f1f314494570f43e9d66b32d151f0a50" },
  { path = "spikes/assistant-eval/rare_audit.py", sha256 = "36a125716f0446e76f43096468f20cc6caabf545b69e0b9079126aa93497258f" },
  { path = "spikes/assistant-eval/tests/rare_support/mod.rs", sha256 = "0aa24253fe12b6eeaf0eae60fb692c7b3a76188353ad368f72654251f392a2fa" },
  { path = "spikes/assistant-eval/tests/rare_sources.rs", sha256 = "cc6599d1982ebeb087f9c10e2532d0d8b4d400807f9d65345eec50b1cdc9d94d" },
  { path = "spikes/assistant-eval/tests/rare_retention.rs", sha256 = "892b9518df7cb10cfa3193f86075836b675f380bd131bc87b8c3532231fe8b80" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "development/epics/epic-64-checked-retrieval/findings/03-rare-retention.md", sha256 = "7cb629c88260dd90fe8187319d2a4392210096d90e67df2f9fdf73de77f6c349" }
]
captured = [
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::erasing_newer_disagreement_can_revive_the_older_dated_report", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::either_primary_record_ends_the_report_and_replay_keeps_it_closed", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::disagreement_taint_freshness_and_attribution_are_checked_at_the_cut", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::a_gap_after_an_old_report_blocks_revival_but_costs_unrelated_answers", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::fresh_holdouts_gain_labelled_reports_without_promoting_copies", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::original_twelve_targets_keep_their_basis_and_gain_no_first_person_answers", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_retention::fresh_reports_require_new_support_without_suggesting_an_old_value", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_sources::a_copy_recaptured_with_observer_wording_keeps_its_primary_origin", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_sources::corrections_and_late_imports_do_not_resolve_an_independent_disagreement", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_sources::a_duplicate_and_a_thin_or_unbound_path_cannot_supply_independent_support", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_sources::withdrawal_and_erasure_of_each_side_block_the_four_citation_answer_after_replay", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::rare_sources::distinct_rare_facts_and_repeated_questions_at_three_ages", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" }
]
checks = [
  { command = "python3 -I spikes/assistant-eval/rare_audit.py target/phase62", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Keep independent agreement distinct from a witnessed statement by the person about their own situation. Challenge the latter with duplicates, unsupported claims about another person, contradiction, taint, erasure, withdrawal of either record, old imports and a fact requiring fresher evidence. Preserve every source grade. Include the earlier twelve targets for comparison and new holdouts.

## Acceptance criteria

- [x] RULE-64-03. Compare ordinary recall, retained pairs, independent agreement and bounded single-source use on the same old targets. Report gains and losses by distinct fact and probe at 23, 92 and 456 periods, including unsafe answers and the reason for withholding.

## Verification

```sh
hence query explain ready-rare-retention development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention
```

## Result

See [attributed reports](../findings/03-rare-retention.md) and [the original probes](../findings/03-rare-audit.md). The holdout gave 5/8, 4/8 and 4/8 distinct answers. Assisted restatements are separate. Loss of later evidence can revive a stale report. A blanket gap check also loses unrelated answers.

[CI run 52020635047](https://github.com/Berigny/pneuma/actions/runs/52020635047) passed on main at 4d5f2e6. The report includes the five original cases and seven new cases covering attribution, missing evidence, assisted statements, loss of contradictory text and revocation.
