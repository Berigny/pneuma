# E94-T07 · Similarity folder portability

## Record

```record
trace = "ticket-walk/0"
subject = "task:folder-durability"
context = "epic-94"
goal = "Reproduce the Windows directory failure and require recoverable index publication, swap and erasure on every supported platform before enabling the adapter."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-07"
says = "Reproduce the Windows directory failure and require recoverable index publication, swap and erasure on every supported platform before enabling the adapter."
artifacts = [
  { path = "crates/pneuma-similar/src/adapter/disk.rs" },
  { path = "crates/pneuma-similar/tests/folders.rs" },
  { path = "crates/pneuma-store/src/files.rs" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" },
  { path = "crates/pneuma-similar/src/adapter/disk/tests.rs" },
  { path = "docs/contracts/similar.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/01-integration.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/INDEPENDENT.md" }
]
checks = [{ command = "cargo test --locked --offline --release -p pneuma-similar --test folders", by = "local" },
          { command = "cargo test --release --locked --offline -p pneuma-similar --lib adapter::disk::tests", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Storage portability. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). Independent start.

## Tasks

Separate syncing a file from opening and flushing its parent directory. Reproduce build and swap with the existing folder tests on Windows, Linux and macOS. Confirm the old or new pointer remains complete at every crash cut, including the generation directory. Test erasure before swap and before reopening. Never ignore permission errors or add a forbidden dependency. If durable publication cannot be assured, keep this adapter unavailable on that platform.

## Acceptance criteria

- [ ] RULE-94-07. Reproduce the Windows directory failure and require recoverable index publication, swap and erasure on every supported platform before enabling the adapter.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

The local Windows run passed 13 folder cases and four interruption tests. Keep the adapter out of service pending host recovery checks and independent platform evidence. See the [local measurements and outstanding checks](../findings/01-integration.md). Awaiting independently confirmed CI evidence.
