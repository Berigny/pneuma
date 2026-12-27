# E67-T02 · Measure verification across overlapping and disjoint questions

## Record

```record
trace = "ticket-walk/0"
subject = "task:turns"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Measure verification across overlapping and disjoint questions."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-02"
says = "Compare combined, separate and shared reads over longer synthetic chats, counting actual checks, identifiers, errors and returned evidence. Separate retrieval cost from response time. Test a change between reads."
artifacts = []
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Use the existing turn comparison in spikes/assistant-eval. Add isolated Rust tests for overlap, disjoint reads, refusal and changed authority. Prove or bound the immutable read assumption. No provider or network in tests.

## Acceptance criteria

- [ ] RULE-67-02. Compare combined, separate and shared reads over longer synthetic chats, counting actual checks, identifiers, errors and returned evidence. Separate retrieval cost from response time. Test a change between reads.

## Verification

```sh
hence query explain ready-turns development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
cargo test --release --locked --manifest-path spikes/assistant-eval/Cargo.toml
```

## Result

No measurements recorded yet.
