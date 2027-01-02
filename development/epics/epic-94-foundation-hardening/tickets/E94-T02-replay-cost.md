# E94-T02 · Cold open and replay

## Record

```record
trace = "ticket-walk/0"
subject = "task:replay-cost"
context = "epic-94"
goal = "Measure each stage of durable application open and lookup, then compare any replay shortcut with complete replay across cuts and restores."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-02"
says = "Measure each stage of durable application open and lookup, then compare any replay shortcut with complete replay across cuts and restores."
artifacts = [
  { path = "crates/pneuma-vault/src/vault.rs" },
  { path = "crates/pneuma-vault/src/idem.rs" },
  { path = "crates/pneuma-vault/src/erasure.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/verified_use/application_scale.rs" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. Vault and performance. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). Independent start.

## Tasks

Use the E93-T07 fixture and the E09-T03 workload separately. Account for all time from process start through first cited answer. Try a disposable projection only after profiling. Refuse or rebuild after gaps, wrong scope, tampering, generation drift, stale backups or changed authority. Require identical decisions, omissions, grades, ordered citations and bytes before recommending reuse.

## Acceptance criteria

- [ ] RULE-94-02. Measure each stage of durable application open and lookup, then compare any replay shortcut with complete replay across cuts and restores.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

Awaiting independent evidence.
