# E92-T04 · Local custody

## Record

```record
trace = "ticket-walk/0"
subject = "task:project-custody"
context = "epic-92"
goal = "Local custody for a synthetic project handoff."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-92-04"
says = "A private local channel requires host authority, refuses changed or absent credentials and stale state, and supports recovery and erasure drills without disclosing project text in arguments or public routes."
artifacts = [
  { path = "development/epics/epic-92-project-handoff/findings/02-assistant-trial.md" },
  { path = "spikes/local-http-api/project-mcp.md" },
  { path = "spikes/local-http-api/node/src/projectProposal.js" },
  { path = "spikes/local-http-api/node/src/customProviders.js" },
  { path = "spikes/local-http-api/node/src/providerRegistry.js" },
  { path = "spikes/local-http-api/node/src/providers/gateway.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/gateway.test.js" },
  { path = "spikes/local-http-api/node/test/gatewayBoundary.test.js" },
  { path = "spikes/local-http-api/node/test/projectMcpIntegration.test.js" },
  { path = "spikes/local-http-api/public/providerForm.js" },
  { path = "spikes/local-http-api/README.md" },
  { path = "spikes/local-http-api/node/src/projectHost.js" },
  { path = "spikes/local-http-api/node/test/projectHost.test.js" },
  { path = "spikes/local-http-api/src/project.rs" },
  { path = "spikes/local-http-api/src/anchors.rs" },
  { path = "spikes/local-http-api/src/restore.rs" },
  { path = "spikes/local-http-api/src/identity.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/node/test/projectAccess.test.js" },
  { path = "spikes/local-http-api/project-handoff.md" },
  { path = "spikes/local-http-api/node/src/projectAccess.js" },
  { path = "development/epics/epic-92-project-handoff/findings/01-trial.md" },
  { path = "development/epics/epic-92-project-handoff/epic-92.contract.yaml" },
  { path = "development/epics/epic-92-project-handoff/findings/SYNTHESIS.md" }
]
checks = [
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

- [ ] RULE-92-04. A private local channel requires host authority, refuses changed or absent credentials and stale state, and supports recovery and erasure drills without disclosing project text in arguments or public routes.

## Verification

Check the named cases against the epic contract. Record local checks separately from exact revision CI captures.

## Result

Local synthetic checks are recorded in the [integration report](../findings/01-trial.md). No CI capture.

The [assistant trial](../findings/02-assistant-trial.md) records the local follow-up and remaining limits.
