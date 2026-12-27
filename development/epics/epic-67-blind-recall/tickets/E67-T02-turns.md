# E67-T02 · Measure verification across overlapping and disjoint questions

## Record

```record
trace = "ticket-walk/0"
subject = "task:turns"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Measure verification across overlapping and disjoint questions."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-02"
says = "Compare combined, separate and shared reads over longer synthetic chats, counting actual checks, identifiers, errors and returned evidence. Separate retrieval cost from response time. Test a change between reads."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/02-turns.md", sha256 = "5f6dc9f4b35b687ea323170de2481db6cb4807603697c1a600eee3f5e7057cd4" },
  { path = "spikes/assistant-eval/src/harness/chat.rs", sha256 = "cf127e729b52edd2be3444fab4f6d5524a82760e4d08f42673a159f295272c10" },
  { path = "spikes/assistant-eval/src/harness/chat/turns.rs", sha256 = "54da04db6e45053f8fd7cf993fe5e8f340c2c23072a39500f473839c140c39cc" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "cargo test --release --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --lib --test authority", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::turns::a_lagging_prompt_index_refuses_before_any_source_check", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::turns::combined_lookup_can_fill_its_one_cap_while_separate_topics_fit", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::turns::long_turn_overlap_disjoint_and_mixed_compare_actual_checks", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::turns::refusal_and_failed_check_return_no_partial_packet", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::turns::withdrawal_between_reads_changes_authority_for_all_arms", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Use the existing turn comparison in spikes/assistant-eval. Add isolated Rust tests for overlap, disjoint reads, refusal and changed authority. Prove or bound the immutable read assumption. No provider or network in tests.

## Acceptance criteria

- [x] RULE-67-02. Compare combined, separate and shared reads over longer synthetic chats, counting actual checks, identifiers, errors and returned evidence. Separate retrieval cost from response time. Test a change between reads.

## Verification

```sh
hence query explain ready-turns development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
cargo test --release --locked --manifest-path spikes/assistant-eval/Cargo.toml
cargo test --release --offline --locked --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat -- --nocapture --test-threads=1
```

## Result

The local comparison and release checks are described in the [turn verification finding](../findings/02-turns.md).

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 5 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
