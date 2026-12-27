# E70-T05 · Compare complete and selective checks

## Record

```record
trace = "ticket-walk/0"
subject = "task:decide"
context = "epic-70"
goal = "Owner request of 2026-12-28. Compare complete and selective checks."
commit = "6cebe307023325d052c7d9a1ed671a6a992412b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-05"
says = "Use the same evidence and candidate rights for exhaustive and selective checking. Repeat the earlier 48 cases, test the new scripts, count skipped work and overrides, and verify the actual source text before release."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/05-decide.md", sha256 = "f9b8081edaf4aba3fe3e6bb25a35c4716fa0cdbe6088a9a8baba739d0e99567c" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/chat_decision.py", sha256 = "173a0348d8a211374ee3e70c608dd7d2801c7e56a49a5797bee6620b320a66f5" },
  { path = "spikes/blind-recall/test_chat_decision.py", sha256 = "842dd48e61347afff2a7f4258acb02f240ceb831aec16a68a4d96732c2be166f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_decision.py' -v", by = "local" }
]
captured = [
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_activity_requires_independence_including_source_value", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_alias_and_unrecognised_objections_still_prevent_release", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_binding_selects_a_field_and_cannot_supply_the_answer", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_clean_confirmation_does_not_remove_a_live_objection", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_do_not_discard_unfamiliar_denials_or_assume_an_earlier_reading", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_earlier_closed_action_does_not_cancel_a_fresh_unqualified_statement", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_extended_panels_and_work_skipped", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_gaps_and_duplicates_prevent_release", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_original_wording_panel_keeps_its_denominators", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_short_citation_list_and_parser_work_on_the_same_cuts", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_decision.Decision.test_shortlist_only_limits_citations", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/05-decide.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-70-05. Use the same evidence and candidate rights for exhaustive and selective checking. Repeat the earlier 48 cases, test the new scripts, count skipped work and overrides, and verify the actual source text before release.

## Verification

```sh
hence query explain ready-decide development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_decision.py' -v
```

## Result

[CI 52169006109](https://github.com/Berigny/pneuma/actions/runs/52169006109) passed at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The vectors report confirms the 11 named tests cited above. See [the finding](../findings/05-decide.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
