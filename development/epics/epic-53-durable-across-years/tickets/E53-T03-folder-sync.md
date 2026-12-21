# E53-T03 · Spike sync through a shared folder

## Record

```record
trace = "ticket-walk/0"
subject = "task:folder-sync"
context = "epic-53"
goal = "Second audit section 6.2. Spike sync through a shared folder."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-53-03"
says = "Two synthetic machines exchange sealed per-device segments through a folder, apply erasure records before indexing anything received, join records by content hash and report conflicting claims as undecided, never letting the last write win."
artifacts = [
  { path = "spikes/folder-sync/README.md" },
  { path = "spikes/folder-sync/tests/sync.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E53-T01](E53-T01-durability-decision.md).

**Origin** Second audit section 6.2. Read the [contract](../epic-53.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the spike under `spikes/folder-sync/` over two throwaway vaults.
2. Test offline edits on both sides, an erasure on one side and an old backup copied back in.

## Acceptance criteria

- [ ] RULE-53-03. Two synthetic machines exchange sealed per-device segments through a folder, apply erasure records before indexing anything received, join records by content hash and report conflicting claims as undecided, never letting the last write win.

## Verification

```sh
hence query explain ready-folder-sync development/epics/epic-53-durable-across-years/epic-53-durable-across-years.spl
cargo test --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
