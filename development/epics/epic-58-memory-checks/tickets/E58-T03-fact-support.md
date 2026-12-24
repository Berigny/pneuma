# E58-T03 · Check what a cited fact says and when it applies

## Record

```record
trace = "ticket-walk/0"
subject = "task:fact-support"
context = "epic-58"
goal = "E52-T02, E52-T03, E52-T07 and E52-T08. Check what a cited fact says and when it applies."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-03"
says = "Synthetic cases distinguish matching bytes from support for the subject, predicate and value, protect present erasure in historical queries, and distinguish replay of a fixed log from changing when information arrived."
artifacts = [
  { path = "spikes/lasting-facts/tests/prompt_pairs.rs" },
  { path = "spikes/lasting-facts/tests/prompt_pairs/fact_support.rs" },
  { path = "development/epics/epic-58-memory-checks/findings/03-facts.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs fact_support", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs", by = "local" },
  { command = "rustfmt --edition 2021 --check spikes/lasting-facts/tests/prompt_pairs.rs", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E52-T02, E52-T03, E52-T07 and E52-T08. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Use real capture and erasure where the spike supports them. Include negation, an attributed quotation, a correction and a different subject. Compare a known answer with an unsupported one.
2. Identify each test-only expectation. Give E52-T07 a held-out comparison for ranking, retention and paraphrase, and account for prompt withdrawal and witness replay.

## Acceptance criteria

- [ ] RULE-58-03. Synthetic cases distinguish matching bytes from support for the subject, predicate and value, protect present erasure in historical queries, and distinguish replay of a fixed log from changing when information arrived.

## Verification

```sh
hence query explain ready-fact-support development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs fact_support
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from vectors.

## Result

On 2026-12-24, on the working tree from `8d2e896` with Windows and Rust 1.100.1, all eight `fact_support` tests passed, all 38 tests in `prompt_pairs` passed together and formatting passed. The integration lead checked readiness with Hence 0.7.0. The existing `vectors` job runs this test target. The record awaits a confirmed report at the implementation revision.

The [cases and comparison plan](../findings/03-facts.md) use a test grammar and a dated answer key over captured replies. The same verified span appeared in a denial, an attributed quote and a correction. None supported the proposed visit. A historical query lost access to its sole source after withdrawal and after erasure, including after replay. Two capture orders produced different answers before both updates were known. Replaying either log preserved its own answers.

The spike still needs the transcript copy again after rebuilding a graded prompt. The existing prompt withdrawal case still finds a refusal at capture and in the fold. E52-T07 owns the unrun held-out comparison. A wrong relation accepted from the same bytes, a removed source used at any cut or a different dated answer on identical replay inputs would overturn this finding.
