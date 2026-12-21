# E09-T09 · Load the thin exact index from its sealed snapshot

## Record

```record
trace = "ticket-walk/0"
subject = "task:snapshot-load"
context = "epic-09"
goal = "Foundation §5.11 and the owner's decision of 2026-12-21. Load and measure the thin exact index snapshot before Gate C."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-12a"
says = "The thin exact index loads from an authenticated snapshot only when its applied seq, index identity, rule-set hashes and checkpoint binding match the checked vault. Loaded bytes and recall results match a rebuild. A missing or invalid snapshot rebuilds on an intact vault, and a damaged log cannot yield a usable index."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "crates/pneuma-vault/src/reads.rs" },
  { path = "docs/contracts/recall.md", section = "2.3 Bytes" },
  { path = "docs/contracts/vault.md", section = "11. Hit verification" }
]

[[claim]]
id = "rule-09-12b"
says = "The release timing path reports snapshot load with the actual open-time checkpoint and tail check, separately from index rebuild. A fallback or refusal cannot supply a successful load sample."
artifacts = [
  { path = "crates/pneuma-synth/src/timing/measures.rs" },
  { path = "crates/pneuma-synth/src/timing/scale.rs" },
  { path = "crates/pneuma-synth/tests/timing.rs" },
  { path = "docs/contracts/synth.md", section = "10.2 The measures over a vault" }
]
```

## Summary

**Role** engineer. **Depends on** [E09-T02](E09-T02-record-generator.md) and the accepted E07 and E08 handoffs.

The [owner's decision](../../../../docs/decisions.md#exact-index-snapshot-load-before-gate-c) brings forward the snapshot path for the thin exact index so [E09-T03](E09-T03-timings-and-gate-c.md) can measure it. [E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md) reuses the path for full recall after its existing handoffs.

## Tasks

1. Reuse the exact index's canonical bytes and the vault's `pneuma-snapshot/0` seal under the current snapshot key. The vault supplies authenticated checkpoint and tail information for the applied seq. Bind the snapshot to that checked state, the index identity and rule-set hashes. Keep the existing index bytes and store formats.
2. Decode and check the index under the normal vault open path. Compare the loaded index's bytes and thin recall results with a rebuild. Exercise a missing file, invalid bytes or authentication, stale seq or identity, changed rules, a changed vault root, and a previous snapshot key after erasure. On an intact vault, an unusable snapshot gives a rebuild. On a damaged log, withhold a usable index.
3. In the existing release timing path, prepare the signed checkpoint and sealed snapshot before starting the timer. Start each load sample before the vault's open-time check. Include disk read, authentication and decode, and keep the fallback or refusal visible. Report load and rebuild separately with median and p95. E09-T03 owns the 50,000-record Linux run and the foundation limits of 2 s for load and 60 s for rebuild.

## Acceptance criteria

- [ ] RULE-09-12A. The thin exact index loads from an authenticated snapshot only when its applied seq, index identity, rule-set hashes and checkpoint binding match the checked vault. Loaded bytes and recall results match a rebuild. A missing or invalid snapshot rebuilds on an intact vault, and a damaged log cannot yield a usable index.
- [ ] RULE-09-12B. The release timing path reports snapshot load with the actual open-time checkpoint and tail check, separately from index rebuild. A fallback or refusal cannot supply a successful load sample.

## Verification

```sh
hence query explain ready-snapshot-load development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
cargo test --locked -p pneuma-recall -p pneuma-vault
cargo test --locked --release -p pneuma-synth --test timing
```

Use the existing `rust` report for the round trip, rebuild and refusal cases and the timing-driver checks. Record their exact IDs and pin after passing CI. Keep implementation evidence with this ticket and the official timing artifact with E09-T03.

## Result

Record the tested revision, named CI cases, supported paths and any unrun checks here.
