# E65-T04 · Keep erased corrections from restoring a stale current answer

## Record

```record
trace = "ticket-walk/0"
subject = "task:continuity"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Keep erased corrections from restoring a stale current answer."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-04"
says = "Compare the earlier guard with a conservative reader under loss of part or all of a correction. Verify historical cuts, current silence, positive recovery and collateral losses on matched unrelated changes, including replay."
artifacts = [
  { path = "spikes/assistant-eval/tests/correction_scope.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/assistant-eval/tests/correction_scope/continuity.rs" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/04-continuity.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Test both erasure orders, surviving single sides, cross-session recapture, corroboration, new direct current confirmation, actual change back, independent disagreement and distinct subjects. Do not retain erased bytes, hashes derived from them or hidden subject links. Separate dated reports from authority for current use. Admit uncertainty explicitly when histories become indistinguishable.

## Acceptance criteria

- [ ] RULE-65-04. Compare the earlier guard with a conservative reader under loss of part or all of a correction. Verify historical cuts, current silence, positive recovery and collateral losses on matched unrelated changes, including replay.

## Verification

```sh
hence query explain ready-continuity development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope
```

## Result

The [comparison](../findings/04-continuity.md) withheld all 12 stale returns after in-scope loss, at the cost of 12 useful answers. A fresh scoped confirmation could support attribution in that exchange. Automatic recovery remains unsafe in indistinguishable histories.
