# E92-T02 · Explicit capture

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-capture"
context = "epic-92"
goal = "Explicit capture for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-02"
says = "One action records or revises a decision, commitment or work item with a source and no command grammar. A stale edit, unsupported transition or proposed model write cannot publish."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/03-coding-pilot.md" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/node/bench/projectLatency.mjs" },
  { path = "development/epics/epic-92-project-handoff/findings/02-assistant-trial.md" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "spikes/local-http-api/node/project-mcp.mjs" },
  { path = "spikes/local-http-api/node/src/projectMcp.js" },
  { path = "spikes/local-http-api/node/src/projectProposal.js" },
  { path = "spikes/local-http-api/node/test/projectMcp.test.js" },
  { path = "spikes/local-http-api/node/test/projectMcpIntegration.test.js" },
  { path = "spikes/local-http-api/node/project.mjs" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/src/project.rs" },
  { path = "spikes/local-http-api/node/test/projectHost.test.js" },
  { path = "spikes/local-http-api/node/test/projectCapture.test.js" },
  { path = "spikes/local-http-api/project-handoff.md" },
  { path = "spikes/local-http-api/node/src/projectCapture.js" },
  { path = "development/epics/epic-92-project-handoff/findings/01-trial.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
  { command = "node spikes/local-http-api/node/bench/projectLatency.mjs", by = "local" },
  { command = "npm.cmd test --prefix spikes/local-http-api/node", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** Independent scripted trial.

## Tasks

Exercise the approved scope with isolated synthetic inputs. Test a valid path and a changed or missing prerequisite. Preserve failure evidence.

## Acceptance criteria

- [ ] RULE-92-02. One action records or revises a decision, commitment or work item with a source and no command grammar. A stale edit, unsupported transition or proposed model write cannot publish.

## Verification

Check the named cases against the epic contract. Record local checks separately from exact revision CI captures.

## Result

Local synthetic checks are recorded in the [integration report](../findings/01-trial.md). No CI capture.

The [assistant trial](../findings/02-assistant-trial.md) records the local follow-up and remaining limits.

[First coding trial on Pneuma](../findings/03-coding-pilot.md) adds local observations only.
