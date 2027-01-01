# E92-T03 · Review and resume

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-resume"
context = "epic-92"
goal = "Review and resume for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-03"
says = "A bounded deterministic brief separates decisions, outstanding work, conflicts and source references, accounts for omissions and withholds unresolved or suppressed material from inference."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/03-coding-pilot.md" },
  { path = "development/epics/epic-92-project-handoff/findings/02-assistant-trial.md" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "spikes/local-http-api/node/project-mcp.mjs" },
  { path = "spikes/local-http-api/node/project.mjs" },
  { path = "spikes/local-http-api/node/src/projectMcp.js" },
  { path = "spikes/local-http-api/node/src/projectProposal.js" },
  { path = "spikes/local-http-api/node/test/projectMcpIntegration.test.js" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/node/test/projectHost.test.js" },
  { path = "spikes/local-http-api/node/test/projectResume.test.js" },
  { path = "spikes/local-http-api/project-handoff.md" },
  { path = "spikes/local-http-api/node/src/projectResume.js" },
  { path = "development/epics/epic-92-project-handoff/findings/01-trial.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** Independent scripted trial.

## Tasks

Exercise the approved scope with isolated synthetic inputs. Test a valid path and a changed or missing prerequisite. Preserve failure evidence.

## Acceptance criteria

- [ ] RULE-92-03. A bounded deterministic brief separates decisions, outstanding work, conflicts and source references, accounts for omissions and withholds unresolved or suppressed material from inference.

## Verification

Check the named cases against the epic contract. Record local checks separately from exact revision CI captures.

## Result

Local synthetic checks are recorded in the [integration report](../findings/01-trial.md). No CI capture.

The [assistant trial](../findings/02-assistant-trial.md) records the local follow-up and remaining limits.

[First coding trial on Pneuma](../findings/03-coding-pilot.md) adds local observations only.
