# E69-T03 · Exercise handoff and replay jointly

## Record

```record
trace = "ticket-walk/0"
subject = "task:probe"
context = "epic-69"
goal = "Owner request of 2026-12-27. Exercise handoff and replay jointly."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-03"
says = "Exercise the two controls together against plain and broad refusal baselines. Compare identical visible histories after loss. Count current support, collateral losses, stale quotations and any evidence presented on refusal."
artifacts = [
  { path = "spikes/blind-recall/live_chain.py", sha256 = "025f2f5fe1f5923346524f2a4b14507553a21fccea70b61153acfe5c20beb7a3" },
  { path = "spikes/blind-recall/read_boundary.py", sha256 = "28aa9d4dc63191cedc4a00fb7d0f5750b24034b6521f1d11a6fb4444d46061e2" },
  { path = "development/epics/epic-69-selective-continuity/findings/03-probe.md", sha256 = "25e48f040765217ebd68fbcdf90353b66e436047a042952d71341b59c4c07d17" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/continuity_trial.py", sha256 = "4ed4cac179109062af3bdfbf70440903c9b1e3cd1b84b9302e0082aac5c2d1a4" },
  { path = "spikes/blind-recall/test_continuity_trial.py", sha256 = "62c6aa9e1e08a948d4bd13a2a05548ef304fefb93d1cae7336ff5e1053bac915" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_all_modes_replay_and_count_every_release_and_loss", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_new_conflicting_statement_and_forward_link_withhold", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_only_complete_live_data_can_carry_text", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_outside_candidate_list_and_after_confirmation", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_continuity_trial.ContinuityComparison.test_two_possible_erased_histories_give_one_visible_cut", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/03-probe.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-69-03. Exercise the two controls together against plain and broad refusal baselines. Compare identical visible histories after loss. Count current support, collateral losses, stale quotations and any evidence presented on refusal.

## Verification

```sh
hence query explain ready-probe development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 5 named tests cited above. See [the finding](../findings/03-probe.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
