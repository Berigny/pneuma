# E65-T99 · Review the evidence for continuous retrieval

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Review the evidence for continuous retrieval."
commit = "db2f2e12f53f2ccd5f02addb5781123d1ce81d0f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-99"
says = "Verify the four experiment pins, challenge the comparisons and report safe next steps and their costs for E15, E16 and E47."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/tickets/E65-T04-continuity.md", sha256 = "0759fd7867e533d68b17665e0ec510d80477b1378f825bbd83aa3af5e6a89679" },
  { path = "development/epics/epic-65-retrieval-continuity/tickets/E65-T03-reconfirm.md", sha256 = "234e0bf077b6ee3fa9833173e17bffafbf41b027485dc88488dc01303bf53133" },
  { path = "development/epics/epic-65-retrieval-continuity/tickets/E65-T02-natural.md", sha256 = "4635c04d8f8a310e25df1ae68b8874881a592eff7e2bdad45c4350dbd0714005" },
  { path = "development/epics/epic-65-retrieval-continuity/tickets/E65-T01-incremental.md", sha256 = "1b65b83412b28348592b4df6f2a7b60a2fb2c1c1b20f4f2fb0709dee28e7b0f0" },
  { path = "development/tools/test_epic65_review.py", sha256 = "b51366581a6829094308919c123bf3e009e0c002c091d91ec8a15aa3e3734455" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/SYNTHESIS.md", sha256 = "274f25eb3f7b350f9c5b11cf2a11989146f68732b2c6aa8fe8c93a61a107e5e5" },
  { path = "development/epics/epic-65-retrieval-continuity/claim-register.yaml", sha256 = "4369adcc6095ff01fae381a88373b3d97bb84bb622008dd7903e0810122902de" },
  { path = "development/epics/epic-65-retrieval-continuity/epic-65.contract.yaml", sha256 = "ad4646c530864de6a254668829bea517006ceadb11f7955e815889e048aa8bf0" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/99-finalise.md", sha256 = "0c908cdc2565240416fa1fe417b15c331feaf01407088dcf372b1b1b05ee590a" }
]
captured = [
  { run = "52041175433", job = "vectors", test = "test_epic65_review.Review.test_all_four_retrieval_trials_and_each_review_fact_are_required", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "test_epic65_review.Review.test_a_failed_retrieval_comparison_blocks_handoff_until_retested_and_reviewed", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::incremental::reuse::reused_parsing_preserves_every_claim_objection_and_verdict", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::incremental::incremental_cuts_match_fresh_ordered_evidence_and_replay", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-assistant-eval::same_name::independent::unseen_language_never_resolves_from_a_shared_name_alone", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::pending_offer_rejects_a_logged_capture_gap_after_replay", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-assistant-eval::rare_retention::reconfirm::optional_reconfirmation_charges_all_offers_and_keeps_assistance_separate", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::fresh_undated_home_and_work_confirmations_are_attributed_after_loss", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" },
  { run = "52041175433", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::equal_surviving_cuts_cannot_distinguish_stale_recapture_from_real_change_back", report = "454ebc57c74bd0a7358401c02a697ed2142094c2f81fe930acad40cc7589c235" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic65_review.py -v", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E65-T01](E65-T01-incremental.md), [E65-T02](E65-T02-natural.md), [E65-T03](E65-T03-reconfirm.md), [E65-T04](E65-T04-continuity.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Check the plan dependencies, evidence, gains and losses and test the overturn and retest rules independently. Make a separate recommendation for each experiment and identify any owner decision needed before adoption.

## Acceptance criteria

- [x] RULE-65-99. Verify the four experiment pins, challenge the comparisons and report safe next steps and their costs for E15, E16 and E47.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
```

## Result

The [review](../findings/99-finalise.md) separates measured gains from the remaining risks. A single immutable read is the next performance trial. Fresh statements support limited attribution. Automatic recovery after erasure remains unsafe.

[CI run 52041175433](https://github.com/Berigny/pneuma/actions/runs/52041175433) passed on main at db2f2e1. Both review tests and seven selected cases across all four trials passed. The four experiment tickets retain their own earlier pins. The handoff limits these conclusions to synthetic evidence.
