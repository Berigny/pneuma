# E53-T03 · Spike sync through a shared folder

## Record

```record
trace = "ticket-walk/0"
subject = "task:folder-sync"
context = "epic-53"
goal = "Second audit section 6.2 and the evidence portability review. Check which verified state a receiving vault can serve after a folder exchange."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-53-03"
says = "Two synthetic machines exchange the allowed sealed segments through a folder, verify them offline, deduplicate canonical records by evidence/0 id and report conflicting claims as undecided in both delivery orders."
artifacts = [
  { path = "spikes/folder-sync/README.md", sha256 = "244871110e37dae491d8dcc8602c8acbe9693818e87101078e0f898796b51004" },
  { path = "spikes/folder-sync/Cargo.toml", sha256 = "42a551e644e21a8621e0169a99fc0f36f1dd71d33c0ff31b50fb60e62bc17740" },
  { path = "spikes/folder-sync/Cargo.lock", sha256 = "224e1b67dde96820da3f7b01d3c1428a1aa7d372c7c9c9d9776234e88a058a35" },
  { path = "crates/pneuma-verify/tests/common/mod.rs", sha256 = "d49ecb080fe3eceb2893d65b9638e5aa1d4eecb2c50c883974de55021b9ce301" },
  { path = "docs/decisions.md", section = "Try sealed folder exchange and defer timestamps", sha256 = "0d4cf421e802560609a4a4ac57f83186a062267f415f7a6dd29a4bdb955bf416" },
  { path = "development/epics/epic-53-durable-across-years/findings/03-folder-sync.md", sha256 = "ce676f2a13e9edaa66b04c57ce0b66a720a71de6ac90e5d6d27e0b35f7426708" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" },
  { path = "spikes/folder-sync/tests/sync.rs", sha256 = "502120b392b2f5044d85460366748063ae5ef463409faa805647a69b53c8f7be" }
]
captured = [
  { run = "51693363985", job = "vectors", test = "pneuma-folder-sync::sync::canonical_duplicates_and_conflicting_places_converge_in_both_orders", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-folder-sync::sync::only_verified_updates_can_advance_the_receiver", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
]
checks = [
  { command = "cargo test --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync -- --nocapture", by = "local" },
  { command = "cargo clippy --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync -- -D warnings", by = "local" }
]

[[claim]]
id = "rule-53-03-replay"
says = "The receiver reports its last verified position before the withdrawal or erasure arrives, applies the verified event before indexing or serving the updated view, and keeps the record out of lookup and recall when the old backup is copied back in."
artifacts = [
  { path = "spikes/folder-sync/README.md", sha256 = "244871110e37dae491d8dcc8602c8acbe9693818e87101078e0f898796b51004" },
  { path = "spikes/folder-sync/Cargo.toml", sha256 = "42a551e644e21a8621e0169a99fc0f36f1dd71d33c0ff31b50fb60e62bc17740" },
  { path = "spikes/folder-sync/Cargo.lock", sha256 = "224e1b67dde96820da3f7b01d3c1428a1aa7d372c7c9c9d9776234e88a058a35" },
  { path = "crates/pneuma-verify/tests/common/mod.rs", sha256 = "d49ecb080fe3eceb2893d65b9638e5aa1d4eecb2c50c883974de55021b9ce301" },
  { path = "docs/decisions.md", section = "Try sealed folder exchange and defer timestamps", sha256 = "0d4cf421e802560609a4a4ac57f83186a062267f415f7a6dd29a4bdb955bf416" },
  { path = "development/epics/epic-53-durable-across-years/findings/03-folder-sync.md", sha256 = "ce676f2a13e9edaa66b04c57ce0b66a720a71de6ac90e5d6d27e0b35f7426708" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" },
  { path = "spikes/folder-sync/tests/sync.rs", sha256 = "502120b392b2f5044d85460366748063ae5ef463409faa805647a69b53c8f7be" },
  { path = "docs/contracts/vault.md", section = "17. Erasure across a restore", sha256 = "35572e53d1ec177b734ffc20a419f1e3b2cc9a865603aa7274ba154851d74520" }
]
captured = [
  { run = "51693363985", job = "vectors", test = "pneuma-folder-sync::sync::withdrawal_preserves_identity_and_replay_cannot_restore_a_hit", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-folder-sync::sync::erasure_is_reapplied_before_indexing_an_old_backup_in_both_orders", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-folder-sync::sync::only_verified_updates_can_advance_the_receiver", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
]
checks = [
  { command = "cargo test --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync -- --nocapture", by = "local" },
  { command = "cargo clippy --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync -- -D warnings", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E53-T01](E53-T01-durability-decision.md).

**Origin** Second audit section 6.2 and the review of portable evidence and [Keeping CALM](https://agent-comms.anuna.io/papers/distributed/keeping-calm---when-distributed-consistency-is-easy/). Read the [contract](../epic-53.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the spike under `spikes/folder-sync/` over two synthetic vaults, using the segment contents allowed in E53-T01. Use the existing vault export as the baseline for sharing checkable evidence. Reuse canonical `evidence/0` records and the store's segment checks for the exchange. [Offline verification](../../../../docs/contracts/verify.md#8-an-export)
2. Test the same record delivered twice and conflicting place claims made offline. Run both delivery orders and check that the receiver holds one copy per verified id and gives the same undecided result for the conflict.
3. Make an old backup that can serve the record before the owner withdraws or erases it. Deliver it first and record what the receiver can serve at its last verified position. Then deliver the later verified withdrawal, or a newer checkpoint and its erasure evidence, in separate cases. Apply the verified withdrawal or erasure before indexing or serving the updated view. Check that the withdrawn evidence record keeps its original id. Exercise the existing anchor reapply path for the restore case. [Vault contract](../../../../docs/contracts/vault.md#17-erasure-across-a-restore)
4. Re-deliver the old backup after the newer state is verified. Check that lookup and recall still exclude the record. Also deliver the newer state first and check that the older copy never enters the serving index in that order.

## Acceptance criteria

- [x] RULE-53-03. Two synthetic machines exchange the allowed sealed segments through a folder, verify them offline, deduplicate canonical records by evidence/0 id and report conflicting claims as undecided in both delivery orders.
- [x] RULE-53-03-REPLAY. The receiver reports its last verified position before the withdrawal or erasure arrives, applies the verified event before indexing or serving the updated view, and keeps the record out of lookup and recall when the old backup is copied back in.

## Verification

```sh
hence query explain ready-folder-sync development/epics/epic-53-durable-across-years/epic-53-durable-across-years.spl
cargo test --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On the candidate over `7d50446`, Hence 0.7.0 derived `ready-folder-sync`. Four local tests passed. The [experiment](../findings/03-folder-sync.md) verified checkpoint positions 27 and 30, duplicate ids, unresolved competing places and anchor reapplication before lookup, indexing and recall in both delivery orders. The receiving device already had the private text. The routes are paired in memory and retain their verified positions only for the experiment. Reopen on a stale hit, an accepted fork on one route, an unchecked delivery, lost evidence identity or a change in the permitted scope.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. The folder tests checked both delivery orders, duplicate records, diverging histories and recovery from a stale backup. The experiment assumes the private content is already local.
