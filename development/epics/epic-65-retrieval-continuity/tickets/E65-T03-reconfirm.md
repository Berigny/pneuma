# E65-T03 · Ask once for fresh support without disclosing the old value

## Record

```record
trace = "ticket-walk/0"
subject = "task:reconfirm"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Ask once for fresh support without disclosing the old value."
commit = "8d5af616c785d5e189c3a3eb8a5dde4045424ee1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-03"
says = "Compare unattended recall with one optional neutral request on old and new targets. Distinguish restatements, changed answers, refusals and blocked evidence. Measure assistance cost, safety and delayed replay at source cuts."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/findings/03-historical-asks.md", sha256 = "9999b99c2f4329ad02bed37a6e7441caf00a8c34788e78e73daf9ac022414919" },
  { path = "development/tools/test_epic65_asks.py", sha256 = "1c6b06f76eeda7692309be8e2d91352101ffe5ad287532483e562103e2b045e8" },
  { path = "spikes/assistant-eval/reconfirm_report.py", sha256 = "dbf04e9c3c14a625b6205ddf56ae78145872f99ebc6fb89670f74df38f0a8541" },
  { path = "spikes/assistant-eval/tests/rare_retention.rs", sha256 = "05e837459dd81bbb21d7555b9a7c657fcef6915e2d10a22f01dd2768c1d45cc5" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "spikes/assistant-eval/tests/rare_retention/reconfirm.rs", sha256 = "6ec7efb633ee95b7c1388ff267a31288a0dc38e837386d6e6525949afc28277a" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/03-reconfirm.md", sha256 = "45abbd04777b3c015e89bb3253eaef4c7691822d8d0e2ed6e5e745b7e053c2ab" }
]
captured = [
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::a_late_witness_counts_at_the_later_cut_and_a_new_value_needs_its_own_pair", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::a_live_conflicting_observer_can_change_offer_presence", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::loss_of_either_fresh_record_blocks_delayed_replay", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::neutral_offer_does_not_depend_on_an_unavailable_value", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::pending_offer_rejects_a_logged_capture_gap_after_replay", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::pending_offer_rejects_a_report_after_a_prompt_only_refusal", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::pending_offer_requires_its_scope_and_direct_capture_predecessor", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::pending_offer_rejects_another_vault_or_conversation", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::refusal_paraphrase_and_same_as_before_leave_the_offer_spent", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::optional_reconfirmation_charges_all_offers_and_keeps_assistance_separate", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "test_epic65_asks.AskCosts.test_burden_intervals_are_per_person_and_topic", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "test_epic65_asks.AskCosts.test_only_unanswered_visible_questions_can_spend_an_opportunity", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic65_asks.py -v", by = "local" },
  { command = "python3 -I spikes/assistant-eval/reconfirm_report.py target/phase62", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use only visible words and the checked cut for the decision. Respect refusals and silence. Include unanswered and mismatched replies, a fresh witness, superseded and ambiguous evidence, repeated questions, stale loans and loss of either side. Never suggest old values or imply independent corroboration. Keep the original 200 probes separate.

## Acceptance criteria

- [x] RULE-65-03. Compare unattended recall with one optional neutral request on old and new targets. Distinguish restatements, changed answers, refusals and blocked evidence. Measure assistance cost, safety and delayed replay at source cuts.

## Verification

```sh
hence query explain ready-reconfirm development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention
```

## Result

The [optional trial](../findings/03-reconfirm.md) gave 3/10 new reports from ten offers and two unattended reports 23 periods later. The [historical estimate](../findings/03-historical-asks.md) shows why an unsolicited first question would arrive too early on 11/12 topics. No assisted response changes the old recall score.

[CI run 52036532417](https://github.com/Berigny/pneuma/actions/runs/52036532417) passed on main at 8d5af61. The cases cover the optional exchange, fresh evidence, refusal, logged interruptions, loss and the historical question counts. No historical response is assumed.
