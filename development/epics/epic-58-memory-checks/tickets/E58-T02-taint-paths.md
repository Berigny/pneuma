# E58-T02 · Trace observed and missing tool history to the reader

## Record

```record
trace = "ticket-walk/0"
subject = "task:taint-paths"
context = "epic-58"
goal = "E47-T03, E14 and E24. Trace observed and missing tool history to the reader."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-02"
says = "A repeatable probe distinguishes injected page reads, recorded taint, what recall and get expose, and what can support evidence for hook, card and paste. Unobserved history and missing consumers are explicit exclusions."
artifacts = [
  { path = "spikes/mcp-thin/tests/taint_paths.rs" },
  { path = "spikes/mcp-thin/tests/common/mod.rs" },
  { path = "spikes/assistant-eval/tests/taint_paths.rs" },
  { path = "development/epics/epic-58-memory-checks/findings/02-taint.md" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E47-T03, E14 and E24. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Reproduce seed 2, one period and probe p00006. Keep a clean control. Follow observed tool use and paths without a tool history through the actual adapter and rule guards.
2. Report quoted hits separately from evidence use. Identify the exact tests to repeat for the brief when built and the limits on unknown provenance.

## Acceptance criteria

- [ ] RULE-58-02. A repeatable probe distinguishes injected page reads, recorded taint, what recall and get expose, and what can support evidence for hook, card and paste. Unobserved history and missing consumers are explicit exclusions.

## Verification

```sh
hence query explain ready-taint-paths development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test taint_paths
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test taint_paths
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from vectors and macos.

## Result

Record the revision, observed outcomes, limitations and conditions that would reverse the conclusion.
