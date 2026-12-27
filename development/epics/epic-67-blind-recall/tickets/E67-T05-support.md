# E67-T05 · Check short answers against the complete assertion

## Record

```record
trace = "ticket-walk/0"
subject = "task:support"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Check short answers against the complete assertion."
commit = "287588835cde8140855467c45e5839065aa02c33"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-05"
says = "Compare a raw checker and a disposable view on identical candidates. Require temporal validity, witness, identity and no unresolved replacement or doubt. Test disagreement outside the candidate set, scope, negation and lost support."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/05-support.md", sha256 = "52d3180705c3d8b85b1cf58e9ea3ef66ad4c0b6815023e55cf592de33ba9c63b" },
  { path = "spikes/blind-recall/support.py", sha256 = "b9965bed8f6b413d3ff576d2d96f0ebdc1c38e5a921a8e4a2d95e8646bc5ee67" },
  { path = "spikes/blind-recall/test_support.py", sha256 = "01b2d1dcfe5a30aabccd03dd48f1f77399a85df1076dbc46802f7cc5b3090025" },
  { path = ".github/workflows/ci.yml", sha256 = "836d4b493c02b79c8d7e6d8b7ef33dba091135331d78b33336b3584c0f965c58" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" }
]
captured = [
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_dated_read_is_separate_and_ignores_later_turns", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_dated_suffix_cannot_supply_a_current_answer", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_disagreement_outside_candidates_has_the_same_veto_in_either_order", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_exact_replacement_wins_and_needs_its_own_candidate", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_home_denials_veto_an_earlier_answer_outside_candidates", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_lost_evidence_leaves_only_a_separately_requested_dated_report", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_negated_questions_cannot_be_parsed_as_ordinary_fields", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_negation_and_qualification_never_become_answers", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_new_read_observes_loss_and_restored_inputs", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_only_the_value_span_is_quoted", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_role_denials_and_scope_qualifiers_block_ungrounded_answers", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_same_day_doubt_blocks_dated_or_current_authority", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_same_identifier_with_changed_text_is_read_afresh", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_scope_is_in_the_assertion_and_named_people_cannot_bind_me", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_unavailable_text_is_opaque_and_bad_input_abstains", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_unresolved_date_and_role_qualifiers_do_not_admit_a_value", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_unresolved_replacement_and_repeated_support_abstain", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" },
  { run = "52084595192", job = "vectors", test = "test_support.CompleteAssertion.test_work_and_employer_denials_keep_the_relationships_separate", report = "58dd8de0df10d6e40019f1192db37ac5b972e80a81721fadc570c36dd4abc52e" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Implement support.py and test_support.py in spikes/blind-recall. Keep checks independent. Give each a plain 0 to 3 level, no sum. Require a unique supported assertion for an answer with an exact source span. Keep dated and current authority separate. Test a new read after changes.

## Acceptance criteria

- [x] RULE-67-05. Compare a raw checker and a disposable view on identical candidates. Require temporal validity, witness, identity and no unresolved replacement or doubt. Test disagreement outside the candidate set, scope, negation and lost support.

## Verification

```sh
hence query explain ready-support development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

The [local comparison](../findings/05-support.md) passed 18 synthetic tests. The raw and projected decisions agreed throughout. The held-out comparison is separate.

[CI 52084595192](https://github.com/Berigny/pneuma/actions/runs/52084595192) passed at [2875888](https://github.com/Berigny/pneuma/commit/287588835cde8140855467c45e5839065aa02c33). The vectors report confirms all 18 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The measurements remain local. No sealed inputs, live provider calls or Mac performance checks were used for this ticket.
