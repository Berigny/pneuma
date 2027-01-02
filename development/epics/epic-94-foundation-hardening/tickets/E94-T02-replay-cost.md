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
  { path = "tools/hand_mutants.toml" },
  { path = "crates/pneuma-vault/src/vault.rs" },
  { path = "crates/pneuma-vault/src/idem.rs" },
  { path = "crates/pneuma-vault/src/erasure.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/verified_use/application_scale.rs" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" },
  { path = "crates/pneuma-vault/Cargo.toml" },
  { path = "crates/pneuma-vault/src/reads.rs" },
  { path = "spikes/local-http-api/Cargo.toml" },
  { path = "spikes/local-http-api/Cargo.lock" },
  { path = "spikes/local-http-api/README.md" },
  { path = "spikes/local-http-api/src/foundation.rs" },
  { path = "spikes/local-http-api/src/verified_use.rs" },
  { path = "spikes/local-http-api/src/verified_use/replay_parity.rs" },
  { path = "spikes/local-http-api/node/bench/foundationRuntime.mjs" },
  { path = "spikes/local-http-api/node/test/foundationRuntime.test.js" },
  { path = "development/epics/epic-94-foundation-hardening/findings/02-restarts.csv" },
  { path = "development/epics/epic-94-foundation-hardening/findings/01-integration.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/INDEPENDENT.md" }
]
checks = [{ command = "python -I -B tools/hand_mutants.py --check", by = "local" },
          { command = "python -I -B tools/hand_mutants.py 'vault restore: the erasures'", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib verified_use::application_scale::durable_application_read_probe -- --exact --ignored --nocapture", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib verified_use::application_scale::durable_application_read -- --exact --ignored --nocapture", by = "local" },
          { command = "cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --lib replay_parity", by = "local" },
          { command = "node spikes/local-http-api/node/bench/foundationRuntime.mjs --sizes 8,32 --repeats 10 --restarts 5", by = "local" }]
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

The local series separates vault verification, state fold, projection and source checks. The existing reader matched a fresh projection across the exercised cuts. No new checkpoint or persisted cache is in use. The separate E09 workload remains outside this measurement. See the [local measurements and outstanding checks](../findings/01-integration.md). Awaiting independently confirmed CI evidence.

Integration recheck before publishing the T04 trial. The startup stage marker had displaced the test that simulates applying erasure too late on restore. Updated the test's search text to include that marker on both paths. No vault code changed here. The list check located all 270 mutations and the focused restore test rejected the deliberately late erasure. Local checks only.
