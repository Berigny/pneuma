# E92-T05 · Inference switching

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-switching"
context = "epic-92"
goal = "Inference switching for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-05"
says = "An opt-in local trial checks task, worker, current evidence, availability and exact release before sending a bounded handoff, rechecks before presentation and never retries an uncertain dispatch."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/06-current-checks-and-cost.md" },
  { path = "spikes/local-http-api/node/src/providers/combo.js" },
  { path = "spikes/local-http-api/node/test/combo.test.js" },
  { path = "development/epics/epic-92-project-handoff/findings/04-development-pilot.md" },
  { path = "spikes/local-http-api/node/src/autoRouting.js" },
  { path = "spikes/local-http-api/node/src/inferencePolicy.js" },
  { path = "spikes/local-http-api/node/src/leaderboard.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/node/test/autoRouting.test.js" },
  { path = "development/epics/epic-92-project-handoff/findings/03-coding-pilot.md" },
  { path = "development/epics/epic-92-project-handoff/findings/02-assistant-trial.md" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "spikes/local-http-api/node/bench/localWorkers.mjs" },
  { path = "spikes/local-http-api/node/bench/liveProject.mjs" },
  { path = "spikes/local-http-api/node/bench/freshBaseline.mjs" },
  { path = "spikes/local-http-api/node/bench/providerContinuity.mjs" },
  { path = "spikes/local-http-api/node/test/localWorkers.test.js" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/node/test/projectHost.test.js" },
  { path = "spikes/local-http-api/node/test/projectSwitch.test.js" },
  { path = "spikes/local-http-api/project-handoff.md" },
  { path = "spikes/local-http-api/node/src/projectSwitch.js" },
  { path = "development/epics/epic-92-project-handoff/findings/01-trial.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node --test spikes/local-http-api/node/test/localWorkers.test.js", by = "local" },
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** Independent scripted trial.

## Tasks

Exercise the approved scope with isolated synthetic inputs. Test a valid path and a changed or missing prerequisite. Preserve failure evidence.

## Acceptance criteria

- [ ] RULE-92-05. An opt-in local trial checks task, worker, current evidence, availability and exact release before sending a bounded handoff, rechecks before presentation and never retries an uncertain dispatch.

## Verification

Check the named cases against the epic contract. Record local checks separately from exact revision CI captures.

## Result

Local synthetic checks are recorded in the [integration report](../findings/01-trial.md). No CI capture.

The [assistant trial](../findings/02-assistant-trial.md) records the local follow-up and remaining limits.

[First coding trial on Pneuma](../findings/03-coding-pilot.md) adds local observations only.

[Ongoing development pilot](../findings/04-development-pilot.md) records local results only.

[Follow-up observations and remaining checks](../findings/06-current-checks-and-cost.md) are local only.
