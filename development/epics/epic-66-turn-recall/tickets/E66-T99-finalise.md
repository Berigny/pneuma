# E66-T99 · Review the chat comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-66"
goal = "Owner request for a synthetic chat with selected prior context. Review the chat comparison."
commit = "e086733be04a3ca38a009734716beb1a8cd769c1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-66-99"
says = "Verify the pinned comparison, read lifetime, parity, controls and disclosure limits. Report any gaps before further use."
artifacts = [
  { path = "development/epics/epic-66-turn-recall/tickets/E66-T01-chat.md", sha256 = "5b193fca6a959591ab4ed41a69207129f158cc45af160aacc962f547083c86c5" },
  { path = "development/tools/test_epic66_review.py", sha256 = "ae0d4bff74e7508600ea6650381d78cb584f2dec546ed7c3addfe1e37f1dc786" },
  { path = "development/epics/epic-66-turn-recall/findings/SYNTHESIS.md", sha256 = "3d2a1cfb24aa17be06d63920215c47b07ebc19fe5290b86da70ad472928a59a4" },
  { path = "development/epics/epic-66-turn-recall/claim-register.yaml", sha256 = "8b03e5ae1fa7075d886f027438deee09454331bd8e00f2b8cbd46e23bc4307bf" },
  { path = "development/epics/epic-66-turn-recall/epic-66.contract.yaml", sha256 = "924fd643fb23d79ca5a232c93d83108a3497bb3b007229a806be68fcb80d5814" },
  { path = "development/epics/epic-66-turn-recall/findings/99-finalise.md", sha256 = "614a8ea29c35b696f705fa15b1f7a32e8df482292d688ce0b5b52a77d446d1a6" }
]
captured = [
  { run = "52070711587", job = "vectors", test = "test_epic66_review.Review.test_the_chat_trial_and_each_review_fact_are_required", report = "470f6fc91d85871020caaae2ff5cb4c28306b2f9bd981326903f5d5ab7356d35" },
  { run = "52070711587", job = "vectors", test = "test_epic66_review.Review.test_a_failed_chat_comparison_blocks_handoff_until_retested_and_reviewed", report = "470f6fc91d85871020caaae2ff5cb4c28306b2f9bd981326903f5d5ab7356d35" },
  { run = "52070711587", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::tests::failures_propagate_and_a_new_read_rechecks_the_same_id", report = "470f6fc91d85871020caaae2ff5cb4c28306b2f9bd981326903f5d5ab7356d35" },
  { run = "52070711587", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::tests::same_ordered_hits_and_citations_with_fewer_checks_only_on_overlap", report = "470f6fc91d85871020caaae2ff5cb4c28306b2f9bd981326903f5d5ab7356d35" },
  { run = "52070711587", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::tests::matched_script_captures_the_same_pairs_and_withholds_missing_or_disputed_tags", report = "470f6fc91d85871020caaae2ff5cb4c28306b2f9bd981326903f5d5ab7356d35" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic66_review.py -v", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-66-turn-recall/epic-66-turn-recall.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E66-T01](E66-T01-chat.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-66.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Challenge the separation of retrieved statements from instructions, the baseline and the treatment of conflicts. Check the manual run separately from offline CI.

## Acceptance criteria

- [x] RULE-66-99. Verify the pinned comparison, read lifetime, parity, controls and disclosure limits. Report any gaps before further use.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-66-turn-recall/epic-66-turn-recall.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-66-turn-recall/epic-66-turn-recall.spl
```

## Result

The [review](../findings/99-finalise.md) checked all three named cases, both API runs and both local series. Keep the optimisation experimental. Repeated lookups improved more reliably than complete chats.

[CI run 52070711587](https://github.com/Berigny/pneuma/actions/runs/52070711587) passed on main at e086733. The two review tests and three chat comparisons passed. These captures check the conditions and scripted decisions. The API and timing observations remain separate.
