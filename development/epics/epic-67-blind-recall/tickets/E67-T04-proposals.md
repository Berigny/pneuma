# E67-T04 · Find supporting turns from ordinary questions

## Record

```record
trace = "ticket-walk/0"
subject = "task:proposals"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Find supporting turns from ordinary questions."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-04"
says = "Rank natural questions lexically and with a separate local vector proposal channel. Measure top twenty support, ambiguity, failures and cost on authored controls. Never promote similarity to evidence."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/04-proposals.md", sha256 = "b17be161f1f55e03ba398e886148b04077610d2d20a6dd650612e1078c001f39" },
  { path = "spikes/blind-recall/proposals.py", sha256 = "94a8c0cb1977bc39f38865b190c117814f7958a9186c883601f7d20acee102be" },
  { path = "spikes/blind-recall/test_proposals.py", sha256 = "47d55c00a0ed37fdf6f9861cc7d0f0cc9ffc93b95804ac602eae1039acb59bf2" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_authored_panel_measures_top_twenty_without_the_key", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_empty_and_stop_word_questions_propose_nothing", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_filters_blocked_and_ambiguous_ids_in_both_channels", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_repeated_names_clarification_two_topics_and_unicode", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_ties_use_opaque_ids_and_stop_at_twenty", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_vector_only_proposal_and_rank_fusion_can_displace_support", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_proposals.ProposalTests.test_vector_shape_errors_and_missing_rows_fall_back_explicitly", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Implement proposals.py and test_proposals.py in spikes/blind-recall. Keep a reusable local vector input seam. Compare lexical and hybrid ordering, repeated names, multiple topics and clarification. Keep unmeasured model results explicit.

## Acceptance criteria

- [x] RULE-67-04. Rank natural questions lexically and with a separate local vector proposal channel. Measure top twenty support, ambiguity, failures and cost on authored controls. Never promote similarity to evidence.

## Verification

```sh
hence query explain ready-proposals development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

Local checks and exclusions are in [the comparison](../findings/04-proposals.md).

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 7 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
