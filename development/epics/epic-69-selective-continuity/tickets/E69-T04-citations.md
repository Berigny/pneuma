# E69-T04 · Select an eligible citation for the settled value

## Record

```record
trace = "ticket-walk/0"
subject = "task:citations"
context = "epic-69"
goal = "Independent review of E69-T03. Select an eligible citation for the settled value."
commit = "cd4aefa5b05477de007a3932a948e95098154db1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-04"
says = "Keep all live objections active. Check eligibility of every citation for the unique settled value before choosing one. Test both orders with a prior loss, new confirmation, ordinary repeats and a later loss."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/04-citations.md", sha256 = "4d9edfafd4fe88a943c2ba79e1a9183879cb189884fec0e1e66bc9feea9e8ca6" },
  { path = "spikes/blind-recall/continuity_trial.py", sha256 = "d7bad433a552fd9d4923f2171607e458ad6d8801dc94b21272d00b50054d90a0" },
  { path = "spikes/blind-recall/test_continuity_trial.py", sha256 = "d5eaed70f6f7f9252b7fa3af8de966a9d97ec65d145e1578c0187a7809aefb0f" },
  { path = "development/tools/test_subject_trials.py", sha256 = "a1667db308ece0554550e37811520ee9271c49792e3de6647b589413cc91114f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v", by = "local" }
]
captured = [
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.CitationRetest.test_fresh_same_value_confirmation_survives_both_citation_orders", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.CitationRetest.test_ineligible_sources_still_veto_and_repetition_cannot_authorise", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_all_modes_replay_and_count_every_release_and_loss", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_new_conflicting_statement_and_forward_link_withhold", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_only_complete_live_data_can_carry_text", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_outside_candidate_list_and_after_confirmation", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_two_possible_erased_histories_give_one_visible_cut", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" }
]
```

## Summary

**Role** engineer. **Depends on** E69-T03. See the [contract](../epic-69.contract.yaml) and [review](../findings/SYNTHESIS.md).

## Tasks

Review at 8fae4d5 reproduced all 153 decisions and identical visible cuts after a loss. When a fresh confirmation repeated a prior literal and both were candidates, putting the older ID first suppressed the fresh one. This additional collateral loss qualifies the recovery result. Restrict the change to the synthetic experiment. Apply the [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Acceptance criteria

- [x] RULE-69-04. Keep all live objections active. Check eligibility of every citation for the unique settled value before choosing one. Test both orders with a prior loss, new confirmation, ordinary repeats and a later loss.

## Verification

```sh
hence query explain ready-citations development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v
```

## Result

[CI 52106695326](https://github.com/Berigny/pneuma/actions/runs/52106695326) passed at [cd4aefa](https://github.com/Berigny/pneuma/commit/cd4aefa5b05477de007a3932a948e95098154db1). The vectors report confirms the 7 named tests cited above. See [the finding](../findings/04-citations.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
