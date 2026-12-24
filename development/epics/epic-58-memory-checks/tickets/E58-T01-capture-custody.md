# E58-T01 · Retry a completed turn and keep deliberate repeats

## Record

```record
trace = "ticket-walk/0"
subject = "task:capture-custody"
context = "epic-58"
goal = "E19-T04 and E24-T09. Retry a completed turn and keep deliberate repeats."
commit = "1261cacb0d354d25944f57916d1583dabcbf5326"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-01"
says = "A scripted client delivers a completed turn twice across restart and saves it once. An identical answer to a different turn survives. The test checks writer, scope, withdrawal and refusal, and records the limits of available host identity."
artifacts = [
  { path = "spikes/mcp-thin/tests/capture_custody.rs", sha256 = "16ab86a49fd7f58286029c385a09252a2f7ddfb03b5a0e816862b18ca0d6721d" },
  { path = "spikes/mcp-thin/tests/common/mod.rs", sha256 = "f0822f1f277f201a1be0b36f83f8536557a86e40f4821ef0932cf670e30b926a" },
  { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" },
  { path = "spikes/mcp-thin/tests/stdio.rs", sha256 = "e9dc3387c246aaaa8bd437d294202ae086929a064a41419e2fa4214f67652a94" },
  { path = "spikes/mcp-thin/src/spool.rs", sha256 = "0a6a15d644ce4753f52c5f74b7a28a5c97b245c50403f7fbfd7a3c58b527f100" },
  { path = "spikes/mcp-thin/src/hook.rs", sha256 = "23480623491e7181df6b971a8f6b7270c5ce5cc3760407a7395ef31856f0bca8" },
  { path = "spikes/mcp-thin/src/roster.rs", sha256 = "c909ae02afe0924934c18f7c2d0f196e3db2c276a7ef3dc0f9fa974c1b1c472b" },
  { path = "docs/spikes/mcp-thin.md", sha256 = "c0ee78d30a03a7bd1f750dda580eeea01af60d7413054ed92c71dad37c0a9b83" },
  { path = "development/epics/epic-58-memory-checks/findings/01-capture.md", sha256 = "fa2352c70bb6e04e864ea883be3b6708bede0a7ad685523f4f8284e48c7d2afb" }
]
captured = [
  { run = "51511999141", job = "macos", test = "pneuma-mcp-thin::capture_custody::a_changed_answer_in_the_same_turn_keeps_both_versions", report = "59b9ae5770393517e037dbc65cfa59dd9771cca123506025e1759e8b04edb225" },
  { run = "51511999141", job = "macos", test = "pneuma-mcp-thin::capture_custody::a_retried_stop_stays_one_and_a_deliberate_repeat_in_another_turn_survives", report = "59b9ae5770393517e037dbc65cfa59dd9771cca123506025e1759e8b04edb225" },
  { run = "51511999141", job = "macos", test = "pneuma-mcp-thin::capture_custody::a_retry_after_restart_neither_duplicates_nor_revives_a_turn", report = "59b9ae5770393517e037dbc65cfa59dd9771cca123506025e1759e8b04edb225" },
  { run = "51511999141", job = "macos", test = "pneuma-mcp-thin::capture_custody::earlier_spool_entries_keep_their_original_delivery_keys", report = "59b9ae5770393517e037dbc65cfa59dd9771cca123506025e1759e8b04edb225" },
  { run = "51511999141", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::signed_entries_keep_the_turn_delivery_key", report = "59b9ae5770393517e037dbc65cfa59dd9771cca123506025e1759e8b04edb225" }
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

- [x] RULE-58-01. A scripted client delivers a completed turn twice across restart and saves it once. An identical answer to a different turn survives. The test checks writer, scope, withdrawal and refusal, and records the limits of available host identity.

## Verification

```sh
hence query explain ready-capture-custody development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test capture_custody
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from macos.

## Result

On 2026-12-24, using Rust 1.100.1 on Windows and the plan checked with Hence 0.7.0, the two retry cases reproduced duplicate writes on the adapter at `8d2e896`. A complete redelivery after restart created a second Thin reply. The shared stop retry added four log positions. The different-answer control kept both replies.

With the [delivery keys](../../../../docs/spikes/mcp-thin.md#delivery-keys), all four cases in `capture_custody` passed locally, along with 22 library, 19 stdio and 16 shared-memory tests. After adding the signed stop round trip, a rerun passed all 23 library tests and the four cases again. The [finding](../findings/01-capture.md) gives the later live trial and the exclusions for mixed builds, earlier filename deliveries, missing ids and post-erasure replay. The live host exercise and CI capture remain open.

An additional turn on a stable delivery retry, a missing intentional repeat or edit, a wrong writer, or a withdrawn reply reaching a reader would overturn this result.

At `1261cac`, [CI run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141) passed. The `macos` report confirms all four delivery cases and the signed entry round trip. The live exercise remains separate.
