# E58-T01 · Retry a completed turn and keep deliberate repeats

## Record

```record
trace = "ticket-walk/0"
subject = "task:capture-custody"
context = "epic-58"
goal = "E19-T04 and E24-T09. Retry a completed turn and keep deliberate repeats."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-01"
says = "A scripted client delivers a completed turn twice across restart and saves it once. An identical answer to a different turn survives. The test checks writer, scope, withdrawal and refusal, and records the limits of available host identity."
artifacts = [
  { path = "spikes/mcp-thin/tests/capture_custody.rs" },
  { path = "spikes/mcp-thin/tests/common/mod.rs" },
  { path = "spikes/mcp-thin/tests/shared.rs" },
  { path = "spikes/mcp-thin/tests/stdio.rs" },
  { path = "spikes/mcp-thin/src/spool.rs" },
  { path = "spikes/mcp-thin/src/hook.rs" },
  { path = "spikes/mcp-thin/src/roster.rs" },
  { path = "docs/spikes/mcp-thin.md" },
  { path = "development/epics/epic-58-memory-checks/findings/01-capture.md" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E19-T04 and E24-T09. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Exercise a fresh delivery of a stable turn, a changed answer and an intentional repeat in another turn. Check earlier spool entries and restart with the same throwaway vault.
2. Follow each record through recall, client attribution and removal. Give the later live trial a procedure and state which acts require a separate fixture.

## Acceptance criteria

- [ ] RULE-58-01. A scripted client delivers a completed turn twice across restart and saves it once. An identical answer to a different turn survives. The test checks writer, scope, withdrawal and refusal, and records the limits of available host identity.

## Verification

```sh
hence query explain ready-capture-custody development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test capture_custody
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from macos.

## Result

Record the revision, observed outcomes, limitations and conditions that would reverse the conclusion.
