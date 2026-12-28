# E69-T99 · Review the loss and disclosure comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-69"
goal = "Owner request of 2026-12-27. Review the loss and disclosure comparison."
commit = "cd4aefa5b05477de007a3932a948e95098154db1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-99"
says = "Independently review the pins, read boundaries, absence of retained erased details, replay and both directions of changed answers. List unresolved risks before any product use."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/01-boundaries.md", sha256 = "380b6d22a09d27c41f396e733bd75f7a856b55632fa2921588f0228c8d5dcf97" },
  { path = "development/epics/epic-69-selective-continuity/findings/02-changes.md", sha256 = "f381e580266412e15c8424fb4d5a5962fae69b1cf3f4bba1a8c2853e635b7b06" },
  { path = "development/epics/epic-69-selective-continuity/findings/03-probe.md", sha256 = "25e48f040765217ebd68fbcdf90353b66e436047a042952d71341b59c4c07d17" },
  { path = "development/epics/epic-69-selective-continuity/findings/04-citations.md", sha256 = "4d9edfafd4fe88a943c2ba79e1a9183879cb189884fec0e1e66bc9feea9e8ca6" },
  { path = "development/epics/epic-69-selective-continuity/findings/SYNTHESIS.md", sha256 = "d6d8e6b65d860142108866b67f8a85cbf6c991f07a1f17cd5143f6ea60aa37a4" },
  { path = "spikes/blind-recall/continuity_trial.py", sha256 = "d7bad433a552fd9d4923f2171607e458ad6d8801dc94b21272d00b50054d90a0" },
  { path = "spikes/blind-recall/test_continuity_trial.py", sha256 = "d5eaed70f6f7f9252b7fa3af8de966a9d97ec65d145e1578c0187a7809aefb0f" },
  { path = "spikes/blind-recall/read_boundary.py", sha256 = "28aa9d4dc63191cedc4a00fb7d0f5750b24034b6521f1d11a6fb4444d46061e2" },
  { path = "spikes/blind-recall/live_chain.py", sha256 = "025f2f5fe1f5923346524f2a4b14507553a21fccea70b61153acfe5c20beb7a3" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "development/epics/epic-69-selective-continuity/epic-69.contract.yaml", sha256 = "754b072ae79fde3b435634c196dc14b4d6f562d4d3c09bca66f8178d50fc435a" },
  { path = "development/epics/epic-69-selective-continuity/claim-register.yaml", sha256 = "254e7caa33fbf4ba463928b20230b478b38009680c632e53d2aa4f1707365dad" },
  { path = "development/tools/test_subject_trials.py", sha256 = "a1667db308ece0554550e37811520ee9271c49792e3de6647b589413cc91114f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_subject_trials.py' -v", by = "local" },
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v", by = "local" }
]
captured = [
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.CitationRetest.test_fresh_same_value_confirmation_survives_both_citation_orders", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.CitationRetest.test_ineligible_sources_still_veto_and_repetition_cannot_authorise", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_all_modes_replay_and_count_every_release_and_loss", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_new_conflicting_statement_and_forward_link_withhold", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_only_complete_live_data_can_carry_text", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_outside_candidate_list_and_after_confirmation", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_two_possible_erased_histories_give_one_visible_cut", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" },
  { run = "52106695326", job = "vectors", test = "test_subject_trials.SubjectTrials.test_disclosure_review_needs_all_controls_and_retest_after_invalid_continuity", report = "3a69c23bbaed9f16b7ae7990b4f37dbcbe35216ee792965d403d40ff103a43fc" }
]
```

## Summary

**Role** reviewer. **Depends on** E69-T01, E69-T02, E69-T03, E69-T04. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Review the individual records at their pinned commits and confirm each named report. Check the comparison against the contract. Reopen on a method defect. A negative measurement is useful evidence.

## Acceptance criteria

- [x] RULE-69-99. Independently review the pins, read boundaries, absence of retained erased details, replay and both directions of changed answers. List unresolved risks before any product use.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s development/tools -p 'test_subject_trials.py' -v
```

## Result

[CI 52106695326](https://github.com/Berigny/pneuma/actions/runs/52106695326) passed at [cd4aefa](https://github.com/Berigny/pneuma/commit/cd4aefa5b05477de007a3932a948e95098154db1). The vectors report confirms the named review control and comparison cases. The independent review and local timings are separate from CI.

**Accept the measurement handoff only.** Independent review reproduced the [comparison](../findings/03-probe.md), including identical visible cuts after loss. It found an extra lost answer when an older source preceded a valid confirmation of the same literal in the shortlist. The [citation recheck](../findings/04-citations.md) returned the fresh confirmation in all 32 combinations. A later loss, a live objection or the earlier citation alone still withheld.

The reviewer verified 18 artifact entries, ran 25 local tests and reproduced all 153 original decisions after serialisation. Independent boundaries preserved four of eight unrelated remote answers. All sixteen useful answers in the affected scope were withheld. Neither protected reader released any of the eighteen unsafe probes. Keep the original review concern visible alongside the retest.

Scope assignment, witness validity and loss timing are fixture inputs. No new evidence about production erasure, authentication, response time or consent is inferred. No release decision follows from this review.
