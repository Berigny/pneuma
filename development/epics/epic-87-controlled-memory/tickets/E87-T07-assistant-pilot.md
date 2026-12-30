# E87-T07 · Local assistant integration

## Record

```record
trace = "ticket-walk/0"
subject = "task:assistant-pilot"
context = "epic-87"
goal = "Owner request for a persistent assistant with controlled memory release. Demonstrate local cited answers and scoped worker requests on the synthetic bridge with fresh evidence and admission checks, refusing stale or unbound releases."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-87-07"
says = "Demonstrate local cited answers and scoped worker requests on the synthetic bridge with fresh evidence and admission checks, refusing stale or unbound releases."
artifacts = [
  { path = "spikes/local-http-api/node/test/privateFile.js" },
  { path = "spikes/local-http-api/node/src/privateFile.js" },
  { path = "spikes/local-http-api/node/src/providerRegistry.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/pii.js" },
  { path = "spikes/local-http-api/node/test/pii.test.js" },
  { path = "spikes/local-http-api/node/src/persistentAssistant.js" },
  { path = "spikes/local-http-api/node/test/persistentAssistant.test.js" },
  { path = "spikes/local-http-api/README.md" }
]
checks = [{ command = "node --test --test-concurrency=3 spikes/local-http-api/node/test/*.test.js", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Only the synthetic local HTTP spike participates. Replay explicit instructions from verified person prompts. Derive a disposable view of anchors with source references. Preserve the existing store and grade rules. The trial creates no new canonical anchor format, general language understanding, production routing policy or device authority. Formal E83–E85 handoffs remain subject to their own CI and review requirements.

## Tasks

1. Demonstrate local cited answers and scoped worker requests on the synthetic bridge with fresh evidence and admission checks, refusing stale or unbound releases.
2. Run the focused Node tests with synthetic inputs and inspect what each interface receives. Document failure behaviour and remaining limitations.

## Acceptance criteria

- [ ] RULE-87-07. Demonstrate local cited answers and scoped worker requests on the synthetic bridge with fresh evidence and admission checks, refusing stale or unbound releases.

## Verification

Run the focused Node tests with synthetic inputs and inspect what each interface receives. Follow [the initiation guide](../../../INITIATION.md) and [design section 13](../../../../docs/design.md#13-the-identity-core).

## Result

Eight host tests included stale selection, withdrawal during the final admission check, a superseded response, byte expansion after pseudonymisation and two scripted workers sharing one endpoint. The real bridge was exercised separately in the two-interface trial. Live provider tests were excluded. See the findings for the trust assumptions and review corrections.

Local checks only. The record remains unpinned pending CI.
