# E67-T99 · Review the blind comparison and continuity evidence

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Review the blind comparison and continuity evidence."
commit = "0ae775b29021e3df7f7fc0edc8a7887f8454f7a7"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-99"
says = "Independently reproduce the pinned results and challenge authority, blindness, budgets, selective refusal and disclosure. List exclusions, regressions and remaining hardware or human work."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/08-comparison.md", sha256 = "9486f282d8046e38fc6abe9f46a5dd87567f04d5332823fa95fc60dd430c2eb6" },
  { path = "development/epics/epic-67-blind-recall/findings/08-results.json", sha256 = "47349345831aaa891f246292c2c3b8ce7f197328ae2c9a363b31b1b2f96ec5a8" },
  { path = "development/epics/epic-67-blind-recall/findings/07-replay.md", sha256 = "c70080723b125d50b32e73967bf3afd4c166013d0a7458cfaf0b7258559da8bf" },
  { path = "development/epics/epic-67-blind-recall/findings/02-turns.md", sha256 = "5f6dc9f4b35b687ea323170de2481db6cb4807603697c1a600eee3f5e7057cd4" },
  { path = "development/epics/epic-67-blind-recall/findings/03-authority.md", sha256 = "c03bf09b4edcb037270f2e29d5f22b25682c6167e73ddefa11c581f7f170e5a2" },
  { path = "development/epics/epic-67-blind-recall/findings/05-support.md", sha256 = "52d3180705c3d8b85b1cf58e9ea3ef66ad4c0b6815023e55cf592de33ba9c63b" },
  { path = "development/epics/epic-67-blind-recall/claim-register.yaml", sha256 = "646db5741b3411a021234f83651baafd9acec5c45b4d41914bbda544d66776dc" },
  { path = "development/epics/epic-67-blind-recall/epic-67.contract.yaml", sha256 = "aac3f3557cbb7f8e615ea50673ad2ba6b6f58ff1f48e44a5dc15660c53548937" },
  { path = "development/epics/epic-67-blind-recall/findings/SYNTHESIS.md", sha256 = "3ba24b8c926d354806c13060026d93d39ea188964a8ba1fbbd90b2e507e56c99" },
  { path = ".gitattributes", sha256 = "440110bb738a9b5dd342bc71851664778cfe1b22519dd309fdcb849be8b6ac8b" },
  { path = "spikes/blind-recall/frozen.json", sha256 = "aa7d3f8f09b5974ad3ade8ee6b3bdd65b478537b0a391e2e4a5ab474abab5f31" },
  { path = "development/tools/test_epic67_review.py", sha256 = "2bec2dd2fa00407cc5824984d4fecc16154b6aec0d6c8739958d8e712e1564d1" },
  { path = "development/tools/test_epic67_results.py", sha256 = "afbc1333e7c29cd6eec3e4118ba2333cc6e9d73de5719bf9af0697ccf4e4504f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_epic67_*.py' -v", by = "local" },
  { command = "hence query explain epic-67-closure-ready development/epics/epic-67-blind-recall/epic-67-blind-recall.spl", by = "local" }
]
captured = [
  { run = "52092176302", job = "vectors", test = "test_epic67_results.AggregateReview.test_retrieval_and_silence_never_count_as_supported_answers", report = "3d8469a807f6d03edc46b054f5d8898a2f107abc762caf59a385c95274303123" },
  { run = "52092176302", job = "vectors", test = "test_epic67_results.AggregateReview.test_six_separate_readers_with_matching_denominators", report = "3d8469a807f6d03edc46b054f5d8898a2f107abc762caf59a385c95274303123" },
  { run = "52092176302", job = "vectors", test = "test_epic67_review.Review.test_no_handoff_without_review_and_retest_after_failure", report = "3d8469a807f6d03edc46b054f5d8898a2f107abc762caf59a385c95274303123" },
  { run = "52092176302", job = "vectors", test = "test_epic67_review.Review.test_no_sealed_comparison_until_all_seven_builds", report = "3d8469a807f6d03edc46b054f5d8898a2f107abc762caf59a385c95274303123" }
]
```

## Summary

**Role** reviewer. **Depends on** E67-T01, E67-T02, E67-T03, E67-T04, E67-T05, E67-T06, E67-T07, E67-T08. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Check all named captures and pin histories before accepting evidence. A failed product threshold remains a finding. A method defect reopens review. Require a new owner decision before any adoption.

## Acceptance criteria

- [x] RULE-67-99. Independently reproduce the pinned results and challenge authority, blindness, budgets, selective refusal and disclosure. List exclusions, regressions and remaining hardware or human work.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

**Accept the measurement only. Keep every reader experimental.** The [comparison](../findings/08-comparison.md) and [aggregate evidence](../findings/08-results.json) record the outcome. No method defect triggering the overturn condition was found. Reopen the comparison if evidence of one emerges.

The independent reviewer matched the 45 earlier artifact references to the two revisions and found all 76 cited tests in source. The checked source bytes matched the frozen implementation digest. Review covered separate input and key digests, predictions before scoring, the common context budget, the full cut for conflicts, disclosure on abstention and loss of either member of a correction. The reviewer reproduced group, style, author and token totals and mean savings from published aggregates. The reviewer did not open sealed inputs or rerun scoring. Pooled medians, paired gains and reasons for individual refusals cannot be independently recovered from these totals. Two authors using templates limit generalisation. The return cap alone guarantees 70 percent savings on long histories. The full local check and response cost are outside that measure.

The integration review confirmed named cases online at [2875888](https://github.com/Berigny/pneuma/actions/runs/52084595192) and [0ae775b](https://github.com/Berigny/pneuma/actions/runs/52092176302). The latter covers the four cited plan and aggregate controls. CI exercises the harness and published evidence. The private comparison and independent review are local.

No reader answered. Notes packed all 625 sources and included cancelled material in all 120 supersession challenges. Only the empty handoff avoided all such exposures. No withdrawn or erased target was disclosed. [Continuity controls](../findings/03-authority.md) prevented eight stale returns and lost eight unrelated answers. [Shared checks](../findings/02-turns.md) saved work only with overlap. There is no full-chat speed claim.

E13 and E14 still require human judgements on quotation and verified use. E15 and E16 need assertion checks, safe handling of disagreement, replay and recovery with less collateral loss. Use new independent histories for any revised reader. Leave local hardware and corpus evaluation to E21, product acceptance to E29 and evidence tracing to E47. Keep the E09 timing review separate. No change to stored bytes, live rules or default tools follows from this handoff.
