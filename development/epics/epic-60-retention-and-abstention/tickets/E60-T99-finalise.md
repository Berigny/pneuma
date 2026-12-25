# E60-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-60"
goal = "Epic 60 contract and claim register. Finalise and hand off."
commit = "bb68b2e24344bde2b438a9b6efd63b321b399b55"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/tools/test_epic60_review.py", sha256 = "6248bc1dd8719c484ea820302421b079d2f6319c97b6c6cb23aee591769df535" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/99-review.md", sha256 = "b60e786a98b26880ffe2d8090ec020f176f0b3ea7e4843301a5bdac911933a7c" },
  { path = "development/epics/epic-60-retention-and-abstention/claim-register.yaml", sha256 = "1388f329be2a5cfa099bcaf34102fd7daa7b5eb434542776934492182c62e092" },
  { path = "development/epics/epic-60-retention-and-abstention/epic-60.contract.yaml", sha256 = "b1a60f060f8b11ec155f3081de5d63f5f7d19a869e93955d3a071118b73f5c81" }
]
captured = [
  { run = "51770979866", job = "vectors", test = "test_epic60_review.Review.test_all_nine_comparisons_and_each_review_fact_are_required", report = "91a6cfa1b7cfde33d840b3ce9325a4078de22ad5cdeab6b4b58c3d89067e248d" },
  { run = "51770979866", job = "vectors", test = "test_epic60_review.Review.test_invalid_probe_evidence_blocks_handoff_until_retested_and_reviewed", report = "91a6cfa1b7cfde33d840b3ce9325a4078de22ad5cdeab6b4b58c3d89067e248d" },
  { run = "51770979866", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "91a6cfa1b7cfde33d840b3ce9325a4078de22ad5cdeab6b4b58c3d89067e248d" },
  { run = "51770979866", job = "vectors", test = "test_longitudinal.Longitudinal.test_real_cuts_pair_once_and_reject_missing_or_duplicate_projections", report = "91a6cfa1b7cfde33d840b3ce9325a4078de22ad5cdeab6b4b58c3d89067e248d" },
  { run = "51770979866", job = "vectors", test = "pneuma-assistant-eval::lib::harness::projection::tests::removing_the_keys_and_fact_annotations_leaves_every_projection_unchanged", report = "91a6cfa1b7cfde33d840b3ce9325a4078de22ad5cdeab6b4b58c3d89067e248d" }
]
checks = [
  { command = "python3 -I -m unittest discover -s development/tools -p test_epic60_review.py -v", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E60-T01](E60-T01-retrieval-diagnosis.md), [E60-T02](E60-T02-retention-replay.md), [E60-T03](E60-T03-corroboration.md), [E60-T04](E60-T04-longitudinal.md), [E60-T05](E60-T05-walk-axis.md), [E60-T06](E60-T06-class-affinity.md), [E60-T07](E60-T07-related-reader.md), [E60-T08](E60-T08-subject-from-words.md), [E60-T09](E60-T09-selective-affinity.md).

**Origin** Epic 60 contract and claim register. Finalise and hand off. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Reproduce the controls and held-out comparisons from the recorded pins and named cases. Check for answer-key access, future information, duplicate denominators and blocked evidence.
2. Check every contract rule and try the overturn condition before accepting a handoff. Record any exclusions and missing measurements. Obtain a passing run for the review evidence before recording review facts through Hence.
3. Give E15 and E16 the measured trade-offs and replay cases, E47 the longitudinal split, and the owner the choice of any versioned rule. No product change follows from a comparison.

## Acceptance criteria

- [x] RULE-60-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I -m unittest discover -s development/tools -p test_epic60_review.py -v
python3 -I development/tools/plan_walk.py --strict development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

The [review](../findings/99-review.md) covers all nine comparisons at their own pins and the rejection and retest paths. This is a handoff of experimental evidence. Production adoption, unscripted questions, independent model runs and any change to versioned rules remain outside this review.

[CI run 51770979866](https://github.com/Berigny/pneuma/actions/runs/51770979866) passed on main at bb68b2e. The vectors report confirms the prerequisite checks and the overturn and retest cases. It also confirms agreement on the emitted plans, key independence and rejection of duplicate or missing projections. This completes the experimental handoff only.
