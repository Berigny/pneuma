# E92-T01 · Project continuity

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-binding"
context = "epic-92"
goal = "Project continuity for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-01"
says = "A host enrols one Git project scope across restarts, branches and linked worktrees while refusing unrelated repositories, sibling scopes and ambiguous lineage."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/04-development-pilot.md" },
  { path = "spikes/local-http-api/node/dev.mjs" },
  { path = "spikes/local-http-api/node/project.mjs" },
  { path = "spikes/local-http-api/node/src/developmentEvents.js" },
  { path = "spikes/local-http-api/node/test/developmentEvents.test.js" },
  { path = "development/epics/epic-92-project-handoff/findings/03-coding-pilot.md" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "spikes/local-http-api/node/bench/projectLatency.mjs" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/node/test/projectHost.test.js" },
  { path = "spikes/local-http-api/node/test/projectBinding.test.js" },
  { path = "spikes/local-http-api/project-handoff.md" },
  { path = "spikes/local-http-api/node/src/projectBinding.js" },
  { path = "development/epics/epic-92-project-handoff/findings/01-trial.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/projectLatency.mjs", by = "local" },
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** Independent scripted trial.

## Tasks

Exercise the approved scope with isolated synthetic inputs. Test a valid path and a changed or missing prerequisite. Preserve failure evidence.

## Acceptance criteria

- [ ] RULE-92-01. A host enrols one Git project scope across restarts, branches and linked worktrees while refusing unrelated repositories, sibling scopes and ambiguous lineage.

## Verification

Check the named cases against the epic contract. Record local checks separately from exact revision CI captures.

## Result

Local synthetic checks are recorded in the [integration report](../findings/01-trial.md). No CI capture.

[First coding trial on Pneuma](../findings/03-coding-pilot.md) adds local observations only.

[Ongoing development pilot](../findings/04-development-pilot.md) records local results only.
