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
checks = [
  { command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --lib --test capture_custody --test stdio --test shared -- --test-threads=3", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --lib --test capture_custody", by = "local" }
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

On 2026-12-24, using Rust 1.100.1 on Windows and the plan checked with Hence 0.7.0, the two retry cases reproduced duplicate writes on the adapter at `8d2e896`. A complete redelivery after restart created a second Thin reply. The shared stop retry added four log positions. The different-answer control kept both replies.

With the [delivery keys](../../../../docs/spikes/mcp-thin.md#delivery-keys), all four cases in `capture_custody` passed locally, along with 22 library, 19 stdio and 16 shared-memory tests. After adding the signed stop round trip, a rerun passed all 23 library tests and the four cases again. The [finding](../findings/01-capture.md) gives the later live trial and the exclusions for mixed builds, earlier filename deliveries, missing ids and post-erasure replay. The live host exercise and CI capture remain open.

Also on 2026-12-24, on macOS at main's `4032746`, a probe sent two different prompts under one turn id. The drain fed four entries, set none aside and gave no code, and the log ended where it does with one prompt. The capturer keeps one prompt for a turn, so the second wrote nothing. The drain now moves such a prompt aside as `second-prompt-in-turn` and counts it. `a_second_different_prompt_in_one_turn_is_set_aside_and_named` and the library's `a_second_different_prompt_under_one_turn_id_is_refused` passed locally with the other four cases and 24 library tests. The prompt is kept as a file and is in no record. Saving it as a record needs the owner's decision on the capture contract. A different prompt after a server restart is still unreported.

An additional turn on a stable delivery retry, a missing intentional repeat or edit, a wrong writer, or a withdrawn reply reaching a reader would overturn this result.
