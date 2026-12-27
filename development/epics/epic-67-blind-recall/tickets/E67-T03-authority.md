# E67-T03 · Keep a lost correction from restoring an earlier answer

## Record

```record
trace = "ticket-walk/0"
subject = "task:authority"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Keep a lost correction from restoring an earlier answer."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-03"
says = "Compare live and replayed authority after either side or a whole exchange is lost. Check direct reinstatement, an unrelated live answer, denied uses and dated reports. Disclose every collateral loss."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/03-authority.md" },
  { path = "spikes/assistant-eval/tests/authority.rs" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "cargo test --release --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --lib --test authority", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Build a versioned experiment in spikes/assistant-eval/tests. Keep erasure private. Require fresh explicit current authority after a gap, never infer an erased subject. Include a neutral single offer and refusal. Preserve attributable history separately.

## Acceptance criteria

- [ ] RULE-67-03. Compare live and replayed authority after either side or a whole exchange is lost. Check direct reinstatement, an unrelated live answer, denied uses and dated reports. Disclose every collateral loss.

## Verification

```sh
hence query explain ready-authority development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
cargo test --release --locked --manifest-path spikes/assistant-eval/Cargo.toml
```

## Result

Local checks and exclusions are in [the comparison](../findings/03-authority.md). Named CI captures at the checked revision are still required.
