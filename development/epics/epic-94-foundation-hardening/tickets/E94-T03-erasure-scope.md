# E94-T03 · Erasure and dependency boundaries

## Record

```record
trace = "ticket-walk/0"
subject = "task:erasure-scope"
context = "epic-94"
goal = "Demonstrate in shadow replay which claims remain independent after loss of evidence while keeping production refusal and preventing resurrection."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-03"
says = "Demonstrate in shadow replay which claims remain independent after loss of evidence while keeping production refusal and preventing resurrection."
artifacts = [
  { path = "spikes/local-http-api/src/session_read.rs" },
  { path = "spikes/local-http-api/src/custody.rs" },
  { path = "crates/pneuma-vault/src/erasure.rs" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/verified_use/erasure_scope.rs" },
  { path = "spikes/local-http-api/src/verified_use/erasure_scope/holdouts.rs" },
  { path = "development/epics/epic-94-foundation-hardening/findings/holdouts.json" },
  { path = "development/epics/epic-94-foundation-hardening/findings/01-integration.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/INDEPENDENT.md" }
]
checks = [{ command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib erasure_scope -- --nocapture", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Custody and state. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). T02.

## Tasks

Compare the affected set with independent full-history judgements. Test corrections, deleted intermediates, equal grades, identity changes, cycles, shared sources, unlinked narration, transitive objections, restart and restore. Prove zero disclosure and zero stale returns. Missing reachability or authority keeps the entire dependent scope closed. Measure unrelated answers retained and false refusals.

## Acceptance criteria

- [ ] RULE-94-03. Demonstrate in shadow replay which claims remain independent after loss of evidence while keeping production refusal and preventing resurrection.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

The shadow reader withheld all affected claims in the independent cuts. It retained five of six unrelated claims. One cycle closed the wider scope. Keep the existing live refusal. The graph is synthetic and the dependency on T02 still applies. See the [local measurements and outstanding checks](../findings/01-integration.md). Awaiting independently confirmed CI evidence.
