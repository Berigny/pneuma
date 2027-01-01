# E84-T02 · Global inference preferences and task routing

## Record

```record
trace = "ticket-walk/0"
subject = "task:routing-policies"
context = "epic-84"
goal = "Owner direction of 2026-12-30. Keep one assistant as the available workers change. Choose by global limits and independent task evidence."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-02"
says = "Select eligible workers by global preferences and task evidence through one endpoint. The rule engine checks hard constraints, and neither similarity nor a worker can admit a route."
artifacts = [
  { path = "spikes/local-http-api/node/src/autoRouting.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/preferences.js" },
  { path = "spikes/local-http-api/node/src/providers/openaiApi.js" },
  { path = "spikes/local-http-api/node/test/autoPreference.test.js" },
  { path = "spikes/local-http-api/node/test/autoRouting.test.js" },
  { path = "development/epics/epic-84-model-orchestration/epic-84.contract.yaml" },
  { path = "docs/decisions.md" },
  { path = "development/epics/epic-84-model-orchestration/tickets/E84-T06-preference-trial.md" }
]
checks = [
  { command = "npm test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the per-task routing policy layer. **Depends on** E84-T01 and the owner's declared routing rules.

## Tasks

1. Connect a library once. Discover and refresh candidates, revision, capabilities, context and tariffs. Keep explicit model ids optional. No automatic downloads or paid evaluation.
2. Apply persisted global preferences to all automatic routes. Respect separate input and output ceilings, estimated maximum cost, remaining monthly budget, locality, allowed tasks and privacy. Refuse absent evidence. Rank remaining deployments by independent correctness, abstention where required, latency, cost and task-specific record quality. A full score of 336 cannot prove correctness.
3. Use task-specific history for capture, interpretation, correction, retrieval, reasoning and conversation. Keep drafting and summarisation under E87 source controls. Prefer a direct local answer with citations when available. Never let a client designate its own privileges.
4. Serve automatic selection through the existing chat endpoint. Record the exact deployment and reason per turn without prompt text in the routing history. Check fallback before disclosure. An unavailable route cannot silently invoke another provider.
5. Review [the pilot](E84-T06-preference-trial.md) against [the decision](../../../../docs/decisions.md#global-inference-preferences). Require a CI-backed E84-T01 and an explicit deployment policy before enabling live automatic use.

## Acceptance criteria

- [ ] RULE-84-02. Select eligible workers by global preferences and task evidence through one endpoint. The rule engine checks hard constraints, and neither similarity nor a worker can admit a route.

## Verification

```sh
HENCE_AGENT=engineer hence task complete routing-policies development/epics/epic-84-model-orchestration/epic-84-model-orchestration.spl --agent engineer
```

## Result

Scope revised. The independent trial is E84-T06. This record has no deployment or CI claim.

On 2026-12-31 `node/src/preferences.js` added `auto` resolution to the first model of a provider's ordered preference set in `~/.pneumeral/preferences.json` (or `PNEUMA_PREFERENCES_FILE`), with a clear error when no model id or set exists; OpenAI-compatible providers resolve it per call. `auto` without an `autoRouting` configuration falls back to that preference set rather than the automatic-router refusal, with the offline mock as the last resort. This starts owner-managed preference sets ahead of the full AutoRouter's measured ranking.

### Continuity integration trial

The unchecked preference fallback described above is removed. Both endpoints refuse automatic calls without a verified router. Each remote deployment needs an unexpired host permission for the exact instance, sponsor, task and baseline. A successful assessment alone failed to dispatch. Revocation during the final guard prevented submission. The tests used scripted endpoints. See the [owner decision](../../../../docs/decisions.md#sovereign-continuity-and-release-decisions). No live deployment has been granted access.
