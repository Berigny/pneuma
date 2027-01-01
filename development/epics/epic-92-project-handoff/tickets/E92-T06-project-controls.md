# E92-T06 · Independent comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-controls"
context = "epic-92"
goal = "Independent comparison for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-06"
says = "Independent scripted cases compare the handoff with current Markdown, chronological notes and an existing assistant memory control, scoring mistakes, omissions and appropriate silence separately."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/04-development-pilot.md" },
  { path = "spikes/local-http-api/node/src/developmentEvents.js" },
  { path = "spikes/local-http-api/node/test/developmentEvents.test.js" },
  { path = "development/epics/epic-92-project-handoff/findings/03-coding-pilot.md" },
  { path = "spikes/local-http-api/node/bench/codingPilot.mjs" },
  { path = "spikes/local-http-api/node/bench/operatorHandoff.mjs" },
  { path = "spikes/local-http-api/node/test/operatorHandoff.test.js" },
  { path = "spikes/local-http-api/node/bench/projectLatency.mjs" },
  { path = "development/epics/epic-92-project-handoff/findings/02-assistant-trial.md" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "spikes/local-http-api/node/bench/handoffCases.mjs" },
  { path = "spikes/local-http-api/node/bench/practicalHandoff.mjs" },
  { path = "spikes/local-http-api/node/bench/projectActions.mjs" },
  { path = "spikes/local-http-api/node/test/handoffCases.test.js" },
  { path = "spikes/local-http-api/node/test/practicalHandoff.test.js" },
  { path = "spikes/local-http-api/node/bench/projectComparison.mjs" },
  { path = "spikes/local-http-api/node/bench/projectReport.mjs" },
  { path = "spikes/local-http-api/node/test/projectHost.test.js" },
  { path = "spikes/local-http-api/node/test/projectComparison.test.js" },
  { path = "spikes/local-http-api/project-handoff.md" },
  { path = "development/epics/epic-92-project-handoff/findings/01-trial.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/projectLatency.mjs", by = "local" },
  { command = "node spikes/local-http-api/node/bench/practicalHandoff.mjs", by = "local" },
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" },
  { command = "node spikes/local-http-api/node/bench/projectReport.mjs", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** Independent scripted trial.

## Tasks

Exercise the approved scope with isolated synthetic inputs. Test a valid path and a changed or missing prerequisite. Preserve failure evidence.

## Acceptance criteria

- [ ] RULE-92-06. Independent scripted cases compare the handoff with current Markdown, chronological notes and an existing assistant memory control, scoring mistakes, omissions and appropriate silence separately.

## Verification

Check the named cases against the epic contract. Record local checks separately from exact revision CI captures.

## Result

Local synthetic checks are recorded in the [integration report](../findings/01-trial.md). No CI capture.

The [assistant trial](../findings/02-assistant-trial.md) records the local follow-up and remaining limits.

[First coding trial on Pneuma](../findings/03-coding-pilot.md) adds local observations only.

[Ongoing development pilot](../findings/04-development-pilot.md) records local results only.
