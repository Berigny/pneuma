# E63-T99 · Review the retrieval trials

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Review the retrieval trials."
commit = "e74cdf5c9b53089d7f57e40038aac52a263ceb56"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-99"
says = "Verify the three comparisons at their own pins, challenge the review claim and report the measured trade-offs, exclusions and any remaining owner decisions."
artifacts = [
  { path = "development/epics/epic-63-long-lived-retrieval/tickets/E63-T03-safe-fallback.md", sha256 = "83b103aaa1ed179d1441a3fab77ee7cc6e6574f449df6268ce697eda143dfcb7" },
  { path = "development/epics/epic-63-long-lived-retrieval/tickets/E63-T02-rare-sources.md", sha256 = "1f89ca58f997472f68f18cb2d5a1f527a143897975fb633cf20aa8fa0c07fa1c" },
  { path = "development/epics/epic-63-long-lived-retrieval/tickets/E63-T01-question-scope.md", sha256 = "d2fa8abf9575feb4a40f1cb028287776058847ecf08dbfef86b04d3853f1560a" },
  { path = "development/tools/test_epic63_review.py", sha256 = "dce64a35a099b3d84b6cee9c134b723be0dfc445454e08c968c10f85d9a4a054" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/SYNTHESIS.md", sha256 = "cd717575dbb273926293be78061c9554da7ae5c55bd8f6d182552ae0aa401ce9" },
  { path = "development/epics/epic-63-long-lived-retrieval/claim-register.yaml", sha256 = "614d4e7bf2f0aba992ccd2b2f62f38af4378fb7fd452d934116246675a5d618c" },
  { path = "development/epics/epic-63-long-lived-retrieval/epic-63.contract.yaml", sha256 = "a84272ea03ab9555eaa49da6af084e96593f978df96097b3f57f85bd23bd3e1e" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/99-finalise.md", sha256 = "a7e621de985f2bbe9aa582b2f7263fce96bde5072334cebed0208dc151317e55" }
]
captured = [
  { run = "51929143340", job = "vectors", test = "test_epic63_review.Review.test_a_failed_retrieval_comparison_blocks_handoff_until_retested_and_reviewed", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "test_epic63_review.Review.test_all_three_retrieval_trials_and_each_review_fact_are_required", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::subject_scope::clarification_adds_one_missing_cue_and_preserves_the_original_scope", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::rare_sources::a_copy_recaptured_with_observer_wording_keeps_its_primary_origin", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::silence::fresh_people_compare_ordinary_fallback_and_guarded_answers", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E63-T01](E63-T01-question-scope.md), [E63-T02](E63-T02-rare-sources.md), [E63-T03](E63-T03-safe-fallback.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-63.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Review before any production recommendation. Try the rejection and retest paths. Hand off to E15, E16 and E47. No rule, grade or source changes here.

## Acceptance criteria

- [x] RULE-63-99. Verify the three comparisons at their own pins, challenge the review claim and report the measured trade-offs, exclusions and any remaining owner decisions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
```

## Result

The [review](../findings/99-finalise.md) records the three pins, counterexamples, remaining costs and handoffs. The experiments do not settle a product policy.

[CI run 51929143340](https://github.com/Berigny/pneuma/actions/runs/51929143340) passed on main at e74cdf5. The named plan tests challenge the prerequisites, invalidation and retest paths. The individual records retain the named checks at ee518f7. The shared workflow gained layout tests after that pin. This changes the workflow hash. The later report also reruns named cases from each trial on the updated workflow.
