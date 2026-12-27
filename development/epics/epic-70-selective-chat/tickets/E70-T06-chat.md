# E70-T06 · Exercise the real chat server and vault

## Record

```record
trace = "ticket-walk/0"
subject = "task:chat"
context = "epic-70"
goal = "Owner request of 2026-12-28. Exercise the real chat server and vault."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-70-06"
says = "Compare standard and selective context on extended local chat sessions using the actual server, capture bridge and isolated synthetic vaults. Check UI delivery, supported replies, silence, stale exposures, bytes, source IDs and latency. Separate provider costs."
artifacts = [
  { path = "development/epics/epic-70-selective-chat/findings/06-chat.md" },
  { path = "spikes/blind-recall/selective-chat.md" },
  { path = "spikes/blind-recall/chat_run.py" },
  { path = "spikes/blind-recall/test_chat_run.py" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/ui.test.js" },
  { path = "spikes/local-http-api/node/selective.mjs" },
  { path = "spikes/blind-recall/chat_decision.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-70.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#selective-chat).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/selective-chat.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/06-chat.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-70-06. Compare standard and selective context on extended local chat sessions using the actual server, capture bridge and isolated synthetic vaults. Check UI delivery, supported replies, silence, stale exposures, bytes, source IDs and latency. Separate provider costs.

## Verification

```sh
hence query explain ready-chat development/epics/epic-70-selective-chat/epic-70-selective-chat.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_run.py' -v
```

## Result

No measurements recorded yet.
