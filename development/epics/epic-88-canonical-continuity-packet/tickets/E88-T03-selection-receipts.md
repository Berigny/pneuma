# E88-T03 · Selection policy and portable disclosure receipts

## Record

```record
trace = "ticket-walk/0"
subject = "task:selection-receipts"
context = "epic-88"
goal = "Phase B. Deterministic selection with separate release grants rechecked before dispatch and before presentation, and a portable disclosure receipt."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-88-03"
says = "Selection is deterministic over registry and policy; source-release grants are separate and rechecked with final transformed bytes before dispatch and before presenting the result, with a portable receipt of worker, policy, sources, disclosures, exclusions and capture."
artifacts = [
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/preferences.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the deterministic selection policy and its portable disclosure receipt. **Depends on** E88-T01 and E88-T02.

## Tasks

1. Prefer direct cited answers, then eligible local work, then authorised remote inference where justified, over the recorded registry and policy position.
2. Keep source-release grants separate from selection: recheck current state, grant and final transformed bytes immediately before dispatch and before presenting the result.
3. Issue a portable receipt naming selected worker, policy position, sources, disclosures, exclusions and resulting capture.
4. Compare automatic selection with cheapest, fixed high-quality and manual workers by quality-adjusted cost per successful outcome, including evaluation, correction, expected failure and disclosure costs, and report local-task share and unnecessary disclosure.

## Acceptance criteria

- [ ] RULE-88-03. Selection is deterministic over registry and policy; source-release grants are separate and rechecked with final transformed bytes before dispatch and before presenting the result, with a portable receipt of worker, policy, sources, disclosures, exclusions and capture.

## Verification

```sh
HENCE_AGENT=engineer hence task complete selection-receipts development/epics/epic-88-canonical-continuity-packet/epic-88-canonical-continuity-packet.spl --agent engineer
```

## Result

Not started.
