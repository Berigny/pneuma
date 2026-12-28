# E70-T06 · Exercise the real chat server and vault

## Record

```record
trace = "ticket-walk/0"
subject = "task:chat"
context = "epic-70"
goal = "Owner request of 2026-12-28. Exercise the real chat server and vault."
commit = "6cebe307023325d052c7d9a1ed671a6a992412b0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-06"
says = "Compare standard and selective context on extended local chat sessions using the actual server, capture bridge and isolated synthetic vaults. Check UI delivery, supported replies, silence, stale exposures, bytes, source IDs and latency. Separate provider costs."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/06-chat.md", sha256 = "a60300afd3df90c7d631b9f823e2729e9ed996ba622483c351ed4a36f000c4d0" },
  { path = "spikes/blind-recall/selective-chat.md", sha256 = "a6a97a3ae563bdc986c287a1b54596c001333b437cd8bfd04e7d1995de67d231" },
  { path = "spikes/blind-recall/chat_run.py", sha256 = "b8e6bad6f497c6891467bb40a23a1db0d4d0060fd2c4064b53bf9604aead1fa9" },
  { path = "spikes/blind-recall/test_chat_run.py", sha256 = "8807a326769dbfc6e12a9aa24669983b36fa43493ab2bdece822c9a58298b97b" },
  { path = ".github/workflows/ci.yml", sha256 = "184629c16692ce2cc7f7a32b5e27de06b30a83cc284575526c36f3cda96f7c56" },
  { path = "spikes/local-http-api/node/src/server.js", sha256 = "cbebc1b95ed275843dbc817d08d968e965b5095fdc4fab23b02dc0b37ba758de" },
  { path = "spikes/local-http-api/node/test/ui.test.js", sha256 = "47a77daccb4099ce3782a9bf1da02e619f15299aeffe49d6e32a95d61dd907d3" },
  { path = "spikes/local-http-api/node/selective.mjs", sha256 = "893a308746c1708946639498eb1977f754a88e2dbf3af024027e237eb843d6d3" },
  { path = "spikes/blind-recall/chat_decision.py", sha256 = "173a0348d8a211374ee3e70c608dd7d2801c7e56a49a5797bee6620b320a66f5" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_run.py' -v", by = "local" }
]
captured = [
  { run = "52169006109", job = "vectors", test = "test_chat_run.ExtendedChat.test_real_stage_and_vault_across_all_921_turns", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_run.Scoring.test_fail_on_lost_turn_key_or_invalid_citation", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_run.Scoring.test_literal_and_source_both_count", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_run.Scoring.test_nearest_rank_and_prompt_sizes", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_run.Scoring.test_setup_mentions_are_separate_from_probe_labels", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_run.Scoring.test_silence_is_separate_from_exposure_and_source_cards", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" },
  { run = "52169006109", job = "vectors", test = "test_chat_run.Scoring.test_unknown_mode_rejected_before_starting_bridge", report = "d3e37014c276edbde60d4f9847497b708cc850f2ef7bc53edb9edb9e54e18137" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/06-chat.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-70-06. Compare standard and selective context on extended local chat sessions using the actual server, capture bridge and isolated synthetic vaults. Check UI delivery, supported replies, silence, stale exposures, bytes, source IDs and latency. Separate provider costs.

## Verification

```sh
hence query explain ready-chat development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_run.py' -v
```

## Result

[CI 52169006109](https://github.com/Berigny/pneuma/actions/runs/52169006109) passed at [6cebe30](https://github.com/Berigny/pneuma/commit/6cebe307023325d052c7d9a1ed671a6a992412b0). The vectors report confirms the 7 named tests cited above. See [the finding](../findings/06-chat.md) for measured results and limits.

The [Linux vectors job](https://github.com/Berigny/pneuma/actions/runs/52169006109/job/161319422386) repeated all 921 requests. Standard, exhaustive and selective checking supported 16, 29 and 29 of 30. Each held all 11 required cases. The probe context totals matched Windows at 45,489, 3,542 and 3,542 bytes respectively. Standard exposed restricted literals in two of 13 challenges on both surfaces. Neither checked arm exposed one. Request p50 / p95 in milliseconds was 13.1 / 22.1, 85.4 / 106.5 and 25.6 / 40.2 respectively. The two environments have different absolute timings and the same ordering.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
