# E67-T03 · Keep a lost correction from restoring an earlier answer

## Record

```record
trace = "ticket-walk/0"
subject = "task:authority"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Keep a lost correction from restoring an earlier answer."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-03"
says = "Compare live and replayed authority after either side or a whole exchange is lost. Check direct reinstatement, an unrelated live answer, denied uses and dated reports. Disclose every collateral loss."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/03-authority.md", sha256 = "c03bf09b4edcb037270f2e29d5f22b25682c6167e73ddefa11c581f7f170e5a2" },
  { path = "spikes/assistant-eval/tests/authority.rs", sha256 = "bc3aed9fdc44db2a8a7db3404a87600ad99b0703d6acd5a328255d6399704f8e" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "cargo test --release --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --lib --test authority", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::authority::a_logged_gap_requires_fresh_authority_without_assigning_a_subject", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::authority::another_scope_loss_preserves_both_local_current_answers", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::authority::loss_of_either_half_or_whole_correction_blocks_authority_on_replay", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::authority::neutral_single_offer_and_refusal_reveal_no_erased_value", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "pneuma-assistant-eval::authority::reinstatement_needs_new_checked_current_words_and_stays_attributed", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Build a versioned experiment in spikes/assistant-eval/tests. Keep erasure private. Require fresh explicit current authority after a gap, never infer an erased subject. Include a neutral single offer and refusal. Preserve attributable history separately.

## Acceptance criteria

- [x] RULE-67-03. Compare live and replayed authority after either side or a whole exchange is lost. Check direct reinstatement, an unrelated live answer, denied uses and dated reports. Disclose every collateral loss.

## Verification

```sh
hence query explain ready-authority development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
cargo test --release --locked --manifest-path spikes/assistant-eval/Cargo.toml
```

## Result

Local checks and exclusions are in [the comparison](../findings/03-authority.md).

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 5 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
