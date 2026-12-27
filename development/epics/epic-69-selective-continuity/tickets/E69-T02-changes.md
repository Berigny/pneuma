# E69-T02 · Check explicit corrections before release

## Record

```record
trace = "ticket-walk/0"
subject = "task:changes"
context = "epic-69"
goal = "Owner request of 2026-12-27. Check explicit corrections before release."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-02"
says = "Evaluate a chain of live reports with explicit replacements, disagreements, denials and ambiguity beyond the shortlist. Test both orderings, repeats, misbound corrections and missing links. Release only the checked winner."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/02-changes.md", sha256 = "f381e580266412e15c8424fb4d5a5962fae69b1cf3f4bba1a8c2853e635b7b06" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/live_chain.py", sha256 = "025f2f5fe1f5923346524f2a4b14507553a21fccea70b61153acfe5c20beb7a3" },
  { path = "spikes/blind-recall/test_live_chain.py", sha256 = "97c6a350eb5a06a4b7a1af15c5076864933d48a3889912335565dc781072d93c" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_live_chain.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_a_denial_can_withhold_but_cannot_establish_a_winner", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_bad_rows_and_conflicting_ids_do_not_release_a_checked_literal", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_explicit_chain_releases_only_the_terminal_value_in_both_orders", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_explicit_replacements_can_settle_both_live_alternatives", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_fresh_confirmation_needs_agreement_and_a_candidate_citation", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_missing_and_misbound_predecessors_leave_the_chain_unsettled", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_outside_candidate_can_veto_a_checked_correction", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_repeats_do_not_advance_or_revive_a_replaced_value", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_replacement_cycles_do_not_establish_current_authority", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_live_chain.LiveChainTests.test_two_plain_reports_disagree_without_an_explicit_replacement", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/02-changes.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-69-02. Evaluate a chain of live reports with explicit replacements, disagreements, denials and ambiguity beyond the shortlist. Test both orderings, repeats, misbound corrections and missing links. Release only the checked winner.

## Verification

```sh
hence query explain ready-changes development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_live_chain.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 10 named tests cited above. See [the finding](../findings/02-changes.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
